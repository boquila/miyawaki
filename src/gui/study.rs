//! A close-up of an actual placement, or a label-free review of the catalog.
use super::*;

#[derive(PartialEq)]
struct PortraitKey {
    season: Season,
    year: f32,
    yaw: f32,
    wood_only: bool,
    fixed: bool,
}

pub(super) struct Study {
    id: String,
    origin: (String, u32),
    yaw: f32,
    pub blind: bool,
    pub(super) mode: mesh::StudyMode,
    reveal: bool,
    portrait: Option<(PortraitKey, TextureHandle)>,
    flower: Option<TextureHandle>,
    fruit: Option<TextureHandle>,
}
impl Study {
    pub fn new(id: &str, seed: u32) -> Self {
        Self {
            id: id.into(),
            origin: (id.into(), seed),
            yaw: -0.47,
            blind: false,
            mode: Default::default(),
            reveal: false,
            portrait: None,
            flower: None,
            fruit: None,
        }
    }

    fn seed(&self) -> u32 {
        if self.id == self.origin.0 {
            self.origin.1
        } else {
            87
        }
    }

    // Keep the angle and viewing tools while browsing. Returning to the
    // original species must show the exact individual selected in the park.
    fn browse(&mut self, id: &str) {
        self.id = id.to_owned();
        self.reveal = false;
        self.portrait = None;
        self.flower = None;
        self.fruit = None;
    }
}
fn button(ui: &Ui, r: Rect, name: &str, active: bool) -> bool {
    control(ui, r, name, active).clicked()
}
fn control(ui: &Ui, r: Rect, name: &str, active: bool) -> Response {
    let resp = hit(ui, r, name);
    let resp = match name {
        "Wood only" => resp.on_hover_text("Hide foliage to see the branch structure."),
        "Fixed scale" => {
            resp.on_hover_text("Keep one scale while changing the year for this species.")
        }
        "Blind review" => resp.on_hover_text(
            "Hide names and browse in a different order. Press Space to reveal each answer.",
        ),
        _ => resp,
    };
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
    resp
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
        let toggle_blind = button(ui, rect(255., 15., 131., 36.), "Blind review", study.blind);
        if toggle_blind {
            study.blind = !study.blind;
            study.mode = Default::default();
            study.portrait = None;
            study.reveal = false;
        }
        let Some(index) = self.catalog.plants.iter().position(|s| s.id == study.id) else {
            return;
        };
        let count = self.catalog.plants.len();
        let prev =
            button(ui, rect(w - 390., 15., 101., 36.), "Previous", false) || key(Key::ArrowLeft);
        let next = button(ui, rect(w - 280., 15., 101., 36.), "Next", false)
            || key(Key::ArrowRight)
            || (toggle_blind && study.blind);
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
            study.browse(&self.catalog.plants[idx].id);
        }
        let split = (w * 0.56).min(w - 445.);
        let x = split + 30.;
        let width = w - x - 30.;
        let radius = (width * 0.229).min((h - 520.).max(106.) * 0.5);
        let top = 238. + 2. * radius;
        let base = h - 106.;
        let mut season = self.season;
        let mut year = self.year;
        if !study.blind {
            for (j, option) in Season::ALL.into_iter().enumerate() {
                let response = control(
                    ui,
                    rect(x + j as f32 * width * 0.25, h - 61., width * 0.25 - 4., 38.),
                    &format!("{option:?}"),
                    self.season == option,
                );
                if self.preview.hovering(&response) {
                    season = option;
                }
                if response.clicked() {
                    self.season = option;
                    season = option;
                    self.dirty = true;
                    ui.ctx().request_repaint();
                }
            }
            let time = ui
                .interact(
                    rect(x - 8., base - 61., width + 16., 86.),
                    ui.scope_id().with("growth-year"),
                    Sense::click_and_drag(),
                )
                .on_hover_cursor(CursorIcon::PointingHand);
            if let Some(pt) = time.interact_pointer_pos().or_else(|| time.hover_pos()) {
                let t = ((pt.x - x) / width * LAST_YEAR as f32).clamp(0., LAST_YEAR as f32);
                year = if time.dragged() {
                    (t * 10.).round() * 0.1
                } else {
                    t.round()
                };
                if time.clicked() || time.dragged() {
                    self.set_year(year);
                }
            }
        }
        let s = &self.catalog.plants[idx];
        let stage = rect(0., 66., split, h - 66.);
        let woody = s.group == Group::Tree
            && !matches!(
                s.form,
                crate::catalog::Form::Whorled | crate::catalog::Form::Palm
            );
        if !woody {
            study.mode.wood_only = false;
        }
        p.rect_filled(stage, 0, Color32::from_rgb(240, 244, 235));
        let mut mode = study.mode;
        if !study.blind {
            if woody {
                let wood = control(
                    ui,
                    rect(18., h - 47., 102., 33.),
                    "Wood only",
                    study.mode.wood_only,
                );
                mode.wood_only = self.preview.toggle(&wood, &mut study.mode.wood_only);
            }
            let scale = control(
                ui,
                rect(split - 128., h - 47., 110., 33.),
                "Fixed scale",
                study.mode.fixed,
            );
            mode.fixed = self.preview.toggle(&scale, &mut study.mode.fixed);
        }
        let input = ui
            .interact(
                stage.shrink2(vec2(0., 52.)),
                ui.scope_id().with("turn"),
                Sense::drag(),
            )
            .on_hover_cursor(CursorIcon::Grab);
        if input.dragged() {
            study.yaw += input.drag_delta().x * 0.012;
        }
        let size = (stage.height() - 106.).min(stage.width() - 45.);
        let at = stage.center() + vec2(0., 6.);
        p.add(Shape::ellipse_filled(
            at + vec2(0., size * 0.46),
            vec2(size * 0.28, size * 0.034)
                * if mode.fixed {
                    (s.size(year).1 / s.spread_m[LAST_YEAR]).min(1.)
                } else {
                    1.
                },
            Color32::from_black_alpha(20),
        ));
        let portrait_key = PortraitKey {
            season,
            year,
            yaw: study.yaw,
            wood_only: mode.wood_only,
            fixed: mode.fixed,
        };
        if study
            .portrait
            .as_ref()
            .is_none_or(|(prior, _)| *prior != portrait_key)
        {
            let img =
                mesh::study_image::<960>(Some(s), season, year, study.yaw, study.seed(), mode);
            study.portrait = Some((
                portrait_key,
                ui.ctx().load_texture("study", img, TextureOptions::LINEAR),
            ));
        }
        p.image(
            study.portrait.as_ref().unwrap().1.id(),
            Rect::from_center_size(at, Vec2::splat(size)),
            rect(0., 0., 1., 1.),
            WHITE,
        );
        center(
            p,
            stage.center_top() + vec2(0., 33.),
            if year != self.year
                || season != self.season
                || mode.fixed != study.mode.fixed
                || mode.wood_only != study.mode.wood_only
            {
                format!("Preview   ·   Year {year:.1}   ·   {season:?}")
            } else {
                format!("Year {year:.1}    ·    {season:?}")
            },
            15.,
            GREEN,
            true,
        );
        center(
            p,
            stage.center_bottom() - vec2(0., 27.),
            if study.blind {
                "Drag to turn      ·      Left / Right to browse"
            } else {
                "Drag to turn   ·   ←  →  Browse"
            },
            14.,
            MUTED,
            true,
        );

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
        let mut title_width = width;
        if named
            && !s.habitat.is_empty()
            && let Some(url) = &s.habitat_url
        {
            title_width -= 141.;
            let link = control(
                ui,
                rect(x + width - 129., 96., 129., 32.),
                "Habitat source ↗",
                false,
            )
            .on_hover_ui(|ui| {
                ui.label(&s.habitat);
                ui.label(
                    "One example from the species’ range. Open the reference in your browser.",
                );
                ui.weak(url);
            });
            if link.clicked() {
                ui.ctx().open_url(OpenUrl::new_tab(url));
            }
        }
        compare::fit_left(p, pos2(x, 111.), title_width, title, 28., INK, true);
        compare::fit_left(p, pos2(x, 146.), width, sub, 15., MUTED, false);
        if named && !s.habitat.is_empty() {
            compare::fit_left(p, pos2(x, 168.), width, &s.habitat, 13., GREEN, false);
            ui.interact(
                rect(x, 156., width, 24.),
                ui.scope_id().with("habitat"),
                Sense::hover(),
            )
            .on_hover_text(&s.habitat);
        }
        let fruit = s.fruit_in(season);
        let has_detail = fruit.is_some() || (s.petals.is_some() && s.flower_color().is_some());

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
                } else if s.form == crate::catalog::Form::Palm {
                    "Pinnate frond".into()
                } else if s.form == crate::catalog::Form::Fern {
                    format!("{} frond", compare::frond_label(s.frond))
                } else if let Some(ribs) = s.ribs {
                    format!("{ribs} ribs")
                } else if s.bipinnate {
                    "Bipinnate leaves".into()
                } else {
                    format!("{:?} leaves", s.phyllotaxis)
                }
            } else {
                "Shoot study".into()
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
                    "Fruit reference"
                } else {
                    "Flower reference"
                },
                14.,
                MUTED,
                true,
            );
        }

        p.line_segment([pos2(x, top), pos2(x + width, top)], Stroke::new(1., LINE));
        if named {
            compare::fit_left(p, pos2(x, top + 24.), width, &s.signature, 14.4, INK, true);
            let (height, d) = s.size(year);
            compare::fit_left(
                p,
                pos2(x, top + 54.),
                width,
                &format!(
                    "{} {height:.2} m tall   ×   {d:.2} m wide     ·     {}",
                    if s.group == Group::Flower {
                        "Peak"
                    } else {
                        "Est."
                    },
                    s.status(season, year)
                ),
                14.,
                GREEN,
                true,
            );
            let source = s
                .growth_source
                .as_deref()
                .unwrap_or("Illustrative size curve. Field measurements are missing.");
            ui.interact(
                rect(x, top + 38., width, 32.),
                ui.scope_id().with("growth-source"),
                Sense::hover(),
            )
            .on_hover_text(source);
            if top + 240. <= h {
                let max = s
                    .height_m
                    .iter()
                    .copied()
                    .chain(s.observations.iter().map(|p| p.height_m))
                    .fold(0., f32::max);
                let graph = |yr: f32| {
                    pos2(
                        x + width * yr / LAST_YEAR as f32,
                        base - 48. * s.size(yr).0 / max,
                    )
                };
                left(
                    p,
                    pos2(x, base - 73.),
                    if study.blind {
                        "Estimated height"
                    } else {
                        s.projection_label(year).unwrap_or("Drag to set year")
                    },
                    13.,
                    MUTED,
                    true,
                );
                label(
                    p,
                    pos2(x + width, base - 73.),
                    if year >= 1. {
                        let delta = 100. * (height - s.size(year - 1.).0);
                        if delta.abs() < 0.05 {
                            "No height change".to_owned()
                        } else if delta.abs() < 1. {
                            format!("{delta:+.1} cm in the last year")
                        } else {
                            format!("{delta:+.0} cm in the last year")
                        }
                    } else {
                        format!("{:.2} m at year 20", s.height_m[LAST_YEAR])
                    },
                    13.,
                    GREEN,
                    true,
                    Align2::RIGHT_CENTER,
                );
                let hovered_year = ui
                    .input(|i| i.pointer.hover_pos())
                    .filter(|&pos| {
                        !study.blind && rect(x - 8., base - 61., width + 16., 86.).contains(pos)
                    })
                    .map(|pos| {
                        ((pos.x - x) / width * LAST_YEAR as f32)
                            .round()
                            .clamp(0., LAST_YEAR as f32) as usize
                    });
                let observation =
                    hovered_year.and_then(|yr| s.observations.iter().find(|p| p.year == yr));
                // Use the axis label row for the selected year when a field
                // observation needs a second line. Font widths vary by OS.
                let mut curve = Vec::new();
                for j in 0..=LAST_YEAR {
                    let pt = graph(j as f32);
                    p.line_segment([pt, pos2(pt.x, base)], Stroke::new(1.4, LINE));
                    if observation.is_none() && (j % 2 == 0 || width >= 560.) {
                        center(p, pos2(pt.x, base + 14.), j, 12., MUTED, false);
                    }
                    curve.push(pt);
                }
                p.add(Shape::line(curve, Stroke::new(2., GREEN)));
                p.circle_filled(graph(year), 4., GREEN);
                let field = Color32::from_rgb(181, 104, 34);
                if !s.observations.is_empty() && !study.blind {
                    p.circle_filled(pos2(x + width * 0.49 - 34., base - 73.), 3.5, field);
                    left(
                        p,
                        pos2(x + width * 0.49 - 25., base - 73.),
                        "Field",
                        13.,
                        field,
                        true,
                    );
                    for obs in &s.observations {
                        let pt = pos2(graph(obs.year as f32).x, base - 48. * obs.height_m / max);
                        p.circle_stroke(pt, 4., Stroke::new(2., WHITE));
                        p.circle_stroke(pt, 3.8, Stroke::new(1.9, field));
                    }
                }
                if let Some(yr) = hovered_year {
                    let model = format!("Year {yr} · Model {:.2} m", s.height_m[yr]);
                    let y = if observation.is_some() {
                        base + 14.
                    } else {
                        base + 33.
                    };
                    compare::fit_left(p, pos2(x, y), width, &model, 12., MUTED, true);
                    if let Some(obs) = observation {
                        let context = if obs.comparison_only {
                            "Other sample"
                        } else {
                            "Field"
                        };
                        let mut note = format!("{context} {:.2} m", obs.height_m);
                        if let Some(mm) = obs.collar_mm {
                            note.push_str(&format!(" · Collar {mm} mm"));
                        }
                        if let Some(pct) = obs.survival_pct {
                            note.push_str(&format!(" · {pct}% survived"));
                        }
                        compare::fit_left(p, pos2(x, base + 33.), width, &note, 12., MUTED, true);
                    }
                }
            }
            let roomy = top + 316. < h;
            let detail_y = top + if roomy { 111. } else { 80. };
            if let Some(l) = s.growth.leaf_length_cm {
                let dimensions = if let Some(w) = s.growth.leaf_width_cm {
                    format!("{l} × {w} cm")
                } else {
                    format!("{l} cm long")
                };
                compare::fit_left(
                    p,
                    pos2(x, detail_y),
                    width - 122.,
                    &format!(
                        "{}   ·   {dimensions}",
                        if s.form == crate::catalog::Form::Palm {
                            "Juvenile blade"
                        } else if s.form == crate::catalog::Form::Fern {
                            "Frond"
                        } else {
                            "Reference leaf"
                        }
                    ),
                    13.,
                    MUTED,
                    false,
                );
            }
            label(
                p,
                pos2(x + width, detail_y),
                if s.growth_source.is_some() {
                    "Growth source"
                } else {
                    "Design estimate"
                },
                13.,
                GREEN,
                true,
                Align2::RIGHT_CENTER,
            );
            ui.interact(
                rect(x + width - 128., detail_y - 10., 128., 20.),
                ui.scope_id().with("growth-info"),
                Sense::hover(),
            )
            .on_hover_cursor(CursorIcon::Help)
            .on_hover_text(source);
            if roomy {
                left(
                    p,
                    pos2(x, top + 84.),
                    if let Some(first) = if fruit.is_some() {
                        s.first_fruit_year.or(s.first_bloom_year)
                    } else {
                        s.first_bloom_year
                    } {
                        format!(
                            "{} shown from year {first} · estimated",
                            if fruit.is_some() { "Fruit" } else { "Bloom" }
                        )
                    } else if s.group == Group::Tree && has_detail {
                        "Seasonal illustration · maturity unknown".to_owned()
                    } else {
                        "Detail studies show reference traits year-round.".to_owned()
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
        }
        self.study = Some(study);
    }
}

#[test]
fn browsing_restores_the_original_specimen_and_keeps_view_settings() {
    let mut study = Study::new("quillay", 529);
    study.mode.fixed = true;
    study.yaw = 0.63;
    study.reveal = true;
    study.browse("arrayan");
    assert_eq!(study.seed(), 87);
    assert!(!study.reveal);
    study.browse("quillay");
    assert_eq!(study.seed(), 529);
    assert_eq!(study.yaw, 0.63);
    assert!(study.mode.fixed);
}

#[test]
fn field_context_fits_the_small_study_panel_and_stays_hidden_in_blind_review() {
    let ctx = Context::default();
    let mut gui = Gui::new(&ctx, None);
    let mut study = Study::new("quillay", 87);
    let (w, h) = (970., 640.);
    let x = w - 445. + 30. + 385. * 4. / LAST_YEAR as f32;
    for blind in [false, true] {
        study.blind = blind;
        gui.study = Some(study);
        let input = RawInput {
            screen_rect: Some(rect(0., 0., w, h)),
            events: vec![Event::PointerMoved(pos2(x, h - 120.))],
            ..Default::default()
        };
        let mut output = ctx.run_ui(input, |ui| gui.field_guide(ui));
        output.textures_delta.clear();
        let mut model = false;
        let mut found = false;
        for item in output.shapes {
            if let Shape::Text(line) = &item.shape
                && line.galley.text().starts_with("Year 4 · Model")
            {
                model = true;
            }
            if let Shape::Text(line) = item.shape
                && line.galley.text().contains("survived")
            {
                assert!(line.galley.text().contains("Other sample"));
                assert!(line.pos.x + line.galley.size().x <= item.clip_rect.right());
                found = true;
            }
        }
        assert_eq!(model, !blind);
        assert_eq!(found, !blind);
        study = gui.study.take().unwrap();
    }
}

#[test]
fn study_shows_the_model_readout_even_without_field_observations() {
    let ctx = Context::default();
    let mut gui = Gui::new(&ctx, None);
    let species = gui
        .catalog
        .plants
        .iter_mut()
        .max_by_key(|s| s.signature.len())
        .unwrap();
    species.observations.clear();
    gui.study = Some(Study::new(&species.id, 87));
    for (w, h) in [(970., 640.), (1920., 1080.)] {
        let chart_midpoint = w - (w - (w * 0.56_f32).min(w - 445.)) * 0.5;
        let input = RawInput {
            screen_rect: Some(rect(0., 0., w, h)),
            events: vec![Event::PointerMoved(pos2(chart_midpoint, h - 120.))],
            ..Default::default()
        };
        let mut output = ctx.run_ui(input, |ui| gui.field_guide(ui));
        output.textures_delta.clear();
        assert!(
            output
                .shapes
                .iter()
                .any(|s| matches!(&s.shape, Shape::Text(line)
            if line.galley.text().starts_with("Year 10 ") && line.galley.text().contains("Model")))
        );
    }
}
