//! Machine-local graphics preferences. Park files and exports stay independent.
mod calibrate;
mod panel;

use super::*;
use crate::{landscape::Scope, render::Options};
pub(super) use calibrate::Trial;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
enum Preset {
    #[default]
    Detail,
    Balanced,
    Laptop,
    Low,
    Minimum,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
enum Mode {
    #[default]
    Auto,
    Fixed(Preset),
    Custom,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
enum Plants {
    Full,
    Simple,
    Sparse,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub(super) struct Quality {
    plants: Plants,
    pub options: Options,
}

impl Quality {
    pub fn apply(self, scope: &mut Scope) {
        scope.laptop = self.plants != Plants::Full;
        scope.economy = self.plants == Plants::Sparse;
        scope.grass =
            (scope.economy || self.options.grass == scope.laptop).then_some(self.options.grass);
    }

    fn detail() -> Self {
        Self {
            plants: Plants::Full,
            options: Options::detail(),
        }
    }
}

impl Preset {
    const ALL: [Self; 5] = [
        Self::Detail,
        Self::Balanced,
        Self::Laptop,
        Self::Low,
        Self::Minimum,
    ];

    fn quality(self) -> Quality {
        let (plants, options) = match self {
            Self::Detail => return Quality::detail(),
            Self::Balanced => (
                Plants::Simple,
                Options {
                    post: true,
                    occlusion: true,
                    wind: true,
                    grass: true,
                    msaa: false,
                    scale: 85,
                    ..Options::laptop()
                },
            ),
            Self::Laptop => (Plants::Simple, Options::laptop()),
            Self::Low | Self::Minimum => (
                Plants::Sparse,
                Options {
                    shadows: false,
                    msaa: false,
                    scale: if self == Self::Low { 67 } else { 50 },
                    ..Options::laptop()
                },
            ),
        };
        Quality { plants, options }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Detail => "Detail",
            Self::Balanced => "Balanced",
            Self::Laptop => "Laptop",
            Self::Low => "Low",
            Self::Minimum => "Minimum",
        }
    }

    fn from_label(s: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|p| p.label().eq_ignore_ascii_case(s))
    }

    fn lighter(self) -> Self {
        match self {
            Self::Detail => Self::Balanced,
            Self::Balanced => Self::Laptop,
            Self::Laptop => Self::Low,
            Self::Low | Self::Minimum => Self::Minimum,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct ResultAtSize {
    adapter: String,
    pixels: u64,
    preset: Preset,
    draw_ms: Option<f64>,
}

#[derive(Clone, Serialize, Deserialize)]
struct Preferences {
    mode: Mode,
    custom: Quality,
    measured: Option<ResultAtSize>,
    show_fps: bool,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            mode: Mode::Auto,
            custom: Quality::detail(),
            measured: None,
            show_fps: false,
        }
    }
}

const SETTINGS_KEY: &str = "graphics_settings_v1";

#[derive(Clone, Default)]
pub(super) struct Graphics {
    prefs: Preferences,
    // These are never written back. An especially busy session should not
    // permanently lower the quality chosen by the first-launch check.
    session: Option<Preset>,
    forced: bool,
    adapter: Option<String>,
    check: bool,
    pace: Pace,
}

#[derive(Clone, Default)]
struct Pace {
    previous: Option<f64>,
    samples: u32,
    late: u32,
    severe: u32,
    seconds: f64,
    next_change: f64,
    fps: Option<u32>,
}

impl Graphics {
    pub fn new(storage: Option<&dyn eframe::Storage>) -> Self {
        let override_mode = std::env::var("MIYAWAKI_GRAPHICS").ok();
        Self::load(storage, override_mode.as_deref())
    }

    fn load(storage: Option<&dyn eframe::Storage>, override_mode: Option<&str>) -> Self {
        let mut prefs = storage
            .and_then(|s| eframe::get_value::<Preferences>(s, SETTINGS_KEY))
            .unwrap_or_else(|| {
                // Older versions saved just the Auto, Laptop or Detail enum.
                let mode = storage
                    .and_then(|s| s.get_string("graphics"))
                    .and_then(|s| Preset::from_label(s.trim()))
                    .map_or(Mode::Auto, Mode::Fixed);
                Preferences {
                    mode,
                    ..Preferences::default()
                }
            });
        prefs.custom.options.scale = prefs.custom.options.scale.clamp(50, 100);
        let forced = override_mode.and_then(Preset::from_label);
        if let Some(p) = forced {
            prefs.mode = Mode::Fixed(p);
        }
        Self {
            prefs,
            forced: forced.is_some(),
            ..Self::default()
        }
    }

    pub fn save(&self, storage: &mut dyn eframe::Storage) {
        if !self.forced {
            eframe::set_value(storage, SETTINGS_KEY, &self.prefs);
        }
    }

    pub fn attach(&mut self, adapter: String) {
        self.adapter = Some(adapter);
        self.check = self.prefs.mode == Mode::Auto;
    }

    fn automatic(&self) -> Preset {
        self.session
            .or_else(|| self.prefs.measured.as_ref().map(|m| m.preset))
            .unwrap_or_default()
    }

    pub fn quality(&self) -> Quality {
        match self.prefs.mode {
            Mode::Auto => self.automatic().quality(),
            Mode::Fixed(p) => p.quality(),
            Mode::Custom => self.prefs.custom,
        }
    }

    pub fn laptop(&self) -> bool {
        self.quality().plants != Plants::Full
    }

    pub fn start_light(&self) -> bool {
        self.check || self.laptop()
    }

    // Only count consecutive moving frames. Ignore idle pacing, duplicate
    // layout passes and isolated stalls. Hold each change for this session.
    fn observe(&mut self, time: f64, moving: bool) -> Option<Preset> {
        let current = self.automatic();
        let p = &mut self.pace;
        if !moving {
            *p = Pace {
                next_change: p.next_change,
                ..Pace::default()
            };
            return None;
        }
        let prev = p.previous.replace(time)?;
        let dt = time - prev;
        if dt <= 0. {
            return None;
        }
        if dt > 1. {
            *p = Pace {
                previous: Some(time),
                next_change: p.next_change,
                ..Pace::default()
            };
            return None;
        }
        p.samples += 1;
        p.seconds += dt;
        p.late += u32::from(dt > 0.0185);
        p.severe += u32::from(dt > 0.040);
        if p.samples < 4 || p.seconds < 0.60 && p.samples < 90 {
            return None;
        }
        let slow = p.samples >= 8
            && (p.late * 3 >= p.samples || p.late >= 3 && p.seconds > 0.019 * p.samples as f64);
        let severe = p.severe >= 4 && p.severe * 2 >= p.samples;
        *p = Pace {
            previous: Some(time),
            next_change: p.next_change,
            fps: Some((p.samples as f64 / p.seconds).round() as u32),
            ..Pace::default()
        };
        if self.prefs.mode != Mode::Auto
            || time < p.next_change
            || current == Preset::Minimum
            || !(slow || severe)
        {
            return None;
        }
        let next = if severe {
            current.lighter().lighter()
        } else {
            current.lighter()
        };
        p.next_change = time + 2.5;
        self.session = Some(next);
        Some(next)
    }

    pub fn motion(&mut self, ui: &Ui, moving: bool) -> Option<String> {
        let (time, focused) = ui.input(|i| (i.time, i.focused));
        self.observe(time, moving && focused).map(|p| {
            format!(
                "Auto selected {} for smoother movement. Press F8 for graphics.",
                p.label()
            )
        })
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
        gui.graphics.prefs.mode = Mode::Fixed(Preset::Detail);
        gui.build_scene(r);
        let detail = gui.scene.clone();
        gui.graphics.prefs.mode = Mode::Fixed(Preset::Laptop);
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
    fn auto_ignores_idle_duplicates_and_hitches_then_steps_down_for_sustained_load() {
        let mut g = Graphics::default();
        for i in 0..45 {
            g.observe(i as f64 * 0.03, false);
            g.observe(i as f64 * 0.03, true);
        }
        let mut time = 3.;
        for i in 0..200 {
            time += if i == 19 { 0.175 } else { 1. / 60. };
            assert_eq!(g.observe(time, true), None);
            assert_eq!(g.observe(time, true), None);
        }
        assert_eq!(g.session, None);
        assert!(g.pace.fps.is_some());
        g.observe(time, false);
        assert_eq!(g.pace.fps, None);
        for i in 0..26 {
            g.observe(time + i as f64 / 30., true);
        }
        assert_eq!(g.session, Some(Preset::Balanced));
        // A faster turn cannot flip the models back mid-walk.
        for i in 0..300 {
            g.observe(time + 1. + i as f64 / 90., true);
        }
        assert_eq!(g.session, Some(Preset::Balanced));
        for i in 0..200 {
            g.observe(time + 6. + i as f64 * 0.12, true);
        }
        assert_eq!(g.session, Some(Preset::Minimum));
    }

    #[test]
    fn fixed_quality_keeps_its_budget_and_all_items_even_during_long_frames() {
        for preset in Preset::ALL {
            let mut g = Graphics::default();
            g.prefs.mode = Mode::Fixed(preset);
            let mut scope = Scope::default();
            g.quality().apply(&mut scope);
            assert_eq!(scope.laptop, preset != Preset::Detail);
            assert_eq!(
                scope.economy,
                matches!(preset, Preset::Low | Preset::Minimum)
            );
            assert_eq!(
                scope.grass.unwrap_or(!scope.laptop),
                g.quality().options.grass
            );
            for i in 0..100 {
                assert_eq!(g.observe(i as f64 * 0.14, true), None);
            }
            assert_eq!(g.quality(), preset.quality());
        }
    }

    #[test]
    fn legacy_settings_and_overrides_do_not_replace_saved_preferences() {
        let mut storage = super::super::tests::Memory::default();
        for preset in ["Detail", "Laptop", "Auto"] {
            eframe::Storage::set_string(&mut storage, "graphics", preset.into());
            let g = Graphics::load(Some(&storage), None);
            assert_eq!(
                g.prefs.mode,
                Preset::from_label(preset).map_or(Mode::Auto, Mode::Fixed)
            );
        }
        let mut original = Graphics::default();
        original.prefs.mode = Mode::Custom;
        original.prefs.custom = Preset::Low.quality();
        original.prefs.custom.options.wind = true;
        original.prefs.custom.options.scale = 75;
        original.prefs.show_fps = true;
        original.save(&mut storage);
        let mut forced = Graphics::load(Some(&storage), Some("minimum"));
        forced.attach("Virtual GPU".into());
        assert!(!forced.check);
        assert_eq!(forced.quality(), Preset::Minimum.quality());
        forced.save(&mut storage);
        let g = Graphics::load(Some(&storage), None);
        assert_eq!(g.prefs.mode, Mode::Custom);
        assert_eq!(g.quality(), original.quality());
        assert!(g.prefs.show_fps);
    }

    #[test]
    fn low_and_custom_views_keep_full_export_meshes() {
        let mut gui = Gui::new(&egui::Context::default(), None);
        gui.scenario(scenarios::Example::Tineo).unwrap();
        gui.change_view(true);
        let r = rect(0., 0., 1024., 720.);
        gui.graphics = Graphics::default();
        gui.build_scene(r);
        let full = gui.scene.clone();
        assert!(!full.grass.is_empty());
        gui.graphics.prefs.mode = Mode::Fixed(Preset::Minimum);
        gui.build_scene(r);
        assert!(gui.scene.scope.economy && gui.scene.grass.is_empty());
        assert_eq!(
            gui.scene.items.len(),
            gui.park.items.len() + gui.scene.generated.len()
        );
        assert!(
            gui.scene.items[..gui.park.items.len()]
                .iter()
                .all(|i| !i.is_empty())
        );
        gui.graphics.prefs.mode = Mode::Custom;
        gui.graphics.prefs.custom = Preset::Minimum.quality();
        gui.graphics.prefs.custom.options.grass = true;
        gui.build_scene(r);
        assert!(!gui.scene.grass.is_empty());
        gui.export = Some("test.png".into());
        gui.build_scene(r);
        assert_eq!(gui.scene.mesh.vertices, full.mesh.vertices);
        assert_eq!(gui.scene.grass, full.grass);
        gui.export = None;
        gui.build_scene(r);
        assert!(gui.scene.scope.economy);
    }

    #[test]
    fn graphics_shortcut_preserves_design_and_can_cancel() {
        let mut t = super::super::tests::Harness::new();
        let original = t.gui.park.clone();
        t.gui.change_view(true);
        t.gui.hide_controls = true;
        t.key(Key::F8, true);
        assert!(t.gui.project.is_some() && !t.gui.hide_controls);
        t.key(Key::F8, false);
        t.key(Key::Escape, true);
        assert!(t.gui.project.is_none() && t.gui.walking);
        assert_eq!(t.gui.park, original);
    }
}
