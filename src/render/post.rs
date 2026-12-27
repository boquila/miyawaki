//! Native direct rendering needs no intermediate color buffer. Scaling and
//! explicit single-sampling can share a lighter RGBA8 path without effects.
//! Only post-processing needs linear floating-point color and readable depth.
use super::{HasContext, Lighting, Options, View, gl, shaders};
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
            gl::RGBA8 => (
                gl::COLOR_ATTACHMENT0,
                gl::RGBA,
                gl::UNSIGNED_BYTE,
                gl::LINEAR,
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
        color: u32,
    ) -> Result<gl::Framebuffer, String> {
        unsafe {
            let buffer = self.framebuffer(gl)?;
            for (attachment, format) in [
                (gl::COLOR_ATTACHMENT0, color),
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

/// Include only settings that change attachments. Camera motion, wind, and
/// switches between two uses of the same effects buffer can reuse storage.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Layout {
    size: [i32; 2],
    samples: i32,
    post: bool,
    effects: bool,
    bloom: bool,
}

impl Options {
    fn shafts(self, walk: bool) -> bool {
        self.sunbeams && walk && self.shadows
    }
}

impl Layout {
    fn new(
        native: [i32; 2],
        window_samples: i32,
        available: i32,
        options: Options,
        walk: bool,
    ) -> Option<Self> {
        let percent = i32::from(options.scale.clamp(50, 100));
        let size = native.map(|n| ((n * percent + 50) / 100).max(1));
        let samples = if options.msaa {
            samples_for(size, available)
        } else {
            0
        };
        // Use the window itself only when it already provides the requested
        // sampling. Drivers may return a multisampled window unprompted.
        if !options.post && size == native && (samples > 1) == (window_samples > 1) {
            return None;
        }
        Some(Self {
            size,
            samples,
            post: options.post,
            effects: options.post && (options.occlusion || options.shafts(walk)),
            bloom: options.post && options.bloom,
        })
    }
}

#[derive(Clone, Copy)]
pub(super) struct Frame {
    scene: Target,
    msaa: Option<gl::Framebuffer>,
    effects: Option<Target>,
    glare: Option<[Target; 2]>,
    pub post: bool,
}

impl Frame {
    pub fn size(&self) -> [i32; 2] {
        self.scene.size
    }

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
        pipeline: &Pipeline,
        window: Window<'_>,
        lighting: &Lighting,
        view: &View,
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
                    gl::COLOR_BUFFER_BIT | if self.post { gl::DEPTH_BUFFER_BIT } else { 0 },
                    gl::NEAREST,
                );
            }
            gl.disable(gl::DEPTH_TEST);
            if !self.post {
                // A scaled framebuffer blit to a multisampled window is
                // illegal in GL 3.3. A bilinear tap works on both window types.
                window.restore(gl);
                gl.use_program(Some(pipeline.copy));
                gl.bind_texture(gl::TEXTURE_2D, Some(self.scene.color));
                gl.draw_arrays(gl::TRIANGLES, 0, 3);
                return;
            }
            let program = pipeline.program;
            gl.use_program(Some(program));
            lighting.bind(gl, program);
            let loc = |s| gl.get_uniform_location(program, s);
            gl.uniform_1_f32(loc("subframe").as_ref(), sample as f32);
            gl.uniform_1_i32(loc("smooth_edges").as_ref(), self.msaa.is_none() as i32);
            gl.uniform_1_i32(loc("occlusion").as_ref(), view.options.occlusion as i32);
            gl.uniform_1_i32(
                loc("sunbeams").as_ref(),
                view.options.shafts(lighting.walk) as i32,
            );
            gl.uniform_1_i32(loc("bloom").as_ref(), self.glare.is_some() as i32);
            gl.uniform_1_f32(
                loc("focus_diopters").as_ref(),
                view.focus_metres.map_or(0., f32::recip),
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
            if let Some(effects) = self.effects {
                effects.bind(gl);
                draw(0);
                unit(4, "effects_tex", Some(effects.color));
            }
            if let Some(glare) = self.glare {
                glare[0].bind(gl);
                draw(1);
                for (stage, source, dest) in [(2, 0, 1), (3, 1, 0)] {
                    glare[dest].bind(gl);
                    unit(3, "glare_tex", Some(glare[source].color));
                    draw(stage);
                }
                unit(3, "glare_tex", Some(glare[0].color));
            }
            window.restore(gl);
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
fn samples_for([w, h]: [i32; 2], available: i32) -> i32 {
    let count = available.min(4);
    let bytes = i64::from(w) * i64::from(h) * i64::from(count) * 12;
    if count > 1 && bytes <= 192 * 1024 * 1024 {
        count
    } else {
        0
    }
}

pub(super) struct Pipeline {
    program: gl::Program,
    copy: gl::Program,
    storage: Storage,
    frame: Option<Frame>,
    layout: Option<Layout>,
    mirror_storage: Storage,
    mirror: Option<Target>,
    mirror_size: Option<[i32; 2]>,
    pub limit: i32,
    max_samples: i32,
}

impl Pipeline {
    pub unsafe fn new(gl: &gl::Context, compact: bool) -> Result<Self, String> {
        unsafe {
            let program = shaders::post(gl)?;
            Ok(Self {
                program,
                copy: shaders::copy(gl).inspect_err(|_| gl.delete_program(program))?,
                storage: Storage::default(),
                frame: None,
                layout: None,
                mirror_storage: Storage::default(),
                mirror: None,
                mirror_size: None,
                // Keep the compact driver check explicitly single-sampled.
                max_samples: if compact {
                    0
                } else {
                    gl.get_parameter_i32(gl::MAX_SAMPLES)
                },
                limit: gl
                    .get_parameter_i32(gl::MAX_TEXTURE_SIZE)
                    .min(gl.get_parameter_i32(gl::MAX_RENDERBUFFER_SIZE)),
            })
        }
    }

    pub unsafe fn destroy(mut self, gl: &gl::Context) {
        unsafe {
            self.storage.release(gl);
            self.mirror_storage.release(gl);
            gl.delete_program(self.program);
            gl.delete_program(self.copy);
        }
    }

    unsafe fn allocate(&mut self, gl: &gl::Context, layout: Layout) -> Result<Frame, String> {
        let Layout {
            size,
            samples,
            post,
            effects,
            bloom,
        } = layout;
        let format = if post { gl::RGBA16F } else { gl::RGBA8 };
        let quarter = size.map(|n| (n + 3) / 4);
        let pool = &mut self.storage;
        unsafe {
            Ok(Frame {
                msaa: (samples > 1)
                    .then(|| pool.multisampled(gl, size, samples, format))
                    .transpose()?,
                scene: pool.target(gl, size, format, post || samples == 0)?,
                effects: effects
                    .then(|| pool.target(gl, size, gl::RG8, false))
                    .transpose()?,
                glare: if bloom {
                    Some([
                        pool.target(gl, quarter, gl::RGBA16F, false)?,
                        pool.target(gl, quarter, gl::RGBA16F, false)?,
                    ])
                } else {
                    None
                },
                post,
            })
        }
    }

    pub unsafe fn prepare(
        &mut self,
        gl: &gl::Context,
        window: Window<'_>,
        window_samples: i32,
        view: &View,
    ) -> Option<Frame> {
        let v = window.viewport;
        let layout = Layout::new(
            [v.width_px, v.height_px],
            window_samples,
            self.max_samples,
            view.options,
            view.camera.walk,
        );
        if self.layout == layout {
            return self.frame;
        }
        self.layout = layout;
        self.frame = None;
        unsafe {
            self.storage.release(gl);
            let mut request = layout?;
            if request.size.iter().any(|&v| v > self.limit) {
                return None;
            }
            loop {
                match self.allocate(gl, request) {
                    Ok(frame) => {
                        self.frame = Some(frame);
                        break;
                    }
                    Err(error) => {
                        self.storage.release(gl);
                        if request.samples == 0 {
                            eprintln!("Using direct park rendering. {error}");
                            break;
                        }
                        request.samples = 0;
                    }
                }
            }
            gl.bind_texture(gl::TEXTURE_2D, None);
            gl.bind_renderbuffer(gl::RENDERBUFFER, None);
            window.restore(gl);
        }
        self.frame
    }

    /// Pond reflections also work in direct mode. Defer allocation until
    /// water enters the view, then keep the target while turning the camera.
    pub unsafe fn mirror(
        &mut self,
        gl: &gl::Context,
        window: Window<'_>,
        size: [i32; 2],
        view: &View,
    ) -> Option<Target> {
        let half = size.map(|n| (n + 1) / 2);
        if self
            .mirror_size
            .is_some_and(|s| !view.options.reflections || s != half)
        {
            unsafe { self.mirror_storage.release(gl) };
            self.mirror = None;
            self.mirror_size = None;
        }
        if !view.options.reflections || !view.water_visible || half.iter().any(|&n| n > self.limit)
        {
            return None;
        }
        if self.mirror_size.is_none() {
            self.mirror_size = Some(half);
            unsafe {
                match self.mirror_storage.target(gl, half, gl::RGBA16F, true) {
                    Ok(target) => self.mirror = Some(target),
                    Err(error) => {
                        self.mirror_storage.release(gl);
                        eprintln!("Using sky reflections. {error}");
                    }
                }
                gl.bind_texture(gl::TEXTURE_2D, None);
                window.restore(gl);
            }
        }
        self.mirror
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn presets_keep_native_direct_and_full_detail_paths() {
        let native = [1400, 880];
        for samples in [0, 4] {
            for walk in [false, true] {
                let laptop = Layout::new(native, samples, samples, Options::laptop(), walk);
                assert_eq!(laptop.map(|l| l.samples), (samples > 1).then_some(0));
                assert_eq!(
                    Layout::new(native, samples, samples, Options::detail(), walk),
                    Some(Layout {
                        size: native,
                        samples,
                        post: true,
                        effects: true,
                        bloom: true
                    })
                );
            }
        }
    }

    #[test]
    fn single_sample_and_scaled_outputs_skip_all_optional_post_buffers() {
        let native = [1085, 719];
        let mut options = Options {
            post: false,
            ..Options::detail()
        };
        assert_eq!(Layout::new(native, 4, 4, options, true), None);
        options.msaa = false;
        assert_eq!(Layout::new(native, 0, 4, options, true), None);
        for (scale, size) in [
            (100, native),
            (85, [922, 611]),
            (75, [814, 539]),
            (67, [727, 482]),
            (50, [543, 360]),
        ] {
            options.scale = scale;
            assert_eq!(
                Layout::new(native, 4, 4, options, true),
                Some(Layout {
                    size,
                    samples: 0,
                    post: false,
                    effects: false,
                    bloom: false
                })
            );
        }
        assert_eq!(
            Layout::new([1, 1], 4, 4, options, true).unwrap().size,
            [1, 1]
        );
        options.msaa = true;
        assert_eq!(Layout::new(native, 4, 4, options, true).unwrap().samples, 4);
    }

    #[test]
    fn shafts_require_walk_and_shadows_but_occlusion_and_bloom_are_independent() {
        let mut options = Options {
            post: true,
            sunbeams: true,
            ..Options::laptop()
        };
        let layout = |o, walk| Layout::new([1400, 880], 4, 4, o, walk).unwrap();
        let shafts = layout(options, true);
        assert!(shafts.post && shafts.effects && !shafts.bloom);
        assert!(!layout(options, false).effects);
        options.shadows = false;
        assert!(!layout(options, true).effects);
        options.occlusion = true;
        assert_eq!(layout(options, false), shafts);
        options.occlusion = false;
        options.bloom = true;
        let bloom = layout(options, true);
        assert!(bloom.bloom && !bloom.effects);
    }

    #[test]
    fn single_sample_window_can_toggle_park_msaa_without_restarting() {
        let layout = |o| Layout::new([1280, 720], 0, 8, o, true);
        let mut laptop = Options::laptop();
        assert_eq!(layout(laptop), None);
        laptop.msaa = true;
        assert_eq!(layout(laptop).unwrap().samples, 4);
        assert_eq!(layout(Options::detail()).unwrap().samples, 4);
        laptop.msaa = false;
        assert_eq!(layout(laptop), None);
        laptop.scale = 50;
        assert_eq!(layout(laptop).unwrap().samples, 0);
        assert_eq!(layout(laptop).unwrap().size, [640, 360]);
    }

    #[test]
    fn large_surfaces_and_compact_checks_use_the_single_sample_path() {
        assert_eq!(samples_for([1400, 880], 4), 4);
        assert_eq!(samples_for([980, 650], 0), 0);
        assert_eq!(samples_for([3840, 2160], 4), 0);
        assert_eq!(samples_for([16384, 16384], 16), 0);
    }
}
