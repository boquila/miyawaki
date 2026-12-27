//! Appearance preferences are local to the machine and never saved in designs.
use super::*;

#[derive(Clone, Copy, PartialEq, Default, serde::Serialize, serde::Deserialize)]
pub(super) enum Mode {
    #[default]
    Auto,
    Detail,
    Laptop,
}

#[derive(Clone, Default)]
pub(super) struct Graphics {
    mode: Mode,
    reduced: bool,
    previous: Option<f64>,
    samples: u8,
    late: u8,
}

impl Graphics {
    pub fn new(storage: Option<&dyn eframe::Storage>) -> Self {
        let mode = match std::env::var("MIYAWAKI_GRAPHICS").as_deref() {
            Ok("laptop") => Mode::Laptop,
            Ok("detail") => Mode::Detail,
            _ => storage
                .and_then(|s| eframe::get_value(s, "graphics"))
                .unwrap_or_default(),
        };
        Self {
            mode,
            ..Self::default()
        }
    }

    pub fn save(&self, storage: &mut dyn eframe::Storage) {
        eframe::set_value(storage, "graphics", &self.mode);
    }

    pub fn laptop(&self) -> bool {
        self.mode == Mode::Laptop || self.mode == Mode::Auto && self.reduced
    }

    // Only sample continuous motion. Ignore idle intervals, one-off hitches
    // and multiple layout passes within the same frame. Hold a downgrade for
    // the session so an integrated GPU never oscillates between levels.
    pub fn observe(&mut self, time: f64, moving: bool) -> bool {
        if self.mode != Mode::Auto || self.reduced || !moving {
            self.previous = None;
            self.samples = 0;
            self.late = 0;
            return false;
        }
        let Some(prev) = self.previous.replace(time) else {
            return false;
        };
        let dt = time - prev;
        if dt > 0.25 {
            self.samples = 0;
            self.late = 0;
        }
        if dt <= 0. || dt > 0.25 {
            return false;
        }
        self.samples += 1;
        self.late += u8::from(dt > 0.022);
        if self.samples == 20 {
            self.reduced = self.late >= 12;
            self.samples = 0;
            self.late = 0;
        }
        self.reduced
    }

    pub fn controls(&mut self, ui: &mut Ui) {
        let old = self.mode;
        ui.horizontal(|ui| {
            ui.label("Graphics");
            ui.selectable_value(&mut self.mode, Mode::Auto, "Auto");
            ui.selectable_value(&mut self.mode, Mode::Detail, "Detail");
            ui.selectable_value(&mut self.mode, Mode::Laptop, "Laptop");
        });
        if old != self.mode {
            *self = Self {
                mode: self.mode,
                ..Self::default()
            };
            ui.ctx().request_repaint();
        }
        ui.small(if self.laptop() {
            "Laptop simplifies shadows, reflections and foliage. Studies and PNG exports keep full detail."
        } else if self.mode == Mode::Auto {
            "Auto switches to Laptop if motion slows. Studies and PNG exports keep full detail."
        } else {
            "Detail adds wind, soft shadows, sunbeams and reflections in the pond."
        });
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn laptop_keeps_each_item_and_export_restores_full_detail() {
        let mut gui = Gui::new(&egui::Context::default(), None);
        gui.replace(Park::demo());
        let r = Rect::from_min_size(Pos2::ZERO, vec2(1024., 720.));
        gui.graphics.mode = Mode::Detail;
        gui.build_scene(r);
        let detail = gui.scene.clone();
        gui.graphics.mode = Mode::Laptop;
        gui.build_scene(r);
        assert!(gui.scene.scope.laptop);
        assert!(gui.scene.mesh.vertices.len() * 2 < detail.mesh.vertices.len());
        assert_eq!(gui.scene.items.len(), gui.park.items.len());
        assert!(gui.scene.items.iter().all(|r| !r.is_empty()));
        gui.export = Some("example.png".into());
        gui.build_scene(r);
        assert_eq!(detail.mesh.vertices, gui.scene.mesh.vertices);
        gui.export = None;
        gui.build_scene(r);
        assert!(gui.scene.scope.laptop);
    }

    #[test]
    fn auto_only_reduces_for_sustained_slow_frames() {
        let mut g = Graphics::default();
        for i in 0..45 {
            g.observe(i as f64 * 0.03, false);
            g.observe(i as f64 * 0.03, true);
        }
        for i in 0..20 {
            g.observe(2. + i as f64 / 60., true);
        }
        assert!(!g.laptop());
        for i in 0..21 {
            g.observe(3. + i as f64 / 30., true);
        }
        assert!(g.laptop());
        for i in 0..24 {
            g.observe(4. + i as f64 / 90., true);
        }
        assert!(g.laptop());
    }
}
