//! Opt-in native benchmark. One output row per delivered UI frame.
//! MIYAWAKI_SYNC_GL adds a synchronous park draw measurement.
use super::*;
use std::{
    io::{self, Write},
    time::Instant,
};

pub(super) fn enabled() -> bool {
    std::env::var_os("MIYAWAKI_PROFILE").is_some()
}

pub(super) struct Profile {
    pub(super) synchronous: bool,
    output: Option<io::BufWriter<std::fs::File>>,
    frames: usize,
    pending: Option<Sample>,
    length: usize,
    traverse: bool,
    previous: Instant,
    last_scene: std::sync::Weak<Scene>,
}
struct Sample {
    interval: f64,
    ui: f64,
    draw: f64,
    gpu_ms: Option<f64>,
    year: f32,
    vertices: usize,
    submitted: usize,
    gl_error: Option<u32>,
    changed: bool,
}

impl Profile {
    // Exercise the same wind shader as a live walk without depending on the
    // foreground application's load or on the window manager's frame pacing.
    pub(super) fn wind_seconds(&self) -> f32 {
        (self.frames + 1) as f32 / 60.
    }

    pub fn start() -> Option<Self> {
        let path = std::env::var_os("MIYAWAKI_PROFILE")?;
        // Never fall back to opening a user's saved design on a file error.
        let output = Self::open(path)
            .map_err(|e| eprintln!("Could not open profile: {e}"))
            .ok();
        let route = std::env::var("MIYAWAKI_TRAVERSE").ok();
        let traverse = route.is_some();
        let synchronous = std::env::var_os("MIYAWAKI_SYNC_GL").is_some();
        Some(Self {
            synchronous,
            traverse,
            output,
            frames: 0,
            pending: None,
            length: if route.as_deref() == Some("quick") {
                120
            } else if traverse {
                480
            } else if synchronous {
                40
            } else {
                120
            },
            previous: Instant::now(),
            last_scene: Default::default(),
        })
    }
    fn open(path: std::ffi::OsString) -> io::Result<io::BufWriter<std::fs::File>> {
        let mut f = io::BufWriter::new(std::fs::File::create_new(path)?);
        writeln!(
            f,
            "phase,interval_ms,ui_ms,park_ms,year,vertices,changed,submitted,first_gl_error,gpu_ms"
        )?;
        f.flush()?;
        Ok(f)
    }

    fn record(&mut self, s: Sample) -> io::Result<()> {
        let Some(f) = self.output.as_mut() else {
            return Ok(());
        };
        let i = self.frames - 1;
        if i % self.length < self.length / 6 {
            return Ok(());
        }
        let phase = if i < self.length { "camera" } else { "growth" };
        writeln!(
            f,
            "{phase},{:.4},{:.4},{:.4},{:.4},{},{},{},{},{}",
            s.interval,
            s.ui,
            s.draw,
            s.year,
            s.vertices,
            u8::from(s.changed),
            s.submitted,
            s.gl_error.map(|code| code.to_string()).unwrap_or_default(),
            s.gpu_ms.map(|ms| format!("{ms:.5}")).unwrap_or_default()
        )?;
        // Leave a partial route if the driver or the app stops responding.
        if self.traverse && self.frames.is_multiple_of(10) {
            f.flush()?;
        }
        Ok(())
    }
}
impl Gui {
    pub(super) fn profile_frame(&mut self, ui: &mut Ui) {
        let start = Instant::now();
        let p = self.profile.as_mut().unwrap();
        let k = p.frames;
        let length = p.length;
        if let Some(mut last) = p.pending.take() {
            (last.draw, last.submitted, last.gl_error, last.gpu_ms) = self.renderer.profile_stats();
            last.interval = start.duration_since(p.previous).as_secs_f64() * 1000.;
            if let Err(e) = p.record(last) {
                eprintln!("Could not write profile: {e}");
                p.output = None;
            }
        }
        if k >= (if p.traverse { length } else { 2 * length }) {
            if let Some(mut f) = p.output.take()
                && let Err(e) = f.flush()
            {
                eprintln!("Could not write profile: {e}");
            }
            ui.ctx().send_viewport_cmd(ViewportCommand::Close);
            return;
        }
        if p.traverse && self.walking {
            let stride = 480. / length as f32;
            self.person.yaw = (k as f32 * stride * 0.015).sin() * 0.44;
            self.person.navigate(0.10 * stride, 0., self.park.site);
        } else if self.walking {
            self.person.navigate(0.038, 0., self.park.site);
            self.person.yaw += 0.003;
        } else {
            self.god.yaw += 0.005;
        }
        self.playing = k >= length;
        if self.playing {
            self.set_year(6. + (k - length) as f32 * 0.014);
        }
        self.show(ui);
        ui.ctx().request_repaint();
        let p = self.profile.as_mut().unwrap();
        let scene = Arc::downgrade(&self.scene);
        p.frames += 1;
        p.pending = Some(Sample {
            interval: 0.,
            ui: start.elapsed().as_secs_f64() * 1000.,
            draw: 0.,
            gpu_ms: None,
            year: self.scene.year,
            submitted: 0,
            gl_error: None,
            vertices: self.scene.mesh.vertices.len(),
            changed: !p.last_scene.ptr_eq(&scene),
        });
        p.last_scene = scene;
        p.previous = start;
    }
}
