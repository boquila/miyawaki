use crate::camera::Camera;
use crate::mesh::{Mesh, Scene};
use eframe::glow::{self as gl, HasContext};
use glam::{Mat4, Vec3};
use std::sync::{Arc, Mutex, Weak};

fn shadow_resolution(laptop: bool) -> i32 {
    if laptop { 1024 } else { 2048 }
}

#[derive(Default, Clone)]
pub struct Renderer(Arc<Mutex<Option<Device>>>);

pub struct View {
    pub camera: Camera,
    pub water_time: f32,
    pub grid: bool,
    pub selected: Option<usize>,
    pub preview: Mesh,
    pub ghost: Option<Arc<Vec<crate::mesh::Vertex>>>,
}

struct Device {
    program: gl::Program,
    vao: gl::VertexArray,
    vbo: gl::Buffer,
    previous: (gl::VertexArray, gl::Buffer),
    // Vertex counts in the active and spare buffers, respectively.
    capacity: [usize; 2],
    preview_vao: gl::VertexArray,
    preview_vbo: gl::Buffer,
    shadow_map: gl::Texture,
    shadow_size: i32,
    multisampled: bool,
    sync_profile: bool,
    draw_ms: f64,
    gl_error: u32,
    submitted: usize,
    fbo: gl::Framebuffer,
    scene: Weak<Scene>,
    ghost: Weak<Vec<crate::mesh::Vertex>>,
}

impl Renderer {
    pub fn paint(&self, p: &egui::Painter, r: egui::Rect, scene: Arc<Scene>, view: View) {
        let state = self.0.clone();
        let vp = view.camera.matrix(r);
        p.add(egui::PaintCallback {
            rect: r,
            callback: Arc::new(eframe::egui_glow::CallbackFn::new(move |info, painter| {
                let mut device = state.lock().unwrap();
                let gl = painter.gl();
                // eframe owns the current GL context for the duration of this callback.
                unsafe {
                    let dev = device.get_or_insert_with(|| Device::new(gl, scene.scope.laptop));
                    if dev.sync_profile {
                        gl.finish();
                        let start = std::time::Instant::now();
                        dev.paint(gl, info, vp, &scene, &view);
                        gl.finish();
                        dev.draw_ms = start.elapsed().as_secs_f64() * 1000.;
                        // Latch the first error, including warm-up frames that
                        // the benchmark omits. Never poll in interactive use.
                        if dev.gl_error == gl::NO_ERROR {
                            dev.gl_error = gl.get_error();
                        }
                    } else {
                        dev.paint(gl, info, vp, &scene, &view);
                    }
                }
            })),
        });
    }
    pub(crate) fn profile_stats(&self) -> (f64, usize, Option<u32>) {
        self.0.lock().unwrap().as_ref().map_or((0., 0, None), |d| {
            (d.draw_ms, d.submitted, d.sync_profile.then_some(d.gl_error))
        })
    }
    pub fn destroy(&self, gl: &gl::Context) {
        if let Some(device) = self.0.lock().unwrap().take() {
            unsafe {
                gl.delete_program(device.program);
                gl.delete_vertex_array(device.vao);
                gl.delete_buffer(device.vbo);
                gl.delete_vertex_array(device.previous.0);
                gl.delete_buffer(device.previous.1);
                gl.delete_vertex_array(device.preview_vao);
                gl.delete_buffer(device.preview_vbo);
                gl.delete_framebuffer(device.fbo);
                gl.delete_texture(device.shadow_map);
            }
        }
    }
}

impl Device {
    unsafe fn new(gl: &gl::Context, laptop: bool) -> Self {
        unsafe {
            let program = gl.create_program().unwrap();
            for (kind, src) in [
                (gl::VERTEX_SHADER, include_str!("park.vert")),
                (gl::FRAGMENT_SHADER, include_str!("park.frag")),
            ] {
                let shader = gl.create_shader(kind).unwrap();
                gl.shader_source(shader, src);
                gl.compile_shader(shader);
                assert!(
                    gl.get_shader_compile_status(shader),
                    "{}",
                    gl.get_shader_info_log(shader)
                );
                gl.attach_shader(program, shader);
                gl.delete_shader(shader);
            }
            gl.link_program(program);
            assert!(
                gl.get_program_link_status(program),
                "{}",
                gl.get_program_info_log(program)
            );
            let buffers = || {
                let vao = gl.create_vertex_array().unwrap();
                let vbo = gl.create_buffer().unwrap();
                gl.bind_vertex_array(Some(vao));
                gl.bind_buffer(gl::ARRAY_BUFFER, Some(vbo));
                gl.enable_vertex_attrib_array(0);
                gl.vertex_attrib_pointer_f32(0, 3, gl::FLOAT, false, 16, 0);
                gl.enable_vertex_attrib_array(1);
                gl.vertex_attrib_pointer_f32(1, 4, gl::UNSIGNED_INT_2_10_10_10_REV, true, 16, 12);
                (vao, vbo)
            };
            let (vao, vbo) = buffers();
            let spare = buffers();
            let (preview_vao, preview_vbo) = buffers();
            let shadow_size = shadow_resolution(laptop);
            let shadow_map = gl.create_texture().unwrap();
            gl.bind_texture(gl::TEXTURE_2D, Some(shadow_map));
            gl.tex_image_2d(
                gl::TEXTURE_2D,
                0,
                gl::DEPTH_COMPONENT24 as _,
                shadow_size,
                shadow_size,
                0,
                gl::DEPTH_COMPONENT,
                gl::UNSIGNED_INT,
                gl::PixelUnpackData::Slice(None),
            );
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
            let previous = gl.get_parameter_framebuffer(gl::FRAMEBUFFER_BINDING);
            let fbo = gl.create_framebuffer().unwrap();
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
            assert_eq!(
                gl.check_framebuffer_status(gl::FRAMEBUFFER),
                gl::FRAMEBUFFER_COMPLETE
            );
            gl.bind_framebuffer(gl::FRAMEBUFFER, previous);
            Self {
                program,
                vao,
                vbo,
                previous: spare,
                capacity: [0; 2],
                preview_vao,
                preview_vbo,
                shadow_map,
                shadow_size,
                multisampled: gl.get_parameter_i32(gl::SAMPLES) > 1,
                sync_profile: std::env::var_os("MIYAWAKI_PROFILE").is_some()
                    && std::env::var_os("MIYAWAKI_SYNC_GL").is_some(),
                draw_ms: 0.,
                gl_error: gl::NO_ERROR,
                submitted: 0,
                fbo,
                scene: Weak::new(),
                ghost: Weak::new(),
            }
        }
    }

    unsafe fn paint(
        &mut self,
        gl: &gl::Context,
        info: egui::PaintCallbackInfo,
        vp: Mat4,
        scene: &Arc<Scene>,
        view: &View,
    ) {
        unsafe {
            gl.use_program(Some(self.program));
            gl.bind_vertex_array(Some(self.vao));
            gl.bind_buffer(gl::ARRAY_BUFFER, Some(self.vbo));
            gl.disable(gl::BLEND);
            gl.enable(gl::DEPTH_TEST);
            gl.depth_mask(true);
            gl.depth_func(gl::LESS);
            gl.active_texture(gl::TEXTURE0);
            let loc = |s| gl.get_uniform_location(self.program, s);
            let pass = loc("pass");
            let mat = |s, m: Mat4| {
                gl.uniform_matrix_4_f32_slice(loc(s).as_ref(), false, &m.to_cols_array())
            };
            let a = scene.shadow_extent;
            let laptop = scene.scope.laptop;
            gl.uniform_1_i32(loc("laptop").as_ref(), laptop as i32);
            gl.uniform_2_f32(loc("site").as_ref(), scene.site.x(), scene.site.z());
            gl.uniform_1_f32(loc("grid_step").as_ref(), view.camera.grid_step());
            let mut light = glam::camera::rh::proj::opengl::orthographic(-a, a, -a, a, 1., a * 3.4)
                * glam::camera::rh::view::look_at_mat4(
                    scene.shadow_center + scene.mesh.season.sun() * (a * 1.68),
                    scene.shadow_center,
                    Vec3::Y,
                );
            let size = shadow_resolution(laptop);
            if view.camera.walk {
                let step = 2. / size as f32;
                light.w_axis.x = (light.w_axis.x / step).round() * step;
                light.w_axis.y = (light.w_axis.y / step).round() * step;
            }
            mat("view_proj", vp);
            mat("inverse_vp", vp.inverse());
            mat("light", light);
            gl.uniform_1_i32(loc("season").as_ref(), scene.mesh.season as i32);
            gl.uniform_1_i32(loc("walk").as_ref(), view.camera.walk as i32);
            gl.uniform_1_i32(
                loc("grid").as_ref(),
                (view.grid && !view.camera.walk) as i32,
            );
            gl.uniform_1_i32(loc("depth_tex").as_ref(), 0);
            gl.uniform_1_f32(loc("water_time").as_ref(), view.water_time);
            let coverage = loc("coverage");
            gl.uniform_3_f32(
                loc("eye").as_ref(),
                view.camera.focus.x,
                view.camera.focus.y,
                view.camera.focus.z,
            );
            let ground = scene.ground_end as i32;
            // Keep static geometry and its sun depth map resident when the camera moves.
            // Only keep identity here. Once egui releases the callback the
            // previous scene's memory can be recycled for animation.
            let key = Arc::downgrade(scene);
            if !self.scene.ptr_eq(&key) {
                let vertices = &scene.mesh.vertices;
                if !scene.walk.copies.is_empty() && self.scene.ptr_eq(&scene.walk.source) {
                    // Previous and destination buffers never alias. The worker
                    // verified identical bytes, even after a change of LOD.
                    std::mem::swap(&mut self.vao, &mut self.previous.0);
                    std::mem::swap(&mut self.vbo, &mut self.previous.1);
                    self.capacity.swap(0, 1);
                    gl.bind_vertex_array(Some(self.vao));
                    gl.bind_buffer(gl::ARRAY_BUFFER, Some(self.vbo));
                    gl.bind_buffer(gl::COPY_READ_BUFFER, Some(self.previous.1));
                    let offset = |v: usize| (v * size_of::<crate::mesh::Vertex>()) as i32;
                    // We write the spare buffer, never the active draw source.
                    // Give growing walks headroom and reuse the allocation on
                    // later turns instead of reallocating it every few metres.
                    if self.capacity[0] < vertices.len() {
                        self.capacity[0] = vertices.len() + (vertices.len() / 4).min(512 * 1024);
                        gl.buffer_data_size(
                            gl::ARRAY_BUFFER,
                            offset(self.capacity[0]),
                            gl::DYNAMIC_DRAW,
                        );
                    }
                    let mut start = 0;
                    for (_, dst) in &scene.walk.copies {
                        if start < dst.start {
                            gl.buffer_sub_data_u8_slice(
                                gl::ARRAY_BUFFER,
                                offset(start),
                                bytemuck::cast_slice(&vertices[start..dst.start]),
                            );
                        }
                        start = dst.end;
                    }
                    if start < vertices.len() {
                        gl.buffer_sub_data_u8_slice(
                            gl::ARRAY_BUFFER,
                            offset(start),
                            bytemuck::cast_slice(&vertices[start..]),
                        );
                    }
                    // Finish host writes before queuing any device reads.
                    for (src, dst) in &scene.walk.copies {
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
                    self.capacity[0] = vertices.len();
                    gl.buffer_data_u8_slice(
                        gl::ARRAY_BUFFER,
                        bytemuck::cast_slice(vertices),
                        gl::STREAM_DRAW,
                    );
                }
                self.scene = key;
                let old = gl.get_parameter_framebuffer(gl::FRAMEBUFFER_BINDING);
                gl.disable(gl::SCISSOR_TEST);
                if size != self.shadow_size {
                    gl.bind_texture(gl::TEXTURE_2D, Some(self.shadow_map));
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
                    self.shadow_size = size;
                }
                gl.bind_texture(gl::TEXTURE_2D, None);
                gl.bind_framebuffer(gl::FRAMEBUFFER, Some(self.fbo));
                gl.viewport(0, 0, size, size);
                gl.clear(gl::DEPTH_BUFFER_BIT);
                gl.uniform_1_i32(pass.as_ref(), 0);
                if laptop {
                    gl.enable(gl::POLYGON_OFFSET_FILL);
                    gl.polygon_offset(1., 1.);
                }
                scene.walk.draw(scene, light, None, |range, _| {
                    gl.draw_arrays(gl::TRIANGLES, range.start as i32, range.len() as i32);
                });
                gl.disable(gl::POLYGON_OFFSET_FILL);
                gl.bind_framebuffer(gl::FRAMEBUFFER, old);
                let v = info.viewport_in_pixels();
                gl.viewport(v.left_px, v.from_bottom_px, v.width_px, v.height_px);
                gl.enable(gl::SCISSOR_TEST);
            }
            gl.bind_texture(gl::TEXTURE_2D, Some(self.shadow_map));
            gl.clear(gl::DEPTH_BUFFER_BIT);
            gl.uniform_1_i32(pass.as_ref(), 2);
            gl.draw_arrays(gl::TRIANGLES, 0, ground);
            gl.uniform_1_i32(pass.as_ref(), 3);
            let mut last = 1.;
            gl.uniform_1_f32(coverage.as_ref(), last);
            self.submitted = ground as usize;
            let eye = glam::vec2(view.camera.focus.x, view.camera.focus.z);
            scene.walk.draw(scene, vp, Some(eye), |range, alpha| {
                if alpha != last {
                    if self.multisampled {
                        if alpha == 1. {
                            gl.disable(gl::SAMPLE_COVERAGE);
                        } else {
                            if last == 1. {
                                gl.enable(gl::SAMPLE_COVERAGE);
                            }
                            gl.sample_coverage(alpha.abs(), alpha < 0.);
                        }
                    } else {
                        gl.uniform_1_f32(coverage.as_ref(), alpha);
                    }
                    last = alpha;
                }
                self.submitted += range.len();
                gl.draw_arrays(gl::TRIANGLES, range.start as i32, range.len() as i32);
            });
            if self.multisampled && last != 1. {
                gl.disable(gl::SAMPLE_COVERAGE);
            }
            // Fill the far plane last. Early depth rejection can skip sky,
            // mountain and cloud shading behind opaque objects.
            gl.depth_func(gl::LEQUAL);
            gl.uniform_1_i32(pass.as_ref(), 1);
            gl.draw_arrays(gl::TRIANGLES, 0, 3);
            gl.depth_func(gl::LESS);
            if let Some(range) = view.selected.and_then(|i| scene.items.get(i)) {
                gl.depth_func(gl::LEQUAL);
                gl.uniform_1_i32(pass.as_ref(), 4);
                gl.draw_arrays(gl::TRIANGLES, range.start as i32, range.len() as i32);
                gl.depth_func(gl::LESS);
            }
            if let Some(ghost) = &view.ghost
                && !ghost.is_empty()
            {
                gl.bind_vertex_array(Some(self.preview_vao));
                if self.ghost.as_ptr() != Arc::as_ptr(ghost) {
                    gl.bind_buffer(gl::ARRAY_BUFFER, Some(self.preview_vbo));
                    gl.buffer_data_u8_slice(
                        gl::ARRAY_BUFFER,
                        bytemuck::cast_slice(ghost.as_slice()),
                        gl::STREAM_DRAW,
                    );
                    self.ghost = Arc::downgrade(ghost);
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
            if !view.preview.vertices.is_empty() {
                self.ghost = Weak::new();
                gl.bind_vertex_array(Some(self.preview_vao));
                gl.bind_buffer(gl::ARRAY_BUFFER, Some(self.preview_vbo));
                gl.buffer_data_u8_slice(
                    gl::ARRAY_BUFFER,
                    bytemuck::cast_slice(&view.preview.vertices),
                    gl::STREAM_DRAW,
                );
                gl.uniform_1_i32(pass.as_ref(), 5);
                gl.draw_arrays(gl::TRIANGLES, 0, view.preview.vertices.len() as i32);
            }
            gl.bind_vertex_array(None);
            gl.bind_buffer(gl::ARRAY_BUFFER, None);
            gl.bind_texture(gl::TEXTURE_2D, None);
            gl.disable(gl::DEPTH_TEST);
        }
    }
}
