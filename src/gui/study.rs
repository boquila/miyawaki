//! A close-up of an actual placement, or a label-free review of the catalog.
use super::*;

pub(super) struct Study {
    id: String,
    seed: u32,
    yaw: f32,
    pub blind: bool,
    reveal: bool,
    portrait: Option<(Season, f32, TextureHandle)>,
    flower: Option<TextureHandle>,
    fruit: Option<TextureHandle>,
}
impl Study {
    pub fn new(id: &str, seed: u32) -> Self {
        Self {
            id: id.into(),
            seed,
            yaw: -0.47,
            blind: false,
            reveal: false,
            portrait: None,
            flower: None,
            fruit: None,
        }
    }
}
fn button(ui: &Ui, r: Rect, name: &str, active: bool) -> bool {
    let resp = hit(ui, r, name);
    ui.painter().rect_filled(
        r,
        8,
        if active {
            GREEN
        } else if resp.hovered() {
            LINE
        } else {
            TINT
        },
    );
    center(
        ui.painter(),
        r.center() - vec2(0., 1.),
        name,
        14.,
        if active { WHITE } else { GREEN },
        true,
    );
    resp.clicked()
}
impl Gui {
    pub(super) fn field_guide(&mut self, ui: &Ui) {
        let mut study = self.study.take().unwrap();
        let p = ui.painter();
        let full = ui.max_rect();
        let w = full.width();
        let h = full.height();
        p.rect_filled(full, 0, WHITE);
        logo(p, pos2(36., 34.));
        left(p, pos2(60., 32.), "Specimen study", 22., INK, true);
        let key = |k| ui.input(|i| i.key_pressed(k));
        if key(Key::F5) {
            self.reload(ui.ctx());
            study.portrait = None;
            study.flower = None;
            study.fruit = None;
        }
        if button(ui, rect(w - 144., 14., 122., 38.), "Back   ·   Esc", true) || key(Key::Escape) {
            ui.ctx().request_repaint();
            return;
        }
        if button(ui, rect(255., 15., 131., 36.), "Blind review", study.blind) {
            study.blind = !study.blind;
            study.reveal = false;
        }
        let Some(index) = self.catalog.plants.iter().position(|s| s.id == study.id) else {
            return;
        };
        let count = self.catalog.plants.len();
        let prev =
            button(ui, rect(w - 390., 15., 101., 36.), "Previous", false) || key(Key::ArrowLeft);
        let next =
            button(ui, rect(w - 280., 15., 101., 36.), "Next", false) || key(Key::ArrowRight);
        let mut idx = index;
        if next || prev {
            // Use a permutation so a blind review doesn't simply follow library order.
            let mut order: Vec<usize> = (0..count).collect();
            if study.blind {
                order.sort_by_key(|&j| {
                    self.catalog.plants[j]
                        .id
                        .bytes()
                        .fold(0x811c9dc5u32, |v, b| (v ^ b as u32).wrapping_mul(16777619))
                });
            }
            let at = order.iter().position(|&i| i == index).unwrap();
            idx = order[(at + if next { 1 } else { count - 1 }) % count];
            study = study::Study {
                blind: study.blind,
                ..Study::new(&self.catalog.plants[idx].id, 87)
            };
        }
        let s = &self.catalog.plants[idx];
        let split = (w * 0.56).min(w - 445.);
        let stage = rect(0., 66., split, h - 66.);
        p.rect_filled(stage, 0, Color32::from_rgb(240, 244, 235));
        let input = ui
            .interact(stage, ui.scope_id().with("turn"), Sense::drag())
            .on_hover_cursor(CursorIcon::Grab);
        if input.dragged() {
            study.yaw += input.drag_delta().x * 0.012;
        }
        let size = (stage.height() - 106.).min(stage.width() - 45.);
        let at = stage.center() + vec2(0., 6.);
        p.add(Shape::ellipse_filled(
            at + vec2(0., size * 0.46),
            vec2(size * 0.28, size * 0.034),
            Color32::from_black_alpha(20),
        ));
        if study
            .portrait
            .as_ref()
            .is_none_or(|(season, yaw, _)| *season != self.season || *yaw != study.yaw)
        {
            let img = mesh::specimen::<960>(Some(s), self.season, self.year, study.yaw, study.seed);
            study.portrait = Some((
                self.season,
                study.yaw,
                ui.ctx().load_texture("study", img, TextureOptions::LINEAR),
            ));
        }
        p.image(
            study.portrait.as_ref().unwrap().2.id(),
            Rect::from_center_size(at, Vec2::splat(size)),
            rect(0., 0., 1., 1.),
            WHITE,
        );
        center(
            p,
            stage.center_top() + vec2(0., 33.),
            format!("Year {:.1}    ·    {:?}", self.year, self.season),
            15.,
            GREEN,
            true,
        );
        center(
            p,
            stage.center_bottom() - vec2(0., 27.),
            "Drag to turn      ·      Left / Right to browse",
            14.,
            MUTED,
            true,
        );
        let x = split + 30.;
        let width = w - x - 30.;
        let named = !study.blind || study.reveal;
        let title = if named {
            &s.name
        } else {
            "Identify this plant"
        };
        let sub = if named {
            &s.scientific
        } else {
            "Check the silhouette, leaves and reproductive structures."
        };
        left(p, pos2(x, 111.), title, 28., INK, true);
        left(p, pos2(x, 146.), sub, 15., MUTED, false);
        let fruit = s.fruit_in(self.season);
        let has_detail = fruit.is_some() || (s.petals.is_some() && s.flower_color().is_some());
        let radius = (width * 0.229).min((h - 366.) * 0.35);
        let cy = 189. + radius;
        let leaf = pos2(
            x + if has_detail {
                width * 0.24
            } else {
                width * 0.5
            },
            cy,
        );
        p.circle_filled(leaf, radius, PALE);
        compare::shoot(p, leaf, radius * 0.97, s);
        center(
            p,
            leaf + vec2(0., radius + 22.),
            if named {
                if s.form == crate::catalog::Form::Whorled {
                    "Spiral leaves".into()
                } else if s.bipinnate {
                    "Bipinnate leaves".into()
                } else {
                    format!("{:?} leaves", s.phyllotaxis)
                }
            } else {
                "Leaf study".into()
            },
            14.,
            MUTED,
            true,
        );
        if has_detail {
            let texture = if let Some(f) = fruit {
                study.fruit.get_or_insert_with(|| {
                    ui.ctx().load_texture(
                        "study-fruit",
                        mesh::fruit_view(f),
                        TextureOptions::LINEAR,
                    )
                })
            } else {
                study.flower.get_or_insert_with(|| {
                    ui.ctx().load_texture(
                        "study-flower",
                        mesh::macro_view(s),
                        TextureOptions::LINEAR,
                    )
                })
            };
            let bloom = pos2(x + width * 0.76, cy);
            p.circle_filled(bloom, radius, Color32::from_rgb(63, 87, 72));
            p.image(
                texture.id(),
                Rect::from_center_size(bloom, Vec2::splat(radius * 1.72)),
                rect(0., 0., 1., 1.),
                WHITE,
            );
            center(
                p,
                bloom + vec2(0., radius + 22.),
                if fruit.is_some() {
                    "Fruit study"
                } else {
                    "Flower study"
                },
                14.,
                MUTED,
                true,
            );
        }
        let top = cy + radius + 49.;
        p.line_segment([pos2(x, top), pos2(x + width, top)], Stroke::new(1., LINE));
        if named {
            left(p, pos2(x, top + 24.), &s.signature, 14.4, INK, true);
            let (height, d) = s.size(self.year);
            left(
                p,
                pos2(x, top + 54.),
                format!(
                    "{} {height:.2} m tall   ×   {d:.2} m wide     ·     {}",
                    if s.group == Group::Flower {
                        "Peak"
                    } else {
                        "Est."
                    },
                    s.status(self.season)
                ),
                14.,
                GREEN,
                true,
            );
            if top + 260. < h {
                let base = h - 106.;
                let max = s.height_m.iter().copied().fold(0., f32::max);
                let graph = |yr: f32| {
                    pos2(
                        x + width * yr / LAST_YEAR as f32,
                        base - 48. * s.size(yr).0 / max,
                    )
                };
                left(p, pos2(x, base - 73.), "Estimated height", 13., MUTED, true);
                label(
                    p,
                    pos2(x + width, base - 73.),
                    format!("{:.2} m at year 10", s.height_m[LAST_YEAR]),
                    13.,
                    GREEN,
                    true,
                    Align2::RIGHT_CENTER,
                );
                let mut curve = Vec::new();
                for j in 0..=LAST_YEAR {
                    let pt = graph(j as f32);
                    p.line_segment([pt, pos2(pt.x, base)], Stroke::new(1.4, LINE));
                    center(p, pos2(pt.x, base + 14.), j, 12., MUTED, false);
                    curve.push(pt);
                }
                p.add(Shape::line(curve, Stroke::new(2., GREEN)));
                p.circle_filled(graph(self.year), 4., GREEN);
            }
            if top + 145. < h && !(top + 260. < h && top + 283. > h) {
                left(
                    p,
                    pos2(x, top + 84.),
                    if fruit.is_some() {
                        "Illustrative fruiting season. Maturity varies."
                    } else {
                        "Detail studies show reference traits year-round."
                    },
                    13.,
                    MUTED,
                    false,
                );
            }
        }
        if study.blind
            && (button(
                ui,
                rect(x, h - 61., width, 40.),
                if named {
                    "Hide answer   ·   Space"
                } else {
                    "Reveal answer   ·   Space"
                },
                true,
            ) || key(Key::Space))
        {
            study.reveal = !study.reveal;
            ui.ctx().request_repaint();
        } else if !study.blind {
            for (j, season) in Season::ALL.into_iter().enumerate() {
                if button(
                    ui,
                    rect(x + j as f32 * width * 0.25, h - 61., width * 0.25 - 4., 38.),
                    &format!("{season:?}"),
                    self.season == season,
                ) {
                    self.season = season;
                    self.dirty = true;
                    ui.ctx().request_repaint();
                }
            }
        }
        self.study = Some(study);
    }
}
