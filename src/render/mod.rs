use crate::camera::Camera;
use crate::mesh::{Mesh, Scene};
use eframe::glow::{self as gl, HasContext};
use glam::{Mat4, Vec3};
use std::sync::{Arc, Mutex, Weak};

const SIZE: i32 = 2048;
#[derive(Default, Clone)]
pub struct Renderer(Arc<Mutex<Option<Device>>>);

pub struct View {
    pub camera: Camera,
    pub grid: bool,
    pub selected: Option<usize>,
    pub preview: Mesh,
    pub ghost: Option<Arc<Vec<crate::mesh::Vertex>>>,
}

struct Device {
    program: gl::Program,
    vao: gl::VertexArray,
    vbo: gl::Buffer,
    preview_vao: gl::VertexArray,
    preview_vbo: gl::Buffer,
    shadow_map: gl::Texture,
    shadow_size: i32,
    sync_profile: bool,
    draw_ms: f64,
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
                    let dev = device.get_or_insert_with(|| Device::new(gl));
                    if dev.sync_profile {
                        gl.finish();
                        let start = std::time::Instant::now();
                        dev.paint(gl, info, vp, &scene, &view);
                        gl.finish();
                        dev.draw_ms = start.elapsed().as_secs_f64() * 1000.;
                    } else {
                        dev.paint(gl, info, vp, &scene, &view);
                    }
                }
            })),
        });
    }
    pub fn draw_ms(&self) -> f64 {
        self.0
            .lock()
            .unwrap()
            .as_ref()
            .map_or(0., |dev| dev.draw_ms)
    }
    pub fn destroy(&self, gl: &gl::Context) {
        if let Some(device) = self.0.lock().unwrap().take() {
            unsafe {
                gl.delete_program(device.program);
                gl.delete_vertex_array(device.vao);
                gl.delete_buffer(device.vbo);
                gl.delete_vertex_array(device.preview_vao);
                gl.delete_buffer(device.preview_vbo);
                gl.delete_framebuffer(device.fbo);
                gl.delete_texture(device.shadow_map);
            }
        }
    }
}

impl Device {
    unsafe fn new(gl: &gl::Context) -> Self {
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
            let (preview_vao, preview_vbo) = buffers();
            let shadow_map = gl.create_texture().unwrap();
            gl.bind_texture(gl::TEXTURE_2D, Some(shadow_map));
            gl.tex_image_2d(
                gl::TEXTURE_2D,
                0,
                gl::DEPTH_COMPONENT24 as _,
                SIZE,
                SIZE,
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
                preview_vao,
                preview_vbo,
                shadow_map,
                shadow_size: SIZE,
                sync_profile: std::env::var_os("MIYAWAKI_PROFILE").is_some()
                    && std::env::var_os("MIYAWAKI_SYNC_GL").is_some(),
                draw_ms: 0.,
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
            let light = glam::camera::rh::proj::opengl::orthographic(-a, a, -a, a, 1., a * 3.4)
                * glam::camera::rh::view::look_at_mat4(
                    scene.shadow_center + scene.mesh.season.sun() * (a * 1.68),
                    scene.shadow_center,
                    Vec3::Y,
                );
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
            let end = scene.mesh.vertices.len() as i32;
            let ground = scene.ground_end as i32;
            // Keep static geometry and its sun depth map resident when the camera moves.
            // Only keep identity here. Once egui releases the callback the
            // previous scene's memory can be recycled for animation.
            let key = Arc::downgrade(scene);
            if !self.scene.ptr_eq(&key) {
                self.scene = key;
                gl.buffer_data_u8_slice(
                    gl::ARRAY_BUFFER,
                    bytemuck::cast_slice(&scene.mesh.vertices),
                    gl::STREAM_DRAW,
                );
                let old = gl.get_parameter_framebuffer(gl::FRAMEBUFFER_BINDING);
                gl.disable(gl::SCISSOR_TEST);
                let size = if laptop { SIZE / 2 } else { SIZE };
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
                gl.draw_arrays(gl::TRIANGLES, ground, end - ground);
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
            gl.draw_arrays(gl::TRIANGLES, ground, end - ground);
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
