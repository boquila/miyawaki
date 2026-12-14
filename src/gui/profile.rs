//! Opt-in native benchmark. One output row per delivered UI frame.
//! MIYAWAKI_SYNC_GL adds a synchronous park draw measurement.
use super::*;
use std::time::Instant;

pub(super) fn enabled() -> bool {
    std::env::var_os("MIYAWAKI_PROFILE").is_some()
}

pub(super) struct Profile {
    output: std::path::PathBuf,
    samples: Vec<Sample>,
    length: usize,
    traverse: bool,
    finished: bool,
    previous: Instant,
    last_scene: std::sync::Weak<Scene>,
}
struct Sample {
    interval: f64,
    ui: f64,
    draw: f64,
    year: f32,
    vertices: usize,
    submitted: usize,
    changed: bool,
}

impl Profile {
    pub fn start() -> Option<Self> {
        let output = std::env::var_os("MIYAWAKI_PROFILE")?.into();
        let route = std::env::var("MIYAWAKI_TRAVERSE").ok();
        let traverse = route.is_some();
        Some(Self {
            traverse,
            output,
            finished: false,
            samples: Vec::with_capacity(if traverse { 480 } else { 240 }),
            length: if route.as_deref() == Some("quick") {
                120
            } else if traverse {
                480
            } else if std::env::var_os("MIYAWAKI_SYNC_GL").is_some() {
                40
            } else {
                120
            },
            previous: Instant::now(),
            last_scene: Default::default(),
        })
    }
    fn finish(&self) -> std::io::Result<()> {
        use std::io::Write;
        let mut f = std::io::BufWriter::new(std::fs::File::create_new(&self.output)?);
        writeln!(
            f,
            "phase,interval_ms,ui_ms,park_ms,year,vertices,changed,submitted"
        )?;
        for (i, s) in self.samples.iter().enumerate() {
            if i % self.length < self.length / 6 {
                continue;
            }
            let phase = if i < self.length { "camera" } else { "growth" };
            writeln!(
                f,
                "{phase},{:.4},{:.4},{:.4},{:.4},{},{},{}",
                s.interval,
                s.ui,
                s.draw,
                s.year,
                s.vertices,
                u8::from(s.changed),
                s.submitted
            )?;
        }
        f.flush()
    }
}
impl Gui {
    pub(super) fn profile_frame(&mut self, ui: &mut Ui) {
        let start = Instant::now();
        let p = self.profile.as_mut().unwrap();
        let k = p.samples.len();
        let length = p.length;
        if let Some(last) = p.samples.last_mut() {
            last.draw = self.renderer.draw_ms();
            last.submitted = self.renderer.submitted();
            last.interval = start.duration_since(p.previous).as_secs_f64() * 1000.;
        }
        if k >= (if p.traverse { length } else { 2 * length }) {
            if !p.finished
                && let Err(e) = p.finish()
            {
                eprintln!("Could not write profile: {e}");
            }
            p.finished = true;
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
        p.samples.push(Sample {
            interval: 0.,
            ui: start.elapsed().as_secs_f64() * 1000.,
            draw: 0.,
            year: self.scene.year,
            submitted: 0,
            vertices: self.scene.mesh.vertices.len(),
            changed: !p.last_scene.ptr_eq(&scene),
        });
        p.last_scene = scene;
        p.previous = start;
    }
}
