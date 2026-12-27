//! Stage site changes until the user applies them. Opening or cancelling a
//! project dialog must never change the park or its undo history.
use super::*;
use crate::park::GroundCover;

// Only captured at a design boundary. Normal edits never rewind the camera.
pub(super) struct View {
    god: Camera,
    person: Camera,
    focus_metres: Option<f32>,
    walking: bool,
    grid: bool,
    scale: scale::Scale,
    year: f32,
    season: Season,
    daylight: Daylight,
    plan: Option<(Option<Camera>, Option<usize>)>,
    ground: Option<(Option<Camera>, Option<usize>)>,
}

impl View {
    pub fn capture(g: &Gui) -> Self {
        Self {
            god: g.god,
            person: g.person,
            focus_metres: g.focus_metres,
            walking: g.walking,
            grid: g.grid,
            scale: g.scale,
            year: g.year,
            season: g.season,
            daylight: g.daylight,
            ground: g
                .ground
                .active
                .then_some((g.ground.previous, g.ground.selected)),
            plan: g
                .planner
                .active
                .then_some((g.planner.previous_view, g.planner.selected)),
        }
    }

    pub fn restore(self, g: &mut Gui) {
        g.change_view(false);
        g.god = self.god;
        g.person = self.person;
        g.focus_metres = self.focus_metres;
        g.walking = self.walking;
        g.grid = self.grid;
        g.scale = self.scale;
        g.year = self.year;
        g.season = self.season;
        g.daylight = self.daylight;
        g.playing = false;
        g.care.remember(None);
        g.apply_care();
        if let Some((previous, selected)) = self.ground {
            g.open_ground();
            g.ground.previous = previous;
            g.ground.selected = selected;
            g.planner.fit = false;
        }
        if let Some((previous, selected)) = self.plan {
            g.open_planner();
            g.planner.previous_view = previous;
            g.planner.fit = false;
            g.choose_patch(selected);
        }
    }
}

pub(super) struct Draft {
    pub new: bool,
    pub name: String,
    pub site: Site,
    pub path: bool,
    pub ground_cover: GroundCover,
    graphics: graphics::Graphics,
    graphics_tab: bool,
    error: Option<String>,
    catalog_status: Option<String>,
}

impl Draft {
    fn from_park(park: &Park, new: bool, graphics: &graphics::Graphics) -> Self {
        Self {
            new,
            name: if new {
                String::new()
            } else {
                park.name.clone()
            },
            site: park.site,
            path: false,
            ground_cover: park.ground_cover,
            graphics: graphics.clone(),
            graphics_tab: false,
            error: None,
            catalog_status: None,
        }
    }

    fn fields(&mut self, ui: &mut Ui) {
        ui.spacing_mut().interact_size.y = 31.;
        ui.strong("Park name");
        let name = ui.add(
            TextEdit::singleline(&mut self.name)
                .hint_text("Untitled park")
                .background_color(PALE)
                .desired_width(f32::INFINITY)
                .margin(vec2(9., 6.)),
        );
        ui.painter().rect_stroke(
            name.rect,
            6,
            Stroke::new(1., if name.has_focus() { GREEN } else { LINE }),
            StrokeKind::Inside,
        );
        ui.add_space(6.);
        ui.horizontal(|ui| {
            ui.strong("Site size");
            let area = self.site.area();
            let text = if area >= 10_000. {
                format!("{:.2} ha", area / 10_000.)
            } else {
                format!("{area:.1} m²")
            };
            ui.label(RichText::new(text).color(GREEN));
        });
        ui.horizontal(|ui| {
            for (dimension, label, min) in [
                (&mut self.site.width, "Width", 24.),
                (&mut self.site.depth, "Depth", 18.),
            ] {
                ui.label(label);
                ui.add_sized(
                    [100., 32.],
                    DragValue::new(dimension)
                        .range(min..=1000.)
                        .max_decimals(2)
                        .suffix(" m"),
                );
            }
        });
        ui.horizontal(|ui| {
            for (site, name) in [
                (Site::default(), "24 × 18 m"),
                (Site::LARGE, "500 × 400 m  ·  20 ha"),
            ] {
                let active = self.site == site;
                let pill = Button::new(RichText::new(name).color(if active { GREEN } else { INK }))
                    .fill(if active { TINT } else { PALE })
                    .stroke(Stroke::new(1., if active { GREEN } else { LINE }))
                    .corner_radius(6);
                if ui.add_sized([174., 32.], pill).clicked() {
                    self.site = site;
                }
            }
        });
        ui.horizontal(|ui| {
            if self.new {
                ui.checkbox(&mut self.path, "Walking path");
                ui.add_space(19.);
            }
            ui.label("Ground cover");
            ComboBox::from_id_salt("ground_cover")
                .width(115.)
                .selected_text(self.ground_cover.label())
                .show_ui(ui, |ui| {
                    for cover in [GroundCover::Meadow, GroundCover::Woodland, GroundCover::Dry] {
                        ui.selectable_value(&mut self.ground_cover, cover, cover.label());
                    }
                })
                .response
                .on_hover_text("Changes the scenery. Growth and water use stay the same.");
        });
    }
}

impl Gui {
    pub(super) fn open_settings(&mut self) {
        self.project = Some(Draft::from_park(&self.park, false, &self.graphics));
        self.playing = false;
    }

    pub(super) fn open_graphics(&mut self) {
        self.open_settings();
        self.project.as_mut().unwrap().graphics_tab = true;
    }

    pub(super) fn new_park(&mut self) {
        self.project = Some(Draft::from_park(&Park::empty(), true, &self.graphics));
        self.gallery = false;
        self.playing = false;
    }

    fn apply_project(&mut self, draft: &Draft) -> Result<(), String> {
        let mut next = if draft.new {
            Park::empty()
        } else {
            self.park.clone()
        };
        next.site = draft.site;
        next.ground_cover = draft.ground_cover;
        next.name = if draft.name.trim().is_empty() {
            "Untitled park".into()
        } else {
            draft.name.trim().to_owned()
        };
        if draft.new && draft.path {
            next.surfaces = vec![crate::terrain::presets::walking_path(next.site)];
        }
        next.validate(&self.catalog)?;
        self.graphics = draft.graphics.clone();
        if draft.new {
            self.replace(next);
            self.set_year(0.);
            self.season = Season::Spring;
            self.search.clear();
            self.tab = Some(Group::Tree);
            self.grid = false;
            if self.park.site.area() >= 10_000. {
                self.open_planner();
            }
        } else if next != self.park {
            let resized = next.site != self.park.site;
            self.edit();
            self.park = next;
            self.clear_stem();
            if resized {
                self.planner.previous_view = None;
                if self.ground.active {
                    self.ground.previous = Some(Camera::fit(self.park.site));
                }
                self.scale = Default::default();
                self.god = Camera::fit(self.park.site);
                self.person = Camera::walker();
                self.planner.fit = self.planner.active || self.ground.active;
            }
        }
        Ok(())
    }

    pub(super) fn project_dialog(&mut self, ctx: &Context) {
        let Some(mut draft) = self.project.take() else {
            return;
        };
        let mut accept = false;
        let mut recovered = None;
        let mut cancel = false;
        let mut reload = !draft.new && ctx.input(|i| i.key_pressed(Key::F5));
        let id = Id::unique(("project_dialog", draft.new));
        let modal = Modal::new(id)
            .area(Modal::default_area(id).fade_in(false))
            .frame(
                Frame::window(&ctx.style_of(Theme::Light))
                    .inner_margin(22.)
                    .corner_radius(15),
            )
            .backdrop_color(Color32::from_rgba_unmultiplied(13, 36, 31, 95))
            .show(ctx, |ui| {
                ui.set_width(if draft.graphics_tab { 502. } else { 356. });
                ui.spacing_mut().item_spacing.y = 8.;
                let font = FontId::new(21., FontFamily::Name("strong".into()));
                if draft.new {
                    ui.label(RichText::new("New park").font(font));
                } else {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(if draft.graphics_tab {
                                "Graphics"
                            } else {
                                "Park settings"
                            })
                            .font(font),
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let label = if draft.graphics_tab {
                                "Park settings"
                            } else {
                                "Graphics   F8"
                            };
                            if ui
                                .add_sized(
                                    [124., 30.],
                                    Button::new(RichText::new(label).color(GREEN).strong())
                                        .fill(TINT),
                                )
                                .clicked()
                            {
                                draft.graphics_tab = !draft.graphics_tab;
                                ui.ctx().request_discard("graphics panel changed");
                            }
                        });
                    });
                }
                ui.add_space(4.);
                if draft.graphics_tab {
                    draft.graphics.controls(ui);
                } else {
                    let old = (draft.site, draft.path);
                    draft.fields(ui);
                    if old != (draft.site, draft.path) {
                        draft.error = None;
                    }
                }
                if !draft.new && !draft.graphics_tab {
                    ui.separator();
                    recovered = self
                        .recovery
                        .options(ui, &self.catalog, &mut draft.catalog_status);
                    CollapsingHeader::new("Catalog data")
                        .open(reload.then_some(true))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                if ui.button("Review a plant").clicked()
                                    && let Some(folder) = rfd::FileDialog::new()
                                        .set_title("Choose one species folder")
                                        .set_directory(crate::catalog::plant_directory())
                                        .pick_folder()
                                {
                                    match review::Review::open(folder) {
                                        Ok(review) => self.review = Some(review),
                                        Err(e) => draft.catalog_status = Some(e),
                                    }
                                }
                                reload |= ui.button("Reload catalog  (F5)").clicked();
                            });
                        });
                    if let Some(msg) = &draft.catalog_status {
                        ui.label(msg);
                    }
                }
                let error = draft.site.check().err().or_else(|| draft.error.clone());
                if let Some(msg) = &error {
                    ui.colored_label(Color32::DARK_RED, msg);
                } else if draft.new {
                    let hint = if draft.site.area() >= 10_000. {
                        "Start in Patch planner at year 0. Undo restores the previous park."
                    } else {
                        "Start with a blank site at year 0. Undo restores the previous park."
                    };
                    ui.label(RichText::new(hint).size(13.).color(MUTED));
                }
                ui.add_space(6.);
                ui.horizontal(|ui| {
                    cancel = ui.add_sized([104., 37.], Button::new("Cancel")).clicked();
                    let text = if draft.new {
                        "Create park"
                    } else {
                        "Apply changes"
                    };
                    let primary_width = ui.available_width();
                    let primary = Button::new(RichText::new(text).color(WHITE).strong())
                        .fill(GREEN)
                        .min_size(vec2(primary_width, 37.));
                    accept = ui.add_enabled(error.is_none(), primary).clicked();
                });
            });
        if let Some(design) = recovered {
            self.open_design(design);
        } else if reload {
            draft.graphics_tab = false;
            self.reload(ctx);
            draft.catalog_status = self.message.take().map(|(msg, _)| msg);
            self.project = Some(draft);
        } else if accept {
            if let Err(e) = self.apply_project(&draft) {
                draft.error = Some(e);
                self.project = Some(draft);
            }
        } else if !cancel && !modal.should_close() {
            self.project = Some(draft);
            return;
        }
        ctx.request_repaint();
    }
}

#[test]
fn ground_cover_is_a_staged_visual_edit_with_a_legacy_default() {
    let mut t = super::tests::Harness::new();
    t.gui.scenario(scenarios::Example::Lagoon).unwrap();
    t.frame(vec![]);
    let original = t.gui.park.clone();
    let legacy = serde_json::to_string(&original).unwrap();
    assert!(!legacy.contains("ground_cover"));
    assert_eq!(serde_json::from_str::<Park>(&legacy).unwrap(), original);

    t.gui.open_settings();
    let mut draft = t.gui.project.take().unwrap();
    assert_eq!(draft.ground_cover, GroundCover::Meadow);
    draft.ground_cover = GroundCover::Dry;
    assert_eq!(t.gui.park, original);
    t.gui.apply_project(&draft).unwrap();
    t.frame(vec![]);
    let changed = Park {
        ground_cover: GroundCover::Dry,
        ..original.clone()
    };
    assert_eq!(t.gui.park, changed);
    assert_eq!(t.gui.scene.ground_cover, GroundCover::Dry);
    let saved = serde_json::to_string(&changed).unwrap();
    assert_eq!(serde_json::from_str::<Park>(&saved).unwrap(), changed);
    t.gui.step(false);
    t.frame(vec![]);
    assert_eq!(t.gui.park, original);
    assert_eq!(t.gui.scene.ground_cover, GroundCover::Meadow);
    t.gui.step(true);
    assert_eq!(t.gui.park, changed);
}
