use super::*;
use crate::catalog::{Form, Frond, LeafShape, Phyllotaxis};

pub(super) fn frond_label(frond: Frond) -> &'static str {
    match frond {
        Frond::Pinnate => "Pinnate",
        Frond::Divided => "Finely divided",
        Frond::Maidenhair => "Maidenhair",
    }
}

pub(super) struct Comparison {
    pub ids: [String; 2],
    pub active: usize,
    yaw: [f32; 2],
    images: [Option<Portrait>; 2],
    blossoms: HashMap<String, TextureHandle>,
}
struct Portrait {
    key: (String, Season, f32, f32),
    texture: TextureHandle,
}
impl Comparison {
    pub fn invalidate(&mut self) {
        self.images = [None, None];
        self.blossoms.clear();
    }
}

// Measure the actual typeface. Common names and signatures in the editable
// catalog can be much wider than a character-count estimate.
pub(super) fn fit_left(
    p: &Painter,
    at: Pos2,
    width: f32,
    text: &str,
    size: f32,
    color: Color32,
    bold: bool,
) {
    let family = if bold {
        FontFamily::Name("strong".into())
    } else {
        FontFamily::Proportional
    };
    let mut font = FontId::new(size, family);
    let mut line = p.layout_no_wrap(text.into(), font.clone(), color);
    if line.size().x > width {
        font.size = (size * (width - 1.) / line.size().x).max(10.5);
        line = p.layout_no_wrap(text.into(), font, color);
    }
    let bounds = rect(at.x, at.y - size, width, size * 2.);
    p.with_clip_rect(p.clip_rect().intersect(bounds)).galley(
        at - vec2(0., line.size().y * 0.5),
        line,
        color,
    );
}

impl Gui {
    pub(super) fn compare(&mut self) {
        self.care.close();
        if self.catalog.plants.is_empty() {
            return;
        }
        let focus = self
            .selected
            .map(|i| self.park.items[i].id.as_str())
            .or_else(|| {
                self.selected_stem
                    .map(|s| self.catalog.plants[s.species].id.as_str())
            })
            .or(self.brush.as_deref())
            .and_then(|id| self.catalog.get(id))
            .or_else(|| {
                self.catalog
                    .plants
                    .iter()
                    .find(|s| Some(s.group) == self.tab)
            })
            .unwrap_or(&self.catalog.plants[0]);
        let other = self
            .catalog
            .plants
            .iter()
            .find(|s| s.group == focus.group && s.id != focus.id)
            .unwrap_or(focus);
        self.tab = Some(focus.group);
        self.comparison = Some(Comparison {
            ids: [focus.id.clone(), other.id.clone()],
            active: 1,
            yaw: [-0.47; 2],
            images: [None, None],
            blossoms: HashMap::new(),
        });
        self.playing = false;
        // A comparison is a detour from editing. Keep the original selection
        // for Back, even when the user browses different library entries.
        self.brush = None;
        self.last_placed = None;
        self.moving = None;
        self.rotation = 0.;
        self.swap = None;
    }
    pub(super) fn comparison_view(&mut self, ui: &Ui, r: Rect) {
        let p = ui.painter();
        p.rect_filled(r, 0, Color32::from_rgb(233, 239, 235));
        self.season_bar(ui, r);
        let (year, season) = match self.preview.request {
            Some(Change::Season(s)) => (self.year, s),
            Some(Change::Year(y)) => (y, self.season),
            _ => (self.year, self.season),
        };
        let c = self.comparison.as_mut().unwrap();
        let shortcuts = !ui.ctx().egui_wants_keyboard_input()
            && self.project.is_none()
            && !self.help
            && ui.input(|i| i.modifiers.is_none());
        if shortcuts && ui.input(|i| i.key_pressed(Key::A)) {
            c.active = 0;
        } else if shortcuts && ui.input(|i| i.key_pressed(Key::B)) {
            c.active = 1;
        }
        let slot = if c.active == 0 { "A" } else { "B" };
        let heading_width = r.width() - if r.width() > 850. { 522. } else { 478. };
        fit_left(
            p,
            r.min + vec2(20., 27.),
            heading_width,
            &format!("Pick {slot} from the library"),
            19.,
            INK,
            true,
        );
        fit_left(
            p,
            r.min + vec2(20., 49.),
            heading_width,
            "Click A or B  ·  Portraits fit separately",
            12.6,
            MUTED,
            false,
        );
        if tool(
            ui,
            rect(r.right() - 59., r.top() + 21., 34., 34.),
            Icon::Close,
            "Return to park",
            false,
        ) {
            self.comparison = None;
            return;
        }
        let width = (r.width() - 52.) / 2.;
        for j in 0..2 {
            let id = if j == c.active {
                self.preview.comparison.as_ref().unwrap_or(&c.ids[j])
            } else {
                &c.ids[j]
            };
            let Some(s) = self.catalog.get(id) else {
                continue;
            };
            let card = rect(
                r.left() + 18. + (width + 16.) * j as f32,
                r.top() + 76.,
                width,
                r.height() - 94.,
            );
            let card_hit = ui
                .interact(
                    card,
                    ui.scope_id().with(("species", j)),
                    Sense::click_and_drag(),
                )
                .on_hover_cursor(CursorIcon::Grab);
            if card_hit.clicked() || card_hit.dragged() {
                if c.active != j {
                    ui.ctx().request_repaint();
                }
                c.active = j;
            }
            if card_hit.dragged() {
                c.yaw[j] += card_hit.drag_delta().x * 0.016;
            }
            let key = (s.id.clone(), season, year, c.yaw[j]);
            if c.images[j].as_ref().is_none_or(|img| img.key != key) {
                let image = mesh::portrait::<600>(Some(s), season, year, c.yaw[j]);
                c.images[j] = Some(Portrait {
                    key,
                    texture: ui.ctx().load_texture(
                        format!("specimen{j}"),
                        image,
                        TextureOptions::LINEAR,
                    ),
                });
            }
            let texture = c.images[j].as_ref().unwrap().texture.id();
            let compact = card.height() < 470.;
            let active = j == c.active;
            p.rect(
                card,
                13,
                WHITE,
                Stroke::new(
                    if active { 1.8 } else { 1. },
                    if active { GREEN } else { LINE },
                ),
                StrokeKind::Inside,
            );
            let at = card.min + vec2(29., 31.);
            p.circle_filled(at, 14., if active { GREEN } else { PALE });
            center(
                p,
                at,
                if j == 0 { "A" } else { "B" },
                14.,
                if active { WHITE } else { MUTED },
                true,
            );
            let zoom = rect(card.right() - 83., card.top() + 14., 70., 33.);
            let expand = hit(ui, zoom, ("study_specimen", j))
                .on_hover_text("Open specimen study  (I for active card)");
            p.rect_filled(zoom, 7, if expand.hovered() { LINE } else { TINT });
            center(p, zoom.center(), "Study  ↗", 13., GREEN, true);
            if expand.clicked() || (shortcuts && active && ui.input(|i| i.key_pressed(Key::I))) {
                self.study = Some(study::Study::new(&s.id, 87));
                self.playing = false;
                ui.ctx().request_repaint();
            }
            let title_width = zoom.left() - at.x - 32.;
            fit_left(p, at + vec2(25., -9.), title_width, &s.name, 18., INK, true);
            fit_left(
                p,
                at + vec2(25., 12.),
                title_width,
                &s.scientific,
                13.,
                MUTED,
                false,
            );
            if card_hit.hover_pos().is_some_and(|q| q.y < card.top() + 60.) {
                card_hit.clone().on_hover_ui(|ui| {
                    ui.strong(format!("{} · {}", s.name, s.scientific));
                    if !s.habitat.is_empty() {
                        ui.label(&s.habitat);
                    }
                    ui.small("Click a card or press A or B, then choose from the library. Drag a portrait to turn it.");
                });
            }
            let table = card.bottom() - if compact { 171. } else { 193. };
            let stage = rect(
                card.left() + 12.,
                card.top() + 61.,
                width - 24.,
                table - card.top() - 68.,
            );
            p.rect_filled(stage, 9, Color32::from_rgb(247, 248, 242));
            let sz = (stage.height() - 12.).min(stage.width() * 0.72);
            let pivot = stage.center() - vec2(stage.width() * 0.129, 0.);
            let portrait = Rect::from_center_size(pivot, Vec2::splat(sz));
            p.add(Shape::ellipse_filled(
                pivot + vec2(0., sz * 0.47),
                vec2(sz * 0.26, sz * 0.03),
                Color32::from_black_alpha(20),
            ));
            p.image(texture, portrait, rect(0., 0., 1., 1.), WHITE);
            let has_bloom = s.petals.is_some() && s.flower_color().is_some();
            let dy = if has_bloom {
                stage.height() * 0.245
            } else {
                0.
            };
            let at = stage.right_center() - vec2(stage.width() * 0.15, 10. + dy);
            let radius =
                (stage.width() * 0.118).min(stage.height() * if has_bloom { 0.18 } else { 0.32 });
            p.circle_filled(at, radius, WHITE);
            p.circle_stroke(at, radius, Stroke::new(1., LINE));
            shoot(p, at, radius, s);
            center(
                p,
                at + vec2(0., radius + 12.),
                if s.form == Form::Whorled {
                    "Spiral".to_owned()
                } else if s.form == Form::Palm {
                    "Pinnate".into()
                } else if s.form == Form::Fern {
                    "Frond".into()
                } else if s.form == Form::Cactus {
                    "Areoles".into()
                } else {
                    format!("{:?}", s.phyllotaxis)
                },
                11.5,
                MUTED,
                true,
            );
            let hover = card_hit.hover_pos().filter(|_| !card_hit.dragged());
            if has_bloom {
                let tex = c.blossoms.entry(s.id.clone()).or_insert_with(|| {
                    ui.ctx().load_texture(
                        format!("flower-{}", s.id),
                        mesh::macro_view(s),
                        TextureOptions::LINEAR,
                    )
                });
                let mid = at + vec2(0., 2. * dy);
                let bg = Color32::from_rgb(63, 87, 72);
                p.circle_filled(mid, radius, bg);
                p.image(
                    tex.id(),
                    Rect::from_center_size(mid, Vec2::splat(radius * 1.60)),
                    rect(0., 0., 1., 1.),
                    WHITE,
                );
                center(p, mid + vec2(0., radius + 12.), "Flower", 11.5, MUTED, true);
                if hover.is_some_and(|pos| pos.distance(mid) < radius + 6.) {
                    let size = (stage.height() - 11.).min(stage.width() * 0.66);
                    let r = Rect::from_center_size(pivot, Vec2::splat(size));
                    p.rect_filled(r, 10, bg);
                    p.image(tex.id(), r.shrink(8.), rect(0., 0., 1., 1.), WHITE);
                }
            }
            if hover.is_some_and(|pos| pos.distance(at) < radius + 6.) {
                let radius = (stage.height() * 0.45).min(stage.width() * 0.33);
                p.circle_filled(pivot, radius, WHITE);
                p.circle_stroke(pivot, radius, Stroke::new(1., LINE));
                shoot(p, pivot, radius, s);
            }
            if let Some(pos) =
                hover.filter(|pos| portrait.contains(*pos) && pos.x < at.x - radius - 4.)
            {
                // Move a lens over the full resolution mesh portrait to inspect leaf and flower structure.
                let side = (stage.height() * 0.87).min(stage.width() * 0.46);
                let x = if pos.x < stage.center().x {
                    stage.right() - side - 3.
                } else {
                    stage.left() + 3.
                };
                let lens = rect(x, stage.center().y - side * 0.5, side, side);
                let uv = (pos - portrait.min) / sz;
                let uv = uv.clamp(Vec2::splat(0.135), Vec2::splat(0.865));
                p.rect(lens, 8, WHITE, Stroke::new(1., LINE), StrokeKind::Inside);
                p.image(
                    texture,
                    lens.shrink(5.),
                    Rect::from_center_size(uv.to_pos2(), Vec2::splat(0.27)),
                    WHITE,
                );
                p.circle_stroke(pos, 9., Stroke::new(1.5, GREEN));
            }
            traits(p, card, s, year, season, table, compact);
        }
    }
}

fn traits(
    p: &Painter,
    card: Rect,
    s: &Species,
    year: f32,
    season: Season,
    top: f32,
    compact: bool,
) {
    let x = card.left() + 17.;
    let right = card.right() - 17.;
    let w = right - x;
    let (h, d) = s.size(year);
    let plant_size = if s.group == Group::Flower {
        format!("Peak   {h:.2} × {d:.2} m")
    } else {
        format!("{h:.2} m tall    ×    {d:.2} m wide")
    };
    fit_left(
        p,
        pos2(x, top + 11.),
        w - 63.,
        &plant_size,
        14.,
        GREEN,
        true,
    );
    let swatches = [Some(s.foliage), Some(s.bark), s.flower_color()];
    for (i, c) in swatches.into_iter().flatten().enumerate() {
        let [r, g, b] = c;
        let pos = pos2(right - 8. - 20. * i as f32, top + 11.);
        p.circle_filled(pos, 7., Color32::from_rgb(r, g, b));
        p.circle_stroke(pos, 7., Stroke::new(1., Color32::from_black_alpha(27)));
    }
    fit_left(p, pos2(x, top + 35.), w, &s.signature, 13.4, INK, false);
    p.line_segment(
        [pos2(x, top + 53.), pos2(right, top + 53.)],
        Stroke::new(1., LINE),
    );
    let habit = s
        .rasgos_leaf_habit
        .as_deref()
        .map(|h| h.replace('_', " "))
        .unwrap_or_else(|| format!("{:?}", s.habit));
    let pollination = match s.rasgos_pollination.as_deref() {
        Some("Entomophily") => "Insects",
        Some("Anemophily") => "Wind",
        Some("Zoophily") => "Animals",
        Some(a) => a,
        None => "—",
    };
    let fruit = match s.rasgos_fruit.as_deref() {
        Some("Dry_pericarp") => "Dry",
        Some(v) => v,
        None => "—",
    };
    let leaf = if s.form == Form::Fern {
        frond_label(s.frond).into()
    } else if s.bipinnate {
        "Bipinnate".to_owned()
    } else if s.form == Form::Whorled {
        "Triangular".to_owned()
    } else {
        format!(
            "{:?}{}",
            s.leaf_shape,
            s.rasgos_leaf
                .as_ref()
                .map(|t| format!("  ·  {}", t.replace('_', " ")))
                .unwrap_or_default()
        )
    };
    let windows = if s.bloom.is_empty() {
        "—".to_string()
    } else {
        s.bloom
            .iter()
            .map(|t| format!("{t:?}"))
            .collect::<Vec<_>>()
            .join(" / ")
    };
    let (k, v) = if s.form == Form::Fern {
        ("Reproduction", "Spores".to_owned())
    } else if s.group == Group::Flower {
        ("Flower form", format!("{:?}", s.inflorescence))
    } else {
        ("Pollination / fruit", format!("{pollination}  ·  {fruit}"))
    };
    let (last, value) = if let Some(h) = s.rasgos_max_height_m {
        ("Rasgos-CL max.", format!("{h} m"))
    } else {
        (
            "Winter retention",
            format!("{:.0}%  ·  estimate", s.retention(Season::Winter) * 100.),
        )
    };
    let (habit, leaf) = if let Some(ribs) = s.ribs {
        (
            (
                "Stem shape",
                if s.stem_diameter_cm.is_some() {
                    "Columnar"
                } else {
                    "Globose"
                }
                .into(),
            ),
            (
                "Stem surface",
                format!("{ribs} ribs  ·  {} spines per areole", s.thorn_count),
            ),
        )
    } else {
        (("Leaf habit", habit), ("Leaf shape", leaf))
    };
    for (i, (key, val)) in [habit, leaf, ("Bloom", windows), (k, v), (last, value)]
        .into_iter()
        .enumerate()
    {
        let y = top + 67. + i as f32 * if compact { 21. } else { 25.5 };
        left(p, pos2(x, y), key, 12.5, MUTED, false);
        let size = ((w - 102.) / (val.chars().count().max(1) as f32 * 0.5)).clamp(10., 13.);
        label(
            p,
            pos2(right, y),
            val,
            size,
            if i == 2 && s.blooms(season, year) {
                GREEN
            } else {
                INK
            },
            true,
            Align2::RIGHT_CENTER,
        );
    }
}

#[test]
fn keyboard_comparison_keeps_the_park_selection() {
    let ctx = Context::default();
    let mut gui = Gui::new(&ctx, None);
    gui.park = Park::empty();
    gui.park.add("quillay", 0., 0., 0.);
    gui.selected = Some(0);
    gui.compare();
    assert_eq!(gui.comparison.as_ref().unwrap().ids[0], "quillay");
    for (key, slot) in [(Key::A, 0), (Key::B, 1), (Key::I, 1)] {
        let input = RawInput {
            screen_rect: Some(rect(0., 0., 970., 640.)),
            events: vec![Event::Key {
                key,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            }],
            ..Default::default()
        };
        ctx.run_ui(input, |ui| {
            gui.comparison_view(ui, rect(276., 66., 694., 478.))
        })
        .textures_delta
        .clear();
        assert_eq!(gui.comparison.as_ref().unwrap().active, slot);
    }
    assert!(gui.study.is_some());
    assert_eq!(gui.selected, Some(0));
}

/// Reference sketch of a shoot even in the plant's dormant season.
pub(super) fn shoot(p: &Painter, c: Pos2, r: f32, s: &Species) {
    let along = vec2(0.26, -0.966);
    let side = along.rot90();
    let [red, g, b] = s.foliage;
    let leaf = Color32::from_rgb(red, g, b);
    let base = c - along * r * 0.72;
    let vein = s.leaf_vein.map(|[r, g, b]| Color32::from_rgb(r, g, b));
    if let Some(ribs) = s.ribs {
        // A plan view of the stem exposes the actual rib count. Sample the
        // radiating spines of three areoles at intervals around the rim.
        let [red, green, blue] = s.bark;
        let spine = Color32::from_rgb(red, green, blue);
        let [red, green, blue] = s.accent;
        let pad = Color32::from_rgb(red, green, blue);
        let step = std::f32::consts::TAU / ribs as f32;
        p.circle_filled(c, r * 0.53, leaf);
        for i in 0..ribs {
            let angle = i as f32 * step;
            let point = |a| c + Vec2::angled(a) * r * 0.51;
            let peak = c + Vec2::angled(angle) * r * 0.68;
            for sign in [-1., 1.] {
                p.add(Shape::convex_polygon(
                    vec![c, peak, point(angle + sign * step * 0.5)],
                    leaf.gamma_multiply(if sign < 0. { 0.76 } else { 1. }),
                    Stroke::NONE,
                ));
            }
            if i % (ribs / 3) == 0 {
                p.circle_filled(peak, r * 0.063, pad);
                for k in 0..s.thorn_count {
                    let a = angle + k as f32 * std::f32::consts::TAU / s.thorn_count as f32;
                    let end = peak + Vec2::angled(a) * r * if k == 0 { 0.27 } else { 0.15 };
                    p.line_segment([peak, end], Stroke::new((r * 0.013).max(0.7), spine));
                }
            }
        }
        return;
    }
    if s.form == Form::Fern {
        let [red, green, blue] = s.petiole.unwrap_or(s.bark);
        let stem = Stroke::new((r * 0.023).max(0.65), Color32::from_rgb(red, green, blue));
        let foot = c - along * r * 0.86;
        let tip = c + along * r * 0.87;
        p.line_segment([foot, tip], stem);
        let pairs = s.division_pairs.unwrap_or(12);
        let pinnate = s.frond == Frond::Pinnate;
        for i in 0..pairs {
            let t = (i as f32 + 0.5) / pairs as f32;
            let base = foot.lerp(tip, 0.24 + 0.69 * t);
            let span = if pinnate {
                (t * 2.85 + 0.29).sin().sqrt() * 0.34
            } else {
                (1. - t * 0.91) * 0.68
            };
            for sign in [-1., 1.] {
                let edge = (side * sign + along * 0.45) * span * r;
                let width = along * (0.55 * r / pairs.max(4) as f32);
                if pinnate {
                    p.add(Shape::convex_polygon(
                        vec![
                            base,
                            base + edge * 0.4 - width,
                            base + edge,
                            base + edge * 0.4 + width,
                        ],
                        leaf,
                        Stroke::NONE,
                    ));
                    continue;
                }
                p.line_segment([base, base + edge], stem);
                let fan = s.frond == Frond::Maidenhair;
                let count = if fan { 4 } else { 8 };
                let step = edge / count as f32;
                for j in 0..count {
                    let origin = base + step * j as f32;
                    for side in [-1., 1.] {
                        let end = origin + width * side + step * 0.53;
                        if fan {
                            p.add(Shape::convex_polygon(
                                vec![
                                    origin,
                                    end - step * 0.45,
                                    end + width * (side * 0.23),
                                    end + step * 0.45,
                                ],
                                leaf,
                                Stroke::NONE,
                            ));
                        } else {
                            p.add(Shape::convex_polygon(
                                vec![origin, end, origin + step * 0.86],
                                leaf,
                                Stroke::NONE,
                            ));
                        }
                    }
                }
            }
        }
        return;
    }
    if s.form == Form::Palm {
        // A single pinnate frond with paired, folded leaflets.
        let foot = c - along * r * 0.86;
        let tip = c + along * r * 0.88;
        p.line_segment([foot, tip], Stroke::new(r * 0.035, leaf));
        for j in 0..15 {
            let t = 0.11 + j as f32 * 0.056;
            let root = foot.lerp(tip, t);
            let len = r * 0.43 * (t * std::f32::consts::PI).sin().sqrt();
            for sign in [-1., 1.] {
                let end = root + (side * sign + along * 0.63) * len;
                let mid = root.lerp(end, 0.42);
                for k in [-1., 1.] {
                    p.add(Shape::convex_polygon(
                        vec![root, mid + along * k * r * 0.048, end],
                        leaf.gamma_multiply(if k > 0. { 0.84 } else { 1. }),
                        Stroke::NONE,
                    ));
                }
            }
        }
        return;
    }
    if s.inflorescence == crate::catalog::Inflorescence::Panicle && s.leaf_shape == LeafShape::Lobed
    {
        let o = c + vec2(0., r * 0.14);
        let vein = Stroke::new(r * 0.016, Color32::from_rgb(157, 191, 113));
        let pt = |i: usize| {
            let angle = i as f32 * std::f32::consts::TAU / 72. - std::f32::consts::FRAC_PI_2;
            let u = (i % 12) as f32 / 6.;
            let l = 0.93 - (u - 1.).abs() * 0.22;
            let d = Vec2::angled(angle);
            o + d * r * (l - if i.is_multiple_of(2) { 0. } else { 0.07 }) * (0.94 - d.y * 0.075)
        };
        for j in 0..72 {
            p.add(Shape::convex_polygon(
                vec![o, pt(j), pt(j + 1)],
                leaf.gamma_multiply(if j % 12 < 6 { 0.89 } else { 1. }),
                Stroke::NONE,
            ));
        }
        for j in (6..72).step_by(12) {
            p.line_segment([o, pt(j)], vein);
            for k in 1..=4 {
                for edge in [pt(j + k), pt(j - k)] {
                    p.line_segment(
                        [o.lerp(pt(j), 0.91 - k as f32 * 0.16), edge],
                        Stroke::new(0.65, Color32::from_white_alpha(102)),
                    );
                }
            }
        }
        p.line_segment(
            [o, c + vec2(0., r * 0.93)],
            Stroke::new(r * 0.037, Color32::from_rgb(171, 89, 61)),
        );
        return;
    }
    let basal = s.phyllotaxis == Phyllotaxis::Basal;
    if !basal {
        p.line_segment(
            [base, c + along * r * 0.68],
            Stroke::new(1.7, Color32::from_rgb(136, 101, 63)),
        );
    }
    if s.form == Form::Whorled || s.leaf_shape == LeafShape::Scale {
        // Overlapping stiff blades seen in profile, with a broader base on Araucaria.
        let broad = s.form == Form::Whorled;
        for i in (0..13).rev() {
            let at = base + along * r * (i as f32 * 0.095);
            for k in [-1., 1., 0.] {
                let axis = along * r * if broad { 0.51 } else { 0.26 }
                    + side * k * r * if broad { 0.30 } else { 0.14 };
                let axis = axis * (1. - i as f32 * 0.017);
                let width = axis.rot90() * s.blade_ratio(if broad { 0.24 } else { 0.19 });
                for j in [-1., 1.] {
                    let tint = leaf.gamma_multiply(if j > 0. { 0.84 } else { 1. });
                    p.add(Shape::convex_polygon(
                        vec![at, at + width * j, at + axis],
                        tint,
                        Stroke::new(0.42, Color32::from_white_alpha(102)),
                    ));
                }
            }
        }
        return;
    }
    let n = if s.bipinnate {
        if s.phyllotaxis == Phyllotaxis::Opposite {
            2
        } else {
            4
        }
    } else if s.floral_detail == crate::catalog::FloralDetail::Trumpet {
        3
    } else if basal {
        7
    } else if s.phyllotaxis == Phyllotaxis::Alternate {
        6
    } else {
        3
    };
    for i in 0..n {
        let start = if basal {
            base
        } else {
            base + along * r * (0.15 + 1.04 * i as f32 / n as f32)
        };
        for k in 0..s.thorn_count {
            let part = k as f32 / (s.thorn_count.max(2) - 1) as f32 - 0.5;
            let dir = Vec2::angled(1.42 + part * 2.7);
            let a = dir.rot90() * r * 0.025;
            p.add(Shape::convex_polygon(
                vec![start + a, start - a, start + dir * r * 0.39],
                Color32::from_rgb(160, 129, 79),
                Stroke::NONE,
            ));
        }
        let signs: &[f32] = match s.phyllotaxis {
            Phyllotaxis::Alternate => {
                if i % 2 == 0 {
                    &[1.]
                } else {
                    &[-1.]
                }
            }
            Phyllotaxis::Whorled => &[1., -1., 0.],
            Phyllotaxis::Opposite => &[1., -1.],
            Phyllotaxis::Basal => &[0.],
        };
        for &sign in signs {
            let v = if basal {
                let u = 6. * i as f32 / (n - 1) as f32;
                Vec2::angled(-2.39 + 0.27 * u) * r * (1.46 - 0.17 * (u - 3.).abs())
            } else {
                (along * 0.39 + side * sign * 0.64) * r * (0.72 + s.leaf_scale * 0.21)
            };
            let leaf = if i == 0
                && sign > 0.
                && let Some([a, b, c]) = s.leaf_underside
            {
                Color32::from_rgb(a, b, c)
            } else {
                leaf
            };
            let width = match s.leaf_shape {
                LeafShape::Linear | LeafShape::Needle | LeafShape::Strap | LeafShape::Scale => {
                    0.064
                }
                LeafShape::Lanceolate => 0.15,
                LeafShape::Heart | LeafShape::Round | LeafShape::Lobed => 0.36,
                _ => 0.25,
            };
            let (start, v) = if let Some([r, g, b]) = s.petiole {
                let junction = start + v * 0.2;
                p.line_segment(
                    [start, junction],
                    Stroke::new(1.7, Color32::from_rgb(r, g, b)),
                );
                (junction, v * 0.8)
            } else {
                (start, v)
            };
            let mid = v.rot90() * s.blade_ratio(width);
            if s.leaf_shape == LeafShape::Compound {
                let across = v.rot90() * s.blade_ratio(0.4);
                let point = |a: glam::Vec2| start + v * a.x + across * a.y;
                crate::models::leaves::compound(s, true, |a, b, stem| {
                    let root = point(a);
                    let tip = point(b);
                    if stem {
                        p.line_segment([root, tip], Stroke::new(r * 0.011, leaf));
                    } else {
                        let mid = root.lerp(tip, 0.48);
                        let half = if s.bipinnate { 0.10 } else { 0.18 };
                        let w = (tip - root).rot90() * half;
                        p.add(Shape::convex_polygon(
                            vec![root, mid + w, tip, mid - w],
                            leaf,
                            Stroke::NONE,
                        ));
                    }
                });
                continue;
            } else if matches!(
                s.leaf_shape,
                LeafShape::Oval | LeafShape::Round | LeafShape::Lanceolate | LeafShape::Heart
            ) {
                for k in [-1., 1.] {
                    let edge = |t: f32| {
                        let f = (std::f32::consts::PI * t).sin().max(0.);
                        let width = match s.leaf_shape {
                            LeafShape::Lanceolate => f.powf(0.94),
                            LeafShape::Round => f.sqrt(),
                            LeafShape::Heart => f.sqrt() * (1.55 - t),
                            _ => f.powf(0.62),
                        };
                        start + v * (0.075 + 0.925 * t) + mid * k * width
                    };
                    let blade = (0..=18).map(|i| edge(i as f32 / 18.)).collect();
                    let tone = leaf.gamma_multiply(if k > 0. { 0.86 } else { 1. });
                    p.add(Shape::convex_polygon(blade, tone, Stroke::NONE));
                    if s.apiculate {
                        p.add(Shape::convex_polygon(
                            vec![edge(0.915), start + v * 1.10, start + v * 0.89],
                            tone,
                            Stroke::NONE,
                        ));
                    }
                    for j in 0..s.leaf_teeth {
                        let t = 0.28 + 0.55 * j as f32 / s.leaf_teeth as f32;
                        let tooth =
                            edge(t) + (mid * k + v * 0.31) * (0.23 / (s.leaf_teeth as f32).sqrt());
                        p.add(Shape::convex_polygon(
                            vec![edge(t - 0.09), tooth, edge(t + 0.06)],
                            tone,
                            Stroke::NONE,
                        ));
                    }
                    if r > 55. {
                        for t in [0.26, 0.42, 0.58, 0.74] {
                            p.line_segment(
                                [start + v * t, edge(t + 0.13)],
                                Stroke::new(0.65, vein.unwrap_or(Color32::from_white_alpha(85))),
                            );
                        }
                    }
                }
            } else {
                for k in [-1., 1.] {
                    let tip = start + v;
                    let wing = start + v * 0.53 + mid * k;
                    let bottom = start + v * 0.31 + mid * k * 0.85;
                    p.add(Shape::convex_polygon(
                        vec![start, bottom, wing, start + v * 0.78 + mid * k * 0.71, tip],
                        leaf.gamma_multiply(if k > 0. { 0.86 } else { 1. }),
                        Stroke::NONE,
                    ));
                    if matches!(s.leaf_shape, LeafShape::Spiny | LeafShape::Lobed) {
                        p.add(Shape::convex_polygon(
                            vec![bottom, wing + mid * k * 0.5, wing],
                            leaf,
                            Stroke::NONE,
                        ));
                    }
                }
            }
            p.line_segment(
                [start, start + v * 0.93],
                Stroke::new(
                    if vein.is_some() { 1.45 } else { 0.9 },
                    vein.unwrap_or(Color32::from_rgb(162, 183, 94)),
                ),
            );
        }
    }
}
