//! First-launch cost check. The sample has its own park, plan and camera.
//! Nothing is inserted into the user's design, history or background builder.
use super::*;
use std::sync::Mutex;

const WARM: usize = 3;
const SAMPLES: usize = 9;
// Leave about 4.7 ms of a 60 Hz frame for the editor and presentation.
const DRAW_BUDGET: f64 = 12.;

#[derive(Default)]
struct Check {
    preset: Preset,
    // At most three short rounds. A cold upload and two warm-up frames
    // are excluded from each score. Use the upper quartile of the rest.
    rounds: usize,
    draws: Vec<f64>,
    fallback: Option<f64>,
    cost: f64,
}

impl Check {
    fn start(software: bool) -> Self {
        Self {
            preset: if software {
                Preset::Minimum
            } else {
                Preset::Laptop
            },
            ..Self::default()
        }
    }

    fn result(&mut self, ms: f64) -> Option<(Preset, Option<f64>)> {
        // The first upload on a new driver can compile shaders and allocate
        // buffers. A single cold frame should not decide the quality level.
        if !self.draws.is_empty() {
            self.cost += ms;
        }
        self.draws.push(ms);
        if self.cost > 900. {
            return Some(
                self.fallback
                    .map_or((Preset::Minimum, None), |v| (Preset::Laptop, Some(v))),
            );
        }
        let count = self.draws.len().saturating_sub(WARM);
        if count < SAMPLES && !(count >= 2 && self.draws[WARM..].iter().all(|v| *v > 35.)) {
            return None;
        }
        let warm = &mut self.draws[WARM..];
        warm.sort_by(f64::total_cmp);
        let score = warm[warm.len() * 3 / 4];
        let good = score <= DRAW_BUDGET;
        let next = match self.preset {
            Preset::Laptop if !good => Preset::Low,
            Preset::Laptop => {
                self.fallback = Some(score);
                if score > 7. {
                    Preset::Balanced
                } else {
                    Preset::Detail
                }
            }
            Preset::Detail if !good => Preset::Balanced,
            Preset::Balanced if !good => return Some((Preset::Laptop, self.fallback)),
            Preset::Low if !good => Preset::Minimum,
            _ => return Some((self.preset, Some(score))),
        };
        self.preset = next;
        self.draws.clear();
        self.rounds += 1;
        None
    }
}

pub(in crate::gui) struct Trial {
    check: Check,
    width: u32,
    height: u32,
    park: Park,
    catalog: Catalog,
    plan: Plan,
    scene: Option<Arc<Scene>>,
    result: Arc<Mutex<Option<f64>>>,
}

impl Trial {
    fn new(adapter: &str, width: u32, height: u32) -> Result<Self, String> {
        let catalog = Catalog::bundled()?;
        let park = scenarios::calibration_park()?;
        park.validate(&catalog)?;
        let mut plan = Plan::default();
        plan.sync(&park, &catalog);
        let name = adapter.to_ascii_lowercase();
        let software = ["llvmpipe", "softpipe", "swiftshader", "software renderer"]
            .iter()
            .any(|id| name.contains(id));
        Ok(Self {
            check: Check::start(software),
            width,
            height,
            park,
            catalog,
            plan,
            scene: None,
            result: Default::default(),
        })
    }

    fn walk_callback(&mut self, renderer: &Renderer, full: Rect) -> PaintCallback {
        let q = self.check.preset.quality();
        let mut camera = Camera::walker();
        let travel = (self.check.rounds * (SAMPLES + WARM) + self.check.draws.len()) as f32;
        camera.navigate(travel * 0.045, 0., self.park.site);
        let scene = self.scene.get_or_insert_with(|| {
            let mut scope = Scope::new(camera, full, &self.park, &self.plan);
            q.apply(&mut scope);
            Arc::new(crate::landscape::Builder::snapshot(
                self.park.clone(),
                self.catalog.clone(),
                self.plan.clone(),
                scope,
                Season::Spring,
                14.,
            ))
        });
        let view = crate::render::View {
            lod_eye: None,
            camera,
            options: q.options,
            still: false,
            focus_metres: None,
            water_time: travel / 60.,
            water_visible: true,
            daylight: Daylight::Golden,
            breeze: travel / 60.,
            grid: false,
            selected: None,
            ghost: None,
            preview: mesh::Mesh::default(),
        };
        renderer.timed_draw(full, scene.clone(), view, self.result.clone())
    }

    fn draw(
        &mut self,
        renderer: &Renderer,
        ui: &mut Ui,
        target_fps: u32,
    ) -> Option<(Preset, Option<f64>)> {
        let measured = self.result.lock().unwrap().take();
        if let Some(ms) = measured {
            let previous = self.check.preset;
            if let Some(result) = self.check.result(ms) {
                return Some(result);
            }
            if previous != self.check.preset {
                self.scene = None;
            }
        }
        // Keep the walk behind the controls. Defer building the next scene
        // and scheduling its synchronous draw until after handling Skip.
        let full = ui.max_rect();
        let park_layer = ui.painter().add(Shape::Noop);
        let r = Rect::from_center_size(full.center_bottom() - vec2(0., 81.), vec2(510., 95.));
        panel(ui.painter(), r);
        let x = r.left() + 21.;
        left(
            ui.painter(),
            pos2(x, r.top() + 26.),
            "Setting up graphics",
            18.,
            INK,
            true,
        );
        let caption = format!(
            "{}   ·   {} × {}   ·   Target {target_fps} fps",
            self.check.preset.label(),
            self.width,
            self.height
        );
        left(
            ui.painter(),
            pos2(x, r.top() + 52.),
            caption,
            14.,
            MUTED,
            false,
        );
        let bar = rect(x, r.bottom() - 21., r.width() - 42., 5.);
        let progress = (self.check.rounds * (SAMPLES + WARM) + self.check.draws.len() + 1) as f32
            / (3 * (SAMPLES + WARM)) as f32;
        ui.painter().rect_filled(bar, 3, TINT);
        ui.painter().rect_filled(
            Rect::from_min_size(bar.min, vec2(bar.width() * progress, 5.)),
            3,
            GREEN,
        );
        let skip = rect(r.right() - 137., r.top() + 20., 116., 36.);
        let button = Button::new(RichText::new("Use Low now").color(GREEN).strong()).fill(TINT);
        if ui.place(skip, button).clicked()
            || ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape))
        {
            return Some((Preset::Low, None));
        }
        ui.painter().set(
            park_layer,
            Shape::Callback(self.walk_callback(renderer, full)),
        );
        ui.ctx().request_repaint();
        None
    }
}

impl Graphics {
    fn needs_check(&self, pixels: u64) -> bool {
        self.check
            && self.prefs.mode == Mode::Auto
            && self.adapter.as_ref().is_some_and(|adapter| {
                self.prefs.measured.as_ref().is_none_or(|m| {
                    m.adapter != *adapter
                        || pixels > m.pixels.saturating_mul(3) / 2
                        || m.pixels > pixels * 3 / 2
                })
            })
    }

    fn finish(&mut self, pixels: u64, preset: Preset, draw_ms: Option<f64>) {
        self.session = None;
        self.check = false;
        self.pace = Pace::default();
        self.prefs.measured = Some(ResultAtSize {
            adapter: self.adapter.clone().unwrap_or_default(),
            pixels,
            preset,
            draw_ms,
        });
    }
}

impl Gui {
    pub(in crate::gui) fn setup_graphics(
        &mut self,
        ui: &mut Ui,
        frame: &mut eframe::Frame,
    ) -> bool {
        if !self.graphics.check {
            return false;
        }
        let ratio = ui.ctx().pixels_per_point();
        let size = ui.max_rect().size() * ratio;
        let (w, h) = (size.x.round() as u32, size.y.round() as u32);
        if w == 0 || h == 0 || ui.input(|i| i.viewport().visible() == Some(false)) {
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(250));
            return true;
        }
        let pixels = u64::from(w) * u64::from(h);
        if !self.graphics.needs_check(pixels) {
            self.graphics.check = false;
            self.trial = None;
            return false;
        }
        if self
            .trial
            .as_ref()
            .is_none_or(|t| (w, h) != (t.width, t.height))
        {
            match Trial::new(self.graphics.adapter.as_ref().unwrap(), w, h) {
                Ok(trial) => self.trial = Some(trial),
                Err(e) => {
                    self.trial = None;
                    self.graphics.check = false;
                    self.graphics.session = Some(Preset::Low);
                    self.notify(
                        ui.ctx(),
                        format!("Using Low graphics. Unable to load the test garden. {e}"),
                    );
                    return false;
                }
            }
        }
        let result =
            self.trial
                .as_mut()
                .unwrap()
                .draw(&self.renderer, ui, self.graphics.target_fps());
        if let Some((preset, draw_ms)) = result {
            self.trial = None;
            self.graphics.finish(pixels, preset, draw_ms);
            if let Some(store) = frame.storage_mut() {
                self.graphics.save(store);
                store.flush();
            }
            if self.message.is_none() {
                self.notify(
                    ui.ctx(),
                    format!(
                        "Auto selected {}. Press F8 to adjust graphics.",
                        preset.label()
                    ),
                );
            }
            ui.ctx().request_repaint();
            // The final sample was presented on the previous frame. Draw the
            // editor now to avoid a white flash between the two gardens.
            return false;
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn trial(cost: [f64; 5]) -> (Preset, Option<f64>) {
        let mut check = Check::start(false);
        for _ in 0..3 * (SAMPLES + WARM) {
            let i = Preset::ALL.iter().position(|p| *p == check.preset).unwrap();
            let elapsed = match check.draws.len() {
                0 => 1200., // An expensive first shader compilation
                1 => 24.,
                2 => 18.,
                5 => 72., // A single later hitch
                _ => cost[i],
            };
            if let Some(result) = check.result(elapsed) {
                return result;
            }
        }
        panic!("setup did not finish in three rounds");
    }

    #[test]
    fn skipping_setup_avoids_the_next_scene_and_gl_callback() {
        let mut trial = Trial::new("Test", 1024, 720).unwrap();
        let input = RawInput {
            screen_rect: Some(rect(0., 0., 1024., 720.)),
            events: vec![Event::Key {
                key: Key::Escape,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            }],
            ..Default::default()
        };
        let output = Context::default().run_ui(input, |ui| {
            let selected = trial.draw(&Renderer::default(), ui, 30);
            assert_eq!(selected, Some((Preset::Low, None)));
        });
        assert!(trial.scene.is_none());
        assert!(
            !output
                .shapes
                .iter()
                .any(|s| matches!(s.shape, Shape::Callback(_)))
        );
    }

    #[test]
    fn setup_measures_each_candidate_and_leaves_headroom_for_the_editor() {
        assert_eq!(trial([10., 7., 3., 2., 1.]), (Preset::Detail, Some(10.)));
        assert_eq!(trial([14., 11., 6., 4., 3.]), (Preset::Balanced, Some(11.)));
        assert_eq!(trial([18., 16., 9., 8., 5.]), (Preset::Laptop, Some(9.)));
        assert_eq!(trial([30., 20., 14., 8., 6.]), (Preset::Low, Some(8.)));
        assert_eq!(trial([30., 20., 16., 13., 9.]), (Preset::Minimum, Some(9.)));
    }

    #[test]
    fn very_slow_draws_exit_early_even_on_software_drivers() {
        let mut c = Check::start(true);
        assert_eq!(c.preset, Preset::Minimum);
        let end = (0..6).find_map(|_| c.result(80.));
        assert_eq!(end, Some((Preset::Minimum, Some(80.))));
        assert_eq!(c.draws.len(), 5);
        let mut c = Check::start(false);
        assert_eq!(c.result(2000.), None);
        assert_eq!(c.result(1200.), Some((Preset::Minimum, None)));
    }

    #[test]
    fn auto_reuses_the_local_check_until_a_device_or_large_size_change() {
        let mut store = crate::gui::tests::Memory::default();
        let mut g = Graphics::default();
        g.attach("Adapter 1".into());
        let pixels = 1280 * 720;
        assert!(g.needs_check(pixels));
        g.finish(pixels, Preset::Balanced, Some(8.));
        g.session = Some(Preset::Minimum);
        g.save(&mut store);
        let mut g = Graphics::load(Some(&store), None);
        g.attach("Adapter 1".into());
        assert!(!g.needs_check(pixels));
        assert!(!g.needs_check(1366 * 768));
        assert!(g.needs_check(2560 * 1440));
        assert_eq!(g.automatic(), Preset::Balanced);
        g.attach("Adapter 2".into());
        assert!(g.needs_check(pixels));
        g.prefs.mode = Mode::Fixed(Preset::Detail);
        assert!(!g.needs_check(pixels));
    }
}
