//! The Detail path renders into linear floating-point color and a sampleable
//! depth buffer. Allocate only on viewport changes. The direct path also works
//! when the window has no multisampling or a driver rejects a target format.
use super::{HasContext, Lighting, gl, shaders};
use egui::epaint::ViewportInPixels;

#[derive(Clone, Copy)]
pub(super) struct Window<'a> {
    framebuffer: Option<gl::Framebuffer>,
    read: Option<gl::Framebuffer>,
    viewport: &'a ViewportInPixels,
}

impl<'a> Window<'a> {
    pub unsafe fn current(gl: &gl::Context, viewport: &'a ViewportInPixels) -> Self {
        unsafe {
            Self {
                framebuffer: gl.get_parameter_framebuffer(gl::DRAW_FRAMEBUFFER_BINDING),
                read: gl.get_parameter_framebuffer(gl::READ_FRAMEBUFFER_BINDING),
                viewport,
            }
        }
    }

    pub unsafe fn restore(&self, gl: &gl::Context) {
        unsafe {
            let v = self.viewport;
            gl.bind_framebuffer(gl::DRAW_FRAMEBUFFER, self.framebuffer);
            gl.bind_framebuffer(gl::READ_FRAMEBUFFER, self.read);
            gl.viewport(v.left_px, v.from_bottom_px, v.width_px, v.height_px);
            gl.enable(gl::SCISSOR_TEST);
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct Target {
    buffer: gl::Framebuffer,
    pub color: gl::Texture,
    depth: Option<gl::Texture>,
    size: [i32; 2],
}

impl Target {
    pub unsafe fn bind(&self, gl: &gl::Context) {
        unsafe {
            gl.bind_framebuffer(gl::FRAMEBUFFER, Some(self.buffer));
            gl.viewport(0, 0, self.size[0], self.size[1]);
        }
    }
}

// Record each created handle immediately so partial allocations can be
// released through the same path as an ordinary resize.
#[derive(Default)]
struct Storage {
    buffers: Vec<gl::Framebuffer>,
    textures: Vec<gl::Texture>,
    renderbuffers: Vec<gl::Renderbuffer>,
}

impl Storage {
    unsafe fn release(&mut self, gl: &gl::Context) {
        unsafe {
            for b in self.buffers.drain(..) {
                gl.delete_framebuffer(b);
            }
            for t in self.textures.drain(..) {
                gl.delete_texture(t);
            }
            for r in self.renderbuffers.drain(..) {
                gl.delete_renderbuffer(r);
            }
        }
    }

    unsafe fn framebuffer(&mut self, gl: &gl::Context) -> Result<gl::Framebuffer, String> {
        unsafe {
            let fbo = gl.create_framebuffer()?;
            self.buffers.push(fbo);
            gl.bind_framebuffer(gl::FRAMEBUFFER, Some(fbo));
            Ok(fbo)
        }
    }

    unsafe fn check(gl: &gl::Context) -> Result<(), String> {
        let status = unsafe { gl.check_framebuffer_status(gl::FRAMEBUFFER) };
        if status != gl::FRAMEBUFFER_COMPLETE {
            return Err(format!("Incomplete framebuffer (OpenGL {status:#x})"));
        }
        Ok(())
    }

    unsafe fn attach(
        &mut self,
        gl: &gl::Context,
        [w, h]: [i32; 2],
        internal: u32,
    ) -> Result<gl::Texture, String> {
        let (attachment, format, ty, filter) = match internal {
            gl::DEPTH_COMPONENT24 => (
                gl::DEPTH_ATTACHMENT,
                gl::DEPTH_COMPONENT,
                gl::UNSIGNED_INT,
                gl::NEAREST,
            ),
            gl::RG8 => (
                gl::COLOR_ATTACHMENT0,
                gl::RG,
                gl::UNSIGNED_BYTE,
                gl::NEAREST,
            ),
            _ => (gl::COLOR_ATTACHMENT0, gl::RGBA, gl::HALF_FLOAT, gl::LINEAR),
        };
        unsafe {
            let tex = gl.create_texture()?;
            self.textures.push(tex);
            gl.bind_texture(gl::TEXTURE_2D, Some(tex));
            gl.tex_image_2d(
                gl::TEXTURE_2D,
                0,
                internal as _,
                w,
                h,
                0,
                format,
                ty,
                gl::PixelUnpackData::Slice(None),
            );
            for (p, value) in [
                (gl::TEXTURE_MIN_FILTER, filter),
                (gl::TEXTURE_MAG_FILTER, filter),
                (gl::TEXTURE_WRAP_S, gl::CLAMP_TO_EDGE),
                (gl::TEXTURE_WRAP_T, gl::CLAMP_TO_EDGE),
            ] {
                gl.tex_parameter_i32(gl::TEXTURE_2D, p, value as _);
            }
            gl.framebuffer_texture_2d(gl::FRAMEBUFFER, attachment, gl::TEXTURE_2D, Some(tex), 0);
            Ok(tex)
        }
    }

    unsafe fn target(
        &mut self,
        gl: &gl::Context,
        size: [i32; 2],
        format: u32,
        with_depth: bool,
    ) -> Result<Target, String> {
        unsafe {
            let buffer = self.framebuffer(gl)?;
            let color = self.attach(gl, size, format)?;
            let depth = with_depth
                .then(|| self.attach(gl, size, gl::DEPTH_COMPONENT24))
                .transpose()?;
            Self::check(gl)?;
            Ok(Target {
                buffer,
                color,
                depth,
                size,
            })
        }
    }

    unsafe fn multisampled(
        &mut self,
        gl: &gl::Context,
        [w, h]: [i32; 2],
        samples: i32,
    ) -> Result<gl::Framebuffer, String> {
        unsafe {
            let buffer = self.framebuffer(gl)?;
            for (attachment, format) in [
                (gl::COLOR_ATTACHMENT0, gl::RGBA16F),
                (gl::DEPTH_ATTACHMENT, gl::DEPTH_COMPONENT24),
            ] {
                let r = gl.create_renderbuffer()?;
                self.renderbuffers.push(r);
                gl.bind_renderbuffer(gl::RENDERBUFFER, Some(r));
                gl.renderbuffer_storage_multisample(gl::RENDERBUFFER, samples, format, w, h);
                gl.framebuffer_renderbuffer(gl::FRAMEBUFFER, attachment, gl::RENDERBUFFER, Some(r));
            }
            Self::check(gl)?;
            Ok(buffer)
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct Frame {
    scene: Target,
    msaa: Option<gl::Framebuffer>,
    effects: Target,
    glare: [Target; 2],
    pub mirror: Target,
}

impl Frame {
    pub fn multisampled(&self) -> bool {
        self.msaa.is_some()
    }

    pub unsafe fn begin(&self, gl: &gl::Context) {
        unsafe {
            gl.bind_framebuffer(
                gl::FRAMEBUFFER,
                Some(self.msaa.unwrap_or(self.scene.buffer)),
            );
            gl.viewport(0, 0, self.scene.size[0], self.scene.size[1]);
        }
    }

    /// The park shader leaves the sun map on texture unit zero. The final
    /// fullscreen triangle writes only to the egui viewport and scissor.
    pub unsafe fn present(
        &self,
        gl: &gl::Context,
        program: gl::Program,
        window: Window<'_>,
        lighting: &Lighting,
        focus_metres: Option<f32>,
        sample: usize,
    ) {
        unsafe {
            if let Some(msaa) = self.msaa {
                let [w, h] = self.scene.size;
                gl.bind_framebuffer(gl::READ_FRAMEBUFFER, Some(msaa));
                gl.bind_framebuffer(gl::DRAW_FRAMEBUFFER, Some(self.scene.buffer));
                gl.blit_framebuffer(
                    0,
                    0,
                    w,
                    h,
                    0,
                    0,
                    w,
                    h,
                    gl::COLOR_BUFFER_BIT | gl::DEPTH_BUFFER_BIT,
                    gl::NEAREST,
                );
            }
            gl.disable(gl::DEPTH_TEST);
            gl.use_program(Some(program));
            lighting.bind(gl, program);
            let loc = |s| gl.get_uniform_location(program, s);
            gl.uniform_1_f32(loc("subframe").as_ref(), sample as f32);
            gl.uniform_1_i32(loc("smooth_edges").as_ref(), self.msaa.is_none() as i32);
            gl.uniform_1_f32(
                loc("focus_diopters").as_ref(),
                focus_metres.map_or(0., f32::recip),
            );
            let unit = |index, name, texture| {
                gl.active_texture(gl::TEXTURE0 + index);
                gl.bind_texture(gl::TEXTURE_2D, texture);
                gl.uniform_1_i32(loc(name).as_ref(), index as _);
            };
            unit(1, "scene_tex", Some(self.scene.color));
            unit(2, "scene_depth", self.scene.depth);
            unit(3, "glare_tex", None);
            unit(4, "effects_tex", None);

            let pass = loc("pass");
            let draw = |stage| {
                gl.uniform_1_i32(pass.as_ref(), stage);
                gl.draw_arrays(gl::TRIANGLES, 0, 3);
            };
            self.effects.bind(gl);
            draw(0);
            self.glare[0].bind(gl);
            draw(1);
            for (stage, source, dest) in [(2, 0, 1), (3, 1, 0)] {
                self.glare[dest].bind(gl);
                unit(3, "glare_tex", Some(self.glare[source].color));
                draw(stage);
            }
            window.restore(gl);
            unit(3, "glare_tex", Some(self.glare[0].color));
            unit(4, "effects_tex", Some(self.effects.color));
            // Running average of the finished photo. The first draw replaces
            // the window. Later draws keep its opaque alpha and add 1/n of
            // the new sample without allocating a separate history buffer.
            if sample != 0 {
                gl.enable(gl::BLEND);
                gl.blend_func_separate(gl::SRC_ALPHA, gl::ONE_MINUS_SRC_ALPHA, gl::ZERO, gl::ONE);
            }
            draw(4);
            if sample != 0 {
                gl.disable(gl::BLEND);
                gl.blend_func(gl::ONE, gl::ONE_MINUS_SRC_ALPHA);
            }
            for unit in 1..=4 {
                gl.active_texture(gl::TEXTURE0 + unit);
                gl.bind_texture(gl::TEXTURE_2D, None);
            }
            gl.active_texture(gl::TEXTURE0);
        }
    }
}

// Keep the multisample scratch under 192 MiB. For larger surfaces the
// composite instead filters high-contrast edges of a single-sample image.
fn samples_for([w, h]: [i32; 2], window_samples: i32) -> i32 {
    let count = window_samples.min(4);
    let bytes = i64::from(w) * i64::from(h) * i64::from(count) * 12;
    if count > 1 && bytes <= 192 * 1024 * 1024 {
        count
    } else {
        0
    }
}

pub(super) struct Pipeline {
    pub program: gl::Program,
    storage: Storage,
    frame: Option<Frame>,
    size: [i32; 2],
    pub limit: i32,
}

impl Pipeline {
    pub unsafe fn new(gl: &gl::Context) -> Result<Self, String> {
        unsafe {
            Ok(Self {
                program: shaders::post(gl)?,
                storage: Storage::default(),
                frame: None,
                size: [0; 2],
                limit: gl
                    .get_parameter_i32(gl::MAX_TEXTURE_SIZE)
                    .min(gl.get_parameter_i32(gl::MAX_RENDERBUFFER_SIZE)),
            })
        }
    }

    pub unsafe fn destroy(mut self, gl: &gl::Context) {
        unsafe {
            self.storage.release(gl);
            gl.delete_program(self.program);
        }
    }

    unsafe fn allocate(&mut self, gl: &gl::Context, samples: i32) -> Result<Frame, String> {
        let half = self.size.map(|n| (n + 1) / 2);
        let quarter = self.size.map(|n| (n + 3) / 4);
        let pool = &mut self.storage;
        unsafe {
            Ok(Frame {
                msaa: (samples > 1)
                    .then(|| pool.multisampled(gl, self.size, samples))
                    .transpose()?,
                scene: pool.target(gl, self.size, gl::RGBA16F, true)?,
                effects: pool.target(gl, self.size, gl::RG8, false)?,
                glare: [
                    pool.target(gl, quarter, gl::RGBA16F, false)?,
                    pool.target(gl, quarter, gl::RGBA16F, false)?,
                ],
                mirror: pool.target(gl, half, gl::RGBA16F, true)?,
            })
        }
    }

    pub unsafe fn prepare(
        &mut self,
        gl: &gl::Context,
        window: Window<'_>,
        window_samples: i32,
        laptop: bool,
    ) -> Option<Frame> {
        let v = window.viewport;
        let size = if laptop {
            [0, 0]
        } else {
            [v.width_px, v.height_px]
        };
        if self.size == size {
            return self.frame;
        }
        self.size = size;
        self.frame = None;
        unsafe {
            self.storage.release(gl);
            if size.iter().any(|&v| v < 1 || v > self.limit) {
                return None;
            }
            let mut samples = samples_for(size, window_samples);
            loop {
                match self.allocate(gl, samples) {
                    Ok(frame) => {
                        self.frame = Some(frame);
                        break;
                    }
                    Err(error) => {
                        self.storage.release(gl);
                        if samples == 0 {
                            eprintln!("Using direct park rendering. {error}");
                            break;
                        }
                        samples = 0;
                    }
                }
            }
            gl.bind_texture(gl::TEXTURE_2D, None);
            gl.bind_renderbuffer(gl::RENDERBUFFER, None);
            window.restore(gl);
        }
        self.frame
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn large_or_unmultisampled_windows_use_the_single_sample_path() {
        assert_eq!(samples_for([1400, 880], 4), 4);
        assert_eq!(samples_for([980, 650], 0), 0);
        assert_eq!(samples_for([3840, 2160], 4), 0);
        assert_eq!(samples_for([16384, 16384], 16), 0);
    }
}
