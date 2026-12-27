mod calibration;
mod floor;
mod grass;
mod post;
mod shaders;
#[cfg(test)]
mod tests;

use crate::mesh::{Mesh, Scene};
use crate::{camera::Camera, landscape::Eye};
use eframe::glow::{self as gl, HasContext};
use glam::{Mat4, Vec3};
use std::sync::{Arc, Mutex, Weak};

fn shadow_resolution(laptop: bool) -> i32 {
    if laptop { 1024 } else { 3072 }
}

unsafe fn shadow_storage(gl: &gl::Context, texture: gl::Texture, size: i32) {
    unsafe {
        gl.bind_texture(gl::TEXTURE_2D, Some(texture));
        gl.tex_image_2d(
            gl::TEXTURE_2D,
            0,
            gl::DEPTH_COMPONENT24 as _,
            size,
            size,
            0,
            gl::DEPTH_COMPONENT,
            gl::UNSIGNED_INT,
            gl::PixelUnpackData::Slice(None),
        );
    }
}

#[derive(Default, Clone)]
pub struct Renderer(Arc<Mutex<Option<Device>>>);

/// Per-view rendering choices. Geometry density is part of the scene so
/// changing these settings doesn't invalidate streamed plant meshes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Options {
    pub shadows: bool,
    pub post: bool,
    pub reflections: bool,
    #[serde(default = "Options::moving_water")]
    pub water_motion: bool,
    pub grass: bool,
    pub wind: bool,
    pub occlusion: bool,
    pub sunbeams: bool,
    pub bloom: bool,
    pub msaa: bool,
    /// Internal park resolution as a percentage of each viewport dimension.
    pub scale: u8,
}

impl Options {
    // Older custom profiles always animated visible water.
    fn moving_water() -> bool {
        true
    }

    pub const fn detail() -> Self {
        Self {
            shadows: true,
            post: true,
            reflections: true,
            water_motion: true,
            grass: true,
            wind: true,
            occlusion: true,
            sunbeams: true,
            bloom: true,
            msaa: true,
            scale: 100,
        }
    }

    pub const fn laptop() -> Self {
        Self {
            shadows: true,
            post: false,
            reflections: false,
            water_motion: true,
            grass: false,
            wind: false,
            occlusion: false,
            sunbeams: false,
            bloom: false,
            msaa: false,
            scale: 100,
        }
    }
}

pub struct View {
    pub camera: Camera,
    pub lod_eye: Option<Eye>,
    pub options: Options,
    /// Only clean PNGs can afford several renders of a frozen instant.
    pub still: bool,
    pub focus_metres: Option<f32>,
    pub water_time: f32,
    pub water_visible: bool,
    pub daylight: crate::mesh::Daylight,
    pub breeze: f32,
    pub grid: bool,
    pub selected: Option<usize>,
    pub preview: Mesh,
    pub ghost: Option<Arc<Vec<crate::mesh::Vertex>>>,
}

#[derive(PartialEq)]
struct MirrorView {
    projection: Mat4,
    light: Mat4,
    size: [i32; 2],
    shadows: bool,
    lod_eye: Option<Eye>,
}

struct Device {
    program: gl::Program,
    static_plants: std::cell::OnceCell<Option<gl::Program>>,
    post: post::Pipeline,
    grass: grass::Grass,
    vao: gl::VertexArray,
    vbo: gl::Buffer,
    previous: (gl::VertexArray, gl::Buffer),
    // Vertex counts in the active and spare buffers, respectively.
    capacity: [usize; 2],
    preview_vao: gl::VertexArray,
    preview_vbo: gl::Buffer,
    shadow_map: gl::Texture,
    blockers: gl::Sampler,
    shadow_size: i32,
    shadow_light: Mat4,
    shadow_eye: Option<Eye>,
    mirror_view: Option<MirrorView>,
    window_samples: i32,
    report_view: bool,
    sync_profile: bool,
    draw_ms: f64,
    gpu_query: Option<gl::Query>,
    gpu_ms: Option<f64>,
    gl_error: u32,
    submitted: usize,
    fbo: gl::Framebuffer,
    scene: Weak<Scene>,
    ghost: Weak<Vec<crate::mesh::Vertex>>,
}

struct Lighting {
    light: Mat4,
    inverse_vp: Mat4,
    sun: Vec3,
    eye: Vec3,
    season: i32,
    warmth: f32,
    walk: bool,
}

impl Lighting {
    fn new(scene: &Scene, view: &View, vp: Mat4, shadow_size: i32, pose: Eye) -> Self {
        let sun = view.daylight.sun(scene.mesh.season);
        let half = scene.site.x().hypot(scene.site.z());
        // Fit the sun map to the live view, independently of the size and
        // centre of the streamed snapshot. A small park can stay on a
        // fixed map for the whole visit.
        let origin = view.camera.focus.with_y(0.);
        let (a, center) = if view.camera.walk {
            (38., if half <= 32. { Vec3::ZERO } else { origin })
        } else if half <= 32. {
            (half + 4., Vec3::ZERO)
        } else {
            let extent = pose.span.clamp(19., half + 8.);
            (extent, origin.clamp_length_max(half + 8. - extent))
        };
        let center = center + Vec3::Y * (a * 0.19).min(5.);
        let mut light = glam::camera::rh::proj::opengl::orthographic(-a, a, -a, a, 1., a * 3.4)
            * glam::camera::rh::view::look_at_mat4(sun * (a * 1.68), Vec3::ZERO, Vec3::Y)
            * Mat4::from_translation(-center);
        let step = 2. / shadow_size as f32;
        light.w_axis.x = (light.w_axis.x / step).round() * step;
        light.w_axis.y = (light.w_axis.y / step).round() * step;
        Self {
            light,
            inverse_vp: vp.inverse(),
            sun,
            eye: view.camera.focus,
            season: scene.mesh.season as i32,
            warmth: view.daylight.warmth(),
            walk: view.camera.walk,
        }
    }

    unsafe fn bind(&self, gl: &gl::Context, program: gl::Program) {
        unsafe {
            let loc = |s| gl.get_uniform_location(program, s);
            for (name, m) in [("inverse_vp", self.inverse_vp), ("light", self.light)] {
                gl.uniform_matrix_4_f32_slice(loc(name).as_ref(), false, &m.to_cols_array());
            }
            for (name, p) in [("sun", self.sun), ("eye", self.eye)] {
                gl.uniform_3_f32(loc(name).as_ref(), p.x, p.y, p.z);
            }
            gl.uniform_1_i32(loc("season").as_ref(), self.season);
            gl.uniform_1_i32(loc("walk").as_ref(), self.walk as i32);
            gl.uniform_1_f32(loc("warmth").as_ref(), self.warmth);
            gl.uniform_1_i32(loc("depth_tex").as_ref(), 0);
        }
    }
}

fn reflected_projection(vp: Mat4) -> Mat4 {
    let level = crate::terrain::garden::Kind::Water.height();
    vp * Mat4::from_translation(Vec3::Y * (2. * level)) * Mat4::from_scale(Vec3::new(1., -1., 1.))
}

// Four positions in a rotated grid. Apply the offset *after* projection so
// the whole scene moves by the same fraction of a pixel at every depth.
const STILL_GRID: [[f32; 2]; 4] = [
    [-0.375, -0.125],
    [0.125, -0.375],
    [0.375, 0.125],
    [-0.125, 0.375],
];

fn shifted_projection(vp: Mat4, width: i32, height: i32, [x, y]: [f32; 2]) -> Mat4 {
    Mat4::from_translation(Vec3::new(2. * x / width as f32, 2. * y / height as f32, 0.)) * vp
}

impl Renderer {
    pub fn initialize(&self, gl: &gl::Context, laptop: bool, compact: bool) -> Result<(), String> {
        // eframe has made the window's GL context current in its app creator.
        *self.0.lock().unwrap() = Some(unsafe { Device::new(gl, laptop, compact)? });
        Ok(())
    }

    pub fn callback(&self, r: egui::Rect, scene: Arc<Scene>, view: View) -> egui::PaintCallback {
        let state = self.0.clone();
        let vp = view.camera.matrix(r);
        egui::PaintCallback {
            rect: r,
            callback: Arc::new(eframe::egui_glow::CallbackFn::new(move |info, painter| {
                let mut device = state.lock().unwrap();
                let gl = painter.gl();
                // eframe owns the current GL context for the duration of this callback.
                unsafe {
                    let Some(dev) = device.as_mut() else { return };
                    if dev.sync_profile {
                        gl.finish();
                        let start = std::time::Instant::now();
                        if let Some(q) = dev.gpu_query {
                            gl.begin_query(gl::TIME_ELAPSED, q);
                        }
                        dev.paint(gl, &info, vp, &scene, &view, 0);
                        if dev.gpu_query.is_some() {
                            gl.end_query(gl::TIME_ELAPSED);
                        }
                        gl.finish();
                        dev.draw_ms = start.elapsed().as_secs_f64() * 1000.;
                        dev.gpu_ms = dev.gpu_query.and_then(|q| {
                            let ns = gl.get_query_parameter_u64(q, gl::QUERY_RESULT);
                            (ns > 0).then_some(ns as f64 / 1e6)
                        });
                        // Latch the first error, including warm-up frames that
                        // the benchmark omits. Never poll in interactive use.
                        if dev.gl_error == gl::NO_ERROR {
                            dev.gl_error = gl.get_error();
                        }
                    } else {
                        let samples = if view.still { STILL_GRID.len() } else { 1 };
                        for sample in 0..samples {
                            dev.paint(gl, &info, vp, &scene, &view, sample);
                        }
                    }
                }
            })),
        }
    }
    pub(crate) fn profile_stats(&self) -> (f64, usize, Option<u32>, Option<f64>) {
        self.0
            .lock()
            .unwrap()
            .as_ref()
            .map_or((0., 0, None, None), |d| {
                (
                    d.draw_ms,
                    d.submitted,
                    d.sync_profile.then_some(d.gl_error),
                    d.gpu_ms,
                )
            })
    }
    pub fn destroy(&self, gl: &gl::Context) {
        if let Some(device) = self.0.lock().unwrap().take() {
            unsafe {
                if let Some(q) = device.gpu_query {
                    gl.delete_query(q);
                }
                device.grass.destroy(gl);
                device.post.destroy(gl);
                gl.delete_program(device.program);
                if let Some(Some(program)) = device.static_plants.into_inner() {
                    gl.delete_program(program);
                }
                gl.delete_vertex_array(device.vao);
                gl.delete_buffer(device.vbo);
                gl.delete_vertex_array(device.previous.0);
                gl.delete_buffer(device.previous.1);
                gl.delete_vertex_array(device.preview_vao);
                gl.delete_buffer(device.preview_vbo);
                gl.delete_framebuffer(device.fbo);
                gl.delete_texture(device.shadow_map);
                gl.delete_sampler(device.blockers);
            }
        }
    }
}

impl Device {
    unsafe fn new(gl: &gl::Context, laptop: bool, compact: bool) -> Result<Self, String> {
        unsafe {
            let profiling = std::env::var_os("MIYAWAKI_PROFILE").is_some();
            let sync_profile = profiling && std::env::var_os("MIYAWAKI_SYNC_GL").is_some();
            let window_samples = gl.get_parameter_i32(gl::SAMPLES);
            if profiling {
                println!(
                    "OpenGL {} on {} (window samples {window_samples})",
                    gl.get_parameter_string(gl::VERSION),
                    gl.get_parameter_string(gl::RENDERER)
                );
            }
            let program = shaders::program(gl, false)?;
            let post = post::Pipeline::new(gl, compact)?;
            let grass = grass::Grass::new(gl)?;
            let buffers = || {
                let vao = gl.create_vertex_array()?;
                let vbo = gl.create_buffer()?;
                gl.bind_vertex_array(Some(vao));
                gl.bind_buffer(gl::ARRAY_BUFFER, Some(vbo));
                gl.enable_vertex_attrib_array(0);
                gl.vertex_attrib_pointer_f32(0, 3, gl::FLOAT, false, 16, 0);
                gl.enable_vertex_attrib_array(1);
                gl.vertex_attrib_pointer_f32(1, 4, gl::UNSIGNED_INT_2_10_10_10_REV, true, 16, 12);
                Ok::<_, String>((vao, vbo))
            };
            let (vao, vbo) = buffers()?;
            let spare = buffers()?;
            let (preview_vao, preview_vbo) = buffers()?;
            let shadow_size = shadow_resolution(laptop).min(post.limit);
            let shadow_map = gl.create_texture()?;
            shadow_storage(gl, shadow_map, shadow_size);
            for (key, value) in [
                (gl::TEXTURE_MIN_FILTER, gl::LINEAR),
                (gl::TEXTURE_MAG_FILTER, gl::LINEAR),
                (gl::TEXTURE_COMPARE_MODE, gl::COMPARE_REF_TO_TEXTURE),
                (gl::TEXTURE_COMPARE_FUNC, gl::LEQUAL),
                (gl::TEXTURE_WRAP_S, gl::CLAMP_TO_EDGE),
                (gl::TEXTURE_WRAP_T, gl::CLAMP_TO_EDGE),
            ] {
                gl.tex_parameter_i32(gl::TEXTURE_2D, key, value as _);
            }
            // A second sampler views the same texture as raw blocker depths.
            let blockers = gl.create_sampler()?;
            for (key, value) in [
                (gl::TEXTURE_MIN_FILTER, gl::NEAREST),
                (gl::TEXTURE_MAG_FILTER, gl::NEAREST),
                (gl::TEXTURE_WRAP_S, gl::CLAMP_TO_EDGE),
                (gl::TEXTURE_WRAP_T, gl::CLAMP_TO_EDGE),
            ] {
                gl.sampler_parameter_i32(blockers, key, value as _);
            }
            let previous = gl.get_parameter_framebuffer(gl::FRAMEBUFFER_BINDING);
            let fbo = gl.create_framebuffer()?;
            gl.bind_framebuffer(gl::FRAMEBUFFER, Some(fbo));
            gl.framebuffer_texture_2d(
                gl::FRAMEBUFFER,
                gl::DEPTH_ATTACHMENT,
                gl::TEXTURE_2D,
                Some(shadow_map),
                0,
            );
            gl.draw_buffer(gl::NONE);
            gl.read_buffer(gl::NONE);
            let status = gl.check_framebuffer_status(gl::FRAMEBUFFER);
            gl.bind_framebuffer(gl::FRAMEBUFFER, previous);
            if status != gl::FRAMEBUFFER_COMPLETE {
                return Err(format!(
                    "Could not initialize the shadow map (OpenGL {status:#x})"
                ));
            }
            Ok(Self {
                program,
                static_plants: Default::default(),
                post,
                grass,
                vao,
                vbo,
                previous: spare,
                capacity: [0; 2],
                preview_vao,
                preview_vbo,
                shadow_map,
                blockers,
                shadow_size,
                shadow_light: Mat4::ZERO,
                shadow_eye: None,
                mirror_view: None,
                window_samples,
                report_view: profiling,
                sync_profile,
                // Leave ordinary profiles, captures and the interactive
                // renderer free of GL queries and their synchronization.
                gpu_query: if sync_profile && std::env::var_os("MIYAWAKI_GPU_TIMER").is_some() {
                    gl.create_query().ok()
                } else {
                    None
                },
                gpu_ms: None,
                draw_ms: 0.,
                gl_error: gl::NO_ERROR,
                submitted: 0,
                fbo,
                scene: Weak::new(),
                ghost: Weak::new(),
            })
        }
    }

    unsafe fn upload(&mut self, gl: &gl::Context, scene: &Arc<Scene>) {
        unsafe {
            let vertices = &scene.mesh.vertices;
            let offset = |v: usize| (v * size_of::<crate::mesh::Vertex>()) as i32;
            // Avoid asking the driver to stage an entire mature forest in
            // one allocation. Destinations stay contiguous and triangle order
            // is unchanged even if a chunk ends in the middle of a triangle.
            let stream = |range: std::ops::Range<usize>| {
                const CHUNK: usize = 4 * 1024 * 1024 / size_of::<crate::mesh::Vertex>();
                let start = range.start;
                for (i, chunk) in vertices[range].chunks(CHUNK).enumerate() {
                    gl.buffer_sub_data_u8_slice(
                        gl::ARRAY_BUFFER,
                        offset(start + i * CHUNK),
                        bytemuck::cast_slice(chunk),
                    );
                }
            };
            let partial =
                !scene.draw_list.copies.is_empty() && self.scene.ptr_eq(&scene.draw_list.source);
            if scene.scope.laptop && !partial {
                // Laptop streams full rebuilds into a single buffer. Keep the
                // spare only while a walk can copy unchanged chunks from it.
                if self.capacity[1] != 0 {
                    gl.bind_buffer(gl::ARRAY_BUFFER, Some(self.previous.1));
                    gl.buffer_data_size(gl::ARRAY_BUFFER, 0, gl::STREAM_DRAW);
                    gl.bind_buffer(gl::ARRAY_BUFFER, Some(self.vbo));
                    self.capacity[1] = 0;
                }
                self.capacity[0] = vertices.len();
                gl.buffer_data_u8_slice(
                    gl::ARRAY_BUFFER,
                    bytemuck::cast_slice(vertices),
                    gl::STREAM_DRAW,
                );
                self.scene = Arc::downgrade(scene);
                return;
            }
            // Write the spare buffer even during growth. Leave the last draw
            // alone while the driver consumes it, and keep a little room for
            // new shoots between uploads. Release large unused allocations.
            std::mem::swap(&mut self.vao, &mut self.previous.0);
            std::mem::swap(&mut self.vbo, &mut self.previous.1);
            self.capacity.swap(0, 1);
            gl.bind_vertex_array(Some(self.vao));
            gl.bind_buffer(gl::ARRAY_BUFFER, Some(self.vbo));
            if self.capacity[0] < vertices.len()
                || self.capacity[0] > vertices.len() + 4 * 1024 * 1024
            {
                // Full-detail overviews can grow by more than 12 MiB across
                // two zoom steps. Leave room for the second write to this VBO
                // while keeping the smaller allowance on laptops and in Walk.
                let extra = if !scene.scope.laptop
                    && !scene.scope.walk
                    && vertices.len() >= 4 * 1024 * 1024
                {
                    1536 * 1024
                } else {
                    768 * 1024
                };
                self.capacity[0] = vertices.len() + (vertices.len() / 3).min(extra);
                gl.buffer_data_size(gl::ARRAY_BUFFER, offset(self.capacity[0]), gl::DYNAMIC_DRAW);
            }
            if partial {
                // Previous and destination buffers never alias. The worker
                // verified identical bytes, even after a change of LOD.
                gl.bind_buffer(gl::COPY_READ_BUFFER, Some(self.previous.1));
                let mut start = 0;
                for (_, dst) in &scene.draw_list.copies {
                    stream(start..dst.start);
                    start = dst.end;
                }
                stream(start..vertices.len());
                // Finish host writes before queuing any device reads.
                for (src, dst) in &scene.draw_list.copies {
                    gl.copy_buffer_sub_data(
                        gl::COPY_READ_BUFFER,
                        gl::ARRAY_BUFFER,
                        offset(*src),
                        offset(dst.start),
                        offset(dst.len()),
                    );
                }
                gl.bind_buffer(gl::COPY_READ_BUFFER, None);
            } else {
                stream(0..vertices.len());
            }
            self.scene = Arc::downgrade(scene);
        }
    }

    // Share the eye and the split weights between the sun, water and color
    // passes. Only the culling frustum changes between those passes.
    unsafe fn vegetation(
        &self,
        gl: &gl::Context,
        program: gl::Program,
        scene: &Scene,
        matrix: Mat4,
        eye: Option<Eye>,
    ) -> usize {
        unsafe {
            let coverage = gl.get_uniform_location(program, "coverage");
            let mut last = 1.;
            gl.uniform_1_f32(coverage.as_ref(), last);
            let mut count = 0;
            scene.draw_list.draw(scene, matrix, eye, |range, alpha| {
                if alpha != last {
                    gl.uniform_1_f32(coverage.as_ref(), alpha);
                    last = alpha;
                }
                count += range.len();
                gl.draw_arrays(gl::TRIANGLES, range.start as i32, range.len() as i32);
            });
            count
        }
    }

    unsafe fn shadows(&mut self, gl: &gl::Context, scene: &Scene, light: Mat4, eye: Option<Eye>) {
        unsafe {
            let laptop = scene.scope.laptop;
            let size = self.shadow_size;
            let pass = gl.get_uniform_location(self.program, "pass");
            gl.disable(gl::SCISSOR_TEST);
            gl.bind_texture(gl::TEXTURE_2D, None);
            gl.bind_framebuffer(gl::FRAMEBUFFER, Some(self.fbo));
            gl.viewport(0, 0, size, size);
            gl.clear(gl::DEPTH_BUFFER_BIT);
            gl.uniform_1_i32(pass.as_ref(), 0);
            let origin = light.w_axis.truncate().truncate() * (size as f32 * 0.5);
            gl.uniform_2_f32(
                gl.get_uniform_location(self.program, "shadow_origin")
                    .as_ref(),
                origin.x.round(),
                origin.y.round(),
            );
            gl.uniform_1_f32(
                gl.get_uniform_location(self.program, "coverage").as_ref(),
                1.,
            );
            if laptop || !scene.ground_casters.is_empty() {
                gl.enable(gl::POLYGON_OFFSET_FILL);
                gl.polygon_offset(1., 1.);
            }
            if !scene.ground_casters.is_empty() {
                let rocks = &scene.ground_casters;
                gl.draw_arrays(gl::TRIANGLES, rocks.start as i32, rocks.len() as i32);
                if !laptop {
                    gl.disable(gl::POLYGON_OFFSET_FILL);
                }
            }
            self.vegetation(gl, self.program, scene, light, eye);
            gl.disable(gl::POLYGON_OFFSET_FILL);
            self.shadow_light = light;
            self.shadow_eye = eye;
            self.mirror_view = None;
        }
    }

    unsafe fn stream(&mut self, gl: &gl::Context, vertices: &[crate::mesh::Vertex]) {
        // The clipped floor, placement preview and ghost share a streaming
        // buffer. Each new use invalidates the remembered ghost.
        self.ghost = Weak::new();
        unsafe {
            gl.bind_vertex_array(Some(self.preview_vao));
            gl.bind_buffer(gl::ARRAY_BUFFER, Some(self.preview_vbo));
            gl.buffer_data_u8_slice(
                gl::ARRAY_BUFFER,
                bytemuck::cast_slice(vertices),
                gl::STREAM_DRAW,
            );
        }
    }

    unsafe fn paint(
        &mut self,
        gl: &gl::Context,
        info: &egui::PaintCallbackInfo,
        vp: Mat4,
        scene: &Arc<Scene>,
        view: &View,
        sample: usize,
    ) {
        unsafe {
            let v = info.viewport_in_pixels();
            if v.width_px <= 0 || v.height_px <= 0 {
                return;
            }
            gl.active_texture(gl::TEXTURE0);
            let window = post::Window::current(gl, &v);
            let laptop = scene.scope.laptop;
            let frame = self.post.prepare(gl, window, self.window_samples, view);
            let hdr = frame.is_some_and(|f| f.post);
            if !hdr && sample > 0 {
                return;
            }
            let size = frame
                .as_ref()
                .map_or([v.width_px, v.height_px], post::Frame::size);
            let [width, height] = size;
            let mirror = self.post.mirror(gl, window, size, view);
            let options = view.options;
            // The park normally owns a single-sample target with MSAA off.
            // Cover the native ghost overlay and a failed allocation as well.
            let restore_msaa =
                !options.msaa && self.window_samples > 1 && gl.is_enabled(gl::MULTISAMPLE);
            if restore_msaa {
                gl.disable(gl::MULTISAMPLE);
            }
            let multisampled = frame.as_ref().map_or(
                options.msaa && self.window_samples > 1,
                post::Frame::multisampled,
            );
            let projection = if view.still && hdr {
                shifted_projection(vp, width, height, STILL_GRID[sample])
            } else {
                vp
            };

            gl.use_program(Some(self.program));
            gl.bind_vertex_array(Some(self.vao));
            gl.bind_buffer(gl::ARRAY_BUFFER, Some(self.vbo));
            gl.disable(gl::BLEND);
            gl.enable(gl::DEPTH_TEST);
            gl.depth_mask(true);
            gl.depth_func(gl::LESS);

            // Retain only identity. A completed callback must not pin the
            // previous geometry through the next background rebuild.
            let changed = self.scene.as_ptr() != Arc::as_ptr(scene);
            if changed {
                self.upload(gl, scene);
                self.mirror_view = None;
            }
            // Return the full depth allocation to the driver while shadows
            // are off. Keep the sampler and FBO complete across transitions.
            let shadow_size = if options.shadows {
                shadow_resolution(laptop).min(self.post.limit)
            } else {
                1
            };
            if self.shadow_size != shadow_size {
                shadow_storage(gl, self.shadow_map, shadow_size);
                self.shadow_size = shadow_size;
                self.shadow_light = Mat4::ZERO;
            }
            let pose = Eye::new(view.camera, info.viewport);
            let lighting = Lighting::new(scene, view, projection, shadow_size, pose);
            // Only model weights can lag a late upload. Keep the shadow
            // projection, sun and camera on the actual view.
            let pose = view.lod_eye.unwrap_or(pose);
            lighting.bind(gl, self.program);
            let loc = |s| gl.get_uniform_location(self.program, s);
            gl.uniform_1_i32(loc("blockers").as_ref(), 1);
            gl.uniform_1_i32(loc("mirror_tex").as_ref(), 2);
            gl.uniform_1_i32(loc("shadows").as_ref(), options.shadows as i32);
            let eye = (view.camera.walk || scene.draw_list.blends()).then_some(pose);
            if options.shadows
                && (changed || self.shadow_light != lighting.light || self.shadow_eye != eye)
            {
                self.shadows(gl, scene, lighting.light, eye);
            }
            gl.bind_texture(gl::TEXTURE_2D, Some(self.shadow_map));
            gl.active_texture(gl::TEXTURE1);
            gl.bind_sampler(1, Some(self.blockers));
            gl.bind_texture(gl::TEXTURE_2D, Some(self.shadow_map));
            gl.active_texture(gl::TEXTURE2);

            let program = self.program;
            let loc = |s| gl.get_uniform_location(program, s);
            let pass = loc("pass");
            let project = |m: Mat4| {
                gl.uniform_matrix_4_f32_slice(loc("view_proj").as_ref(), false, &m.to_cols_array())
            };
            gl.uniform_1_i32(loc("laptop").as_ref(), laptop as i32);
            gl.uniform_1_i32(loc("multisampled").as_ref(), multisampled as i32);
            gl.uniform_1_i32(loc("hdr").as_ref(), hdr as i32);
            gl.uniform_1_i32(loc("ground_cover").as_ref(), scene.ground_cover as i32);
            gl.uniform_2_f32(loc("site").as_ref(), scene.site.x(), scene.site.z());
            gl.uniform_1_f32(loc("grid_step").as_ref(), view.camera.grid_step());
            gl.uniform_1_i32(
                loc("grid").as_ref(),
                (view.grid && !view.camera.walk) as i32,
            );
            gl.uniform_1_f32(
                loc("water_time").as_ref(),
                if options.water_motion {
                    view.water_time
                } else {
                    0.
                },
            );
            gl.uniform_1_f32(
                loc("breeze").as_ref(),
                if options.wind { view.breeze } else { 0. },
            );
            gl.uniform_2_f32(loc("resolution").as_ref(), width as f32, height as f32);
            let origin = if frame.is_some() {
                [0, 0]
            } else {
                [v.left_px, v.from_bottom_px]
            };
            gl.uniform_2_f32(
                loc("viewport_origin").as_ref(),
                origin[0] as f32,
                origin[1] as f32,
            );

            if let Some(target) = mirror {
                // Reflection geometry only changes with the scene, sun or
                // camera. Water ripples distort the cached image at draw time.
                let key = MirrorView {
                    projection: vp,
                    light: lighting.light,
                    size,
                    shadows: options.shadows,
                    lod_eye: view.lod_eye,
                };
                if self.mirror_view.as_ref() != Some(&key) {
                    gl.disable(gl::SCISSOR_TEST);
                    target.bind(gl);
                    gl.clear_buffer_f32_slice(gl::COLOR, 0, &[0.; 4]);
                    gl.clear(gl::DEPTH_BUFFER_BIT);
                    let reflected = reflected_projection(vp);
                    project(reflected);
                    gl.uniform_1_i32(pass.as_ref(), 8);
                    self.vegetation(gl, program, scene, reflected, eye);
                    self.mirror_view = Some(key);
                }
            } else {
                self.mirror_view = None;
            }

            if let Some(frame) = frame {
                gl.disable(gl::SCISSOR_TEST);
                frame.begin(gl);
            } else {
                window.restore(gl);
            }
            if self.report_view {
                self.report_view = false;
                let path = if hdr {
                    "HDR"
                } else if frame.is_some() {
                    "RGBA8"
                } else {
                    "direct"
                };
                let samples = if multisampled {
                    gl.get_parameter_i32(gl::SAMPLES)
                } else {
                    1
                };
                println!("Park {width} x {height} px, {path}, {samples}x sampling");
            }
            gl.bind_texture(gl::TEXTURE_2D, mirror.map(|t| t.color));
            gl.uniform_1_i32(loc("has_mirror").as_ref(), mirror.is_some() as i32);
            gl.active_texture(gl::TEXTURE0);
            // Keep culling, the sun map and pond reflections at the original
            // viewpoint across all the subpixel samples of one export.
            project(projection);
            gl.uniform_1_f32(loc("sample_phase").as_ref(), sample as f32 * 0.25);
            gl.clear(gl::DEPTH_BUFFER_BIT);
            gl.uniform_1_i32(pass.as_ref(), 2);
            let (start, floor) =
                if cfg!(target_os = "macos") && view.camera.walk && scene.ground_end >= 6 {
                    // Only replace the first quad of terrain::build. Preserve
                    // vertex IDs on the paths so the boards keep their grain.
                    let color = scene.mesh.vertices[0][3];
                    let (floor, count) = floor::visible(projection, scene.site, color);
                    if count > 0 {
                        self.stream(gl, &floor[..count]);
                        gl.draw_arrays(gl::TRIANGLE_FAN, 0, count as i32);
                        gl.bind_vertex_array(Some(self.vao));
                        gl.bind_buffer(gl::ARRAY_BUFFER, Some(self.vbo));
                    }
                    (6, count)
                } else {
                    (0, 0)
                };
            let mut paving = false;
            let ground = floor
                + scene
                    .draw_list
                    .draw_ground(scene, projection, start, |range, ordered| {
                        // Paths are flat, viewed from above and ordered over
                        // soil and water. Let paint order resolve coplanar
                        // junctions, while writing real depth for later draws.
                        if paving != ordered {
                            paving = ordered;
                            gl.depth_func(if paving { gl::ALWAYS } else { gl::LESS });
                        }
                        gl.draw_arrays(gl::TRIANGLES, range.start as i32, range.len() as i32);
                    });
            if paving {
                gl.depth_func(gl::LESS);
            }
            gl.uniform_1_i32(pass.as_ref(), 3);
            if multisampled && view.camera.walk {
                gl.enable(gl::SAMPLE_ALPHA_TO_COVERAGE);
                gl.enable(gl::SAMPLE_ALPHA_TO_ONE);
            }
            // Compile only on first use. Drivers that reject the optional
            // specialization keep the general shader for this context.
            let static_plants = if view.camera.walk
                && laptop
                && !options.wind
                && !options.shadows
                && !hdr
                && !multisampled
            {
                *self.static_plants.get_or_init(|| {
                    shaders::program(gl, true)
                        .inspect_err(|e| eprintln!("Using general park shader. {e}"))
                        .ok()
                })
            } else {
                None
            };
            if let Some(p) = static_plants {
                gl.use_program(Some(p));
                lighting.bind(gl, p);
                let loc = |s| gl.get_uniform_location(p, s);
                gl.uniform_matrix_4_f32_slice(
                    loc("view_proj").as_ref(),
                    false,
                    &projection.to_cols_array(),
                );
                gl.uniform_1_i32(loc("ground_cover").as_ref(), scene.ground_cover as i32);
                gl.uniform_1_i32(loc("blockers").as_ref(), 1);
                gl.uniform_1_i32(loc("mirror_tex").as_ref(), 2);
            }
            self.submitted =
                ground + self.vegetation(gl, static_plants.unwrap_or(program), scene, vp, eye);
            if static_plants.is_some() {
                gl.use_program(Some(program));
            }
            if multisampled && view.camera.walk {
                gl.disable(gl::SAMPLE_ALPHA_TO_COVERAGE);
                gl.disable(gl::SAMPLE_ALPHA_TO_ONE);
            }
            if view.camera.walk && options.grass && !scene.grass.is_empty() {
                gl.uniform_1_i32(pass.as_ref(), 7);
                self.submitted += self.grass.draw(gl, scene);
                gl.bind_vertex_array(Some(self.vao));
                gl.bind_buffer(gl::ARRAY_BUFFER, Some(self.vbo));
            }
            // Fill the far plane last. Early depth rejection can skip sky,
            // mountain and cloud shading behind opaque objects.
            gl.depth_func(gl::LEQUAL);
            gl.uniform_1_i32(pass.as_ref(), 1);
            gl.draw_arrays(gl::TRIANGLES, 0, 3);
            gl.depth_func(gl::LESS);
            if let Some(index) = view.selected
                && let Some(range) = scene.items.get(index)
            {
                gl.depth_func(gl::LEQUAL);
                gl.uniform_1_i32(pass.as_ref(), 4);
                let coverage = loc("coverage");
                scene
                    .draw_list
                    .draw_item(index, range.clone(), eye, |range, alpha| {
                        gl.uniform_1_f32(coverage.as_ref(), alpha);
                        gl.draw_arrays(gl::TRIANGLES, range.start as i32, range.len() as i32);
                    });
                gl.depth_func(gl::LESS);
            }
            if !view.preview.vertices.is_empty() {
                self.stream(gl, &view.preview.vertices);
                gl.uniform_1_i32(pass.as_ref(), 5);
                gl.draw_arrays(gl::TRIANGLES, 0, view.preview.vertices.len() as i32);
            }
            gl.bind_sampler(1, None);
            if !hdr {
                gl.active_texture(gl::TEXTURE2);
                gl.bind_texture(gl::TEXTURE_2D, None);
                gl.active_texture(gl::TEXTURE1);
                gl.bind_texture(gl::TEXTURE_2D, None);
                gl.active_texture(gl::TEXTURE0);
            }
            if let Some(frame) = frame {
                frame.present(gl, &self.post, window, &lighting, view, sample);
            }
            if let Some(ghost) = &view.ghost
                && !ghost.is_empty()
            {
                // The translucent design overlay owns its own depth pass.
                // Draw after composition to preserve the park's depth for AO.
                gl.use_program(Some(self.program));
                gl.enable(gl::DEPTH_TEST);
                if self.ghost.as_ptr() != Arc::as_ptr(ghost) {
                    self.stream(gl, ghost);
                    self.ghost = Arc::downgrade(ghost);
                } else {
                    gl.bind_vertex_array(Some(self.preview_vao));
                }
                // Isolate the nearest ghost surface. A single translucent layer
                // stays legible even when the alternative is inside the crown.
                gl.clear(gl::DEPTH_BUFFER_BIT);
                gl.uniform_1_i32(pass.as_ref(), 6);
                gl.color_mask(false, false, false, false);
                gl.draw_arrays(gl::TRIANGLES, 0, ghost.len() as i32);
                gl.color_mask(true, true, true, true);
                gl.depth_func(gl::EQUAL);
                gl.enable(gl::BLEND);
                gl.blend_func(gl::ONE, gl::ONE_MINUS_SRC_ALPHA);
                gl.draw_arrays(gl::TRIANGLES, 0, ghost.len() as i32);
                gl.disable(gl::BLEND);
                gl.depth_func(gl::LESS);
            }
            gl.bind_vertex_array(None);
            gl.bind_buffer(gl::ARRAY_BUFFER, None);
            gl.bind_texture(gl::TEXTURE_2D, None);
            gl.disable(gl::DEPTH_TEST);
            if restore_msaa {
                gl.enable(gl::MULTISAMPLE);
            }
        }
    }
}
