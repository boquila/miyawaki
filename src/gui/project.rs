//! Stage site changes until the user applies them. Opening or cancelling a
//! project dialog must never change the park or its undo history.
use super::*;

pub(super) struct Draft {
    pub new: bool,
    pub name: String,
    pub site: Site,
    pub path: bool,
    graphics: graphics::Graphics,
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
            path: park.path,
            graphics: graphics.clone(),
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
        ui.checkbox(
            &mut self.path,
            if self.new {
                "Include a walking path"
            } else {
                "Show paths"
            },
        );
    }
}

impl Gui {
    pub(super) fn open_settings(&mut self) {
        self.project = Some(Draft::from_park(&self.park, false, &self.graphics));
        self.playing = false;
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
        next.name = if draft.name.trim().is_empty() {
            "Untitled park".into()
        } else {
            draft.name.trim().to_owned()
        };
        next.path = draft.path;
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
                self.scale = Default::default();
                self.god = Camera::fit(self.park.site);
                self.person = scenarios::garden_camera(self.park.garden);
                self.planner.fit = self.planner.active;
            }
        }
        Ok(())
    }

    pub(super) fn project_dialog(&mut self, ctx: &Context) {
        let Some(mut draft) = self.project.take() else {
            return;
        };
        let mut accept = false;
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
                ui.set_width(356.);
                ui.spacing_mut().item_spacing.y = 8.;
                let heading = if draft.new {
                    "New park"
                } else {
                    "Park settings"
                };
                let font = FontId::new(21., FontFamily::Name("strong".into()));
                ui.label(RichText::new(heading).font(font));
                ui.add_space(4.);
                let old = (draft.site, draft.path);
                draft.fields(ui);
                if old != (draft.site, draft.path) {
                    draft.error = None;
                }
                if !draft.new {
                    ui.separator();
                    draft.graphics.controls(ui);
                    CollapsingHeader::new("Catalog data")
                        .open(reload.then_some(true))
                        .show(ui, |ui| {
                            ui.small("Edit the JSON files in the data folder.");
                            reload |= ui.button("Reload catalog  (F5)").clicked();
                            if let Some(msg) = &draft.catalog_status {
                                ui.label(msg);
                            }
                        });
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
                    let primary = Button::new(RichText::new(text).color(WHITE).strong())
                        .fill(GREEN)
                        .min_size(vec2(244., 37.));
                    accept = ui.add_enabled(error.is_none(), primary).clicked();
                });
            });
        if reload {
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
