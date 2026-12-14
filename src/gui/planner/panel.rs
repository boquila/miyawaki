use super::*;

fn action(ui: &Ui, r: Rect, name: &str, primary: bool) -> bool {
    let response = hit(ui, r, name);
    if name == "Draw patch" {
        response
            .clone()
            .on_hover_text("Start a new patch. You can change its template before drawing.");
    }
    if name == "Fill site" {
        response.clone().on_hover_text("Add a patch over the entire site. It replaces earlier patches everywhere, leaving manual items in place. Undo restores the previous planting.");
    }
    let fill = match (primary, response.hovered()) {
        (true, true) => INK,
        (true, false) => GREEN,
        (false, true) => LINE,
        _ => TINT,
    };
    ui.painter().rect_filled(r, 8, fill);
    center(
        ui.painter(),
        r.center() - vec2(0., 1.),
        name,
        13.3,
        if primary { WHITE } else { GREEN },
        true,
    );
    response.clicked()
}
fn control(ui: &mut Ui, r: Rect, id: &str) -> Ui {
    let mut row = ui.new_child(
        UiBuilder::new()
            .id_salt(id)
            .max_rect(r)
            .layout(Layout::left_to_right(Align::Center)),
    );
    row.spacing_mut().interact_size.y = r.height();
    row.style_mut().visuals.widgets.inactive.bg_fill = PALE;
    row.style_mut().visuals.widgets.inactive.weak_bg_fill = PALE;
    row.style_mut().visuals.widgets.hovered.weak_bg_fill = TINT;
    row.style_mut().visuals.widgets.inactive.bg_stroke = Stroke::new(1., LINE);
    row
}
impl Gui {
    pub(in crate::gui) fn site_controls(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.label("Width");
            ui.add(
                DragValue::new(&mut self.dimensions.width)
                    .range(24.0..=1000.)
                    .suffix(" m"),
            );
            ui.label("Depth");
            ui.add(
                DragValue::new(&mut self.dimensions.depth)
                    .range(18.0..=1000.)
                    .suffix(" m"),
            );
            ui.label(surface(self.dimensions.area()));
        });
        ui.horizontal(|ui| {
            if ui.button("24 × 18 m").clicked() {
                self.dimensions = Site::default();
            }
            if ui.button("20 ha").clicked() {
                self.dimensions = Site::LARGE;
            }
            if ui
                .add_enabled(
                    self.park.site != self.dimensions,
                    Button::new("Resize site"),
                )
                .clicked()
            {
                let mut p = self.park.clone();
                p.site = self.dimensions;
                match p.validate(&self.catalog) {
                    Ok(()) => self.replace(p),
                    Err(e) => self.notify(ui.ctx(), e),
                }
            }
        });
        if let Err(e) = self.dimensions.check() {
            ui.colored_label(Color32::DARK_RED, e);
        }
        if ui.button("Try a 20 ha design with five patches").clicked() {
            self.try_example(ui.ctx());
        }
    }
    fn try_example(&mut self, ctx: &Context) {
        let p = match example() {
            Ok(p) => p,
            Err(e) => {
                self.notify(ctx, e);
                return;
            }
        };
        if let Err(e) = p.validate(&self.catalog) {
            self.notify(ctx, e);
            return;
        }
        self.replace(p);
        self.set_year(6.);
        self.open_planner();
        self.choose_patch(Some(0));
        ctx.request_repaint();
    }
    fn csv(&mut self, ctx: &Context, positions: bool) {
        let name = if positions { "positions" } else { "quantities" };
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("Planting CSV", &["csv"])
            .set_file_name(format!("{} - {name}.csv", self.park.name))
            .save_file()
        {
            let result = std::fs::File::create(path).and_then(|f| {
                self.plan.csv(
                    &self.park,
                    &self.catalog,
                    std::io::BufWriter::new(f),
                    positions,
                )
            });
            self.notify(
                ctx,
                result.map_or_else(|e| e.to_string(), |_| format!("Plant {name} exported")),
            );
        }
    }
    pub(in crate::gui) fn planner_panel(&mut self, ui: &mut Ui, r: Rect) {
        self.plan.sync(&self.park, &self.catalog);
        let p = ui.painter().clone();
        let x = r.left() + 17.;
        let y = r.top();
        let w = r.width() - 34.;
        let ctx = ui.ctx().clone();
        let view = rect(
            r.right(),
            66.,
            ui.max_rect().right() - r.right(),
            r.height() - 96.,
        );
        p.line_segment([r.right_top(), r.right_bottom()], Stroke::new(1., LINE));
        left(&p, pos2(x, y + 29.), "Patch planner", 20., INK, true);
        if tool(
            ui,
            rect(x + w - 30., y + 14., 30., 30.),
            Icon::Close,
            "Return to asset library",
            false,
        ) {
            self.planner.close();
            self.fit_view(view);
            return;
        }
        let site = self.park.site;
        let dims = format!("{} × {} m", site.width, site.depth);
        if action(ui, rect(x, y + 52., w * 0.5 - 3., 32.), &dims, false) {
            self.dimensions = site;
            self.settings = true;
        }
        if action(
            ui,
            rect(x + w * 0.5 + 3., y + 52., w * 0.5 - 3., 32.),
            "20 ha example",
            false,
        ) {
            self.try_example(&ctx);
            self.fit_view(view);
            return;
        }
        let mut selected = self.planner.selected;
        let label = |i: usize| format!("{:02}   {}", i + 1, self.park.patches[i].recipe.name);
        let mut row = control(ui, rect(x, y + 94., w, 32.), "layers");
        ComboBox::from_id_salt("patches")
            .width(w - 78.)
            .selected_text(
                selected
                    .map(label)
                    .unwrap_or_else(|| "New patch".to_owned()),
            )
            .show_ui(&mut row, |ui| {
                ui.selectable_value(&mut selected, None, "New patch");
                for i in (0..self.park.patches.len()).rev() {
                    ui.selectable_value(&mut selected, Some(i), label(i));
                }
            });
        if selected != self.planner.selected {
            self.choose_patch(selected);
        }
        if tool(
            ui,
            rect(x + w - 73., y + 94., 32., 32.),
            Icon::Fit,
            "North-up plan",
            false,
        ) {
            self.fit_view(view);
        }
        if selected.is_some()
            && tool(
                ui,
                rect(x + w - 34., y + 94., 32., 32.),
                Icon::Trash,
                "Remove patch",
                false,
            )
        {
            self.remove_patch();
            return;
        }
        if selected.is_none()
            && tool(
                ui,
                rect(x + w - 34., y + 94., 32., 32.),
                Icon::Plus,
                "Fit site and start drawing",
                false,
            )
        {
            self.fit_view(view);
            self.planner.drawing = true;
        }
        if let Some(i) = selected {
            let n: usize = self.plan.counts[i].iter().sum();
            ui.interact(
                rect(x, y + 128., w - 72., 32.),
                ui.scope_id().with("net"),
                Sense::hover(),
            )
            .on_hover_text(
                "Area includes overlaps. Count excludes the path and all later patch boundaries.",
            );
            left(
                &p,
                pos2(x, y + 145.),
                format!(
                    "{}   ·   {} plants",
                    surface(area(&self.park.patches[i].points)),
                    quantity(n)
                ),
                13.,
                GREEN,
                true,
            );
            if action(ui, rect(x + w - 68., y + 132., 68., 27.), "Remix", false) {
                let mut patch = self.park.patches[i].clone();
                patch.seed = patch.seed.wrapping_add(568093);
                patch.swaps.clear();
                self.commit_patch(&ctx, patch, Some(i));
            }
        } else {
            left(
                &p,
                pos2(x, y + 145.),
                "Choose a mix, then draw on the site.",
                13.,
                MUTED,
                false,
            );
        }
        p.line_segment(
            [pos2(x, y + 166.), pos2(x + w, y + 166.)],
            Stroke::new(1., LINE),
        );
        left(
            &p,
            pos2(x, y + 185.),
            if selected.is_some() {
                "Edit this patch"
            } else {
                "Planting template"
            },
            14.,
            INK,
            true,
        );
        if action(ui, rect(x + w - 76., y + 171., 76., 27.), "Save mix", false) {
            self.planner.naming = Some(format!("Mix {}", self.planner.custom.len() + 1));
        }
        let mut recipe = self.planner.recipe.clone();
        let original = recipe.clone();
        let mut row = control(ui, rect(x, y + 203., w, 31.), "template");
        ComboBox::from_id_salt("recipe")
            .width(w)
            .selected_text(
                if self
                    .planner
                    .templates
                    .iter()
                    .chain(&self.planner.custom)
                    .any(|t| t == &recipe)
                {
                    recipe.name.clone()
                } else {
                    format!("{}  ·  edited", recipe.name)
                },
            )
            .show_ui(&mut row, |ui| {
                for t in self.planner.templates.iter().chain(&self.planner.custom) {
                    if ui.selectable_label(t == &recipe, &t.name).clicked() {
                        recipe = t.clone();
                    }
                }
            });
        if let Some(name) = &mut self.planner.naming {
            let mut save = false;
            let mut cancel = false;
            Window::new("Save planting template")
                .collapsible(false)
                .resizable(false)
                .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
                .show(&ctx, |ui| {
                    ui.label("Name for reuse in other designs");
                    ui.text_edit_singleline(name);
                    ui.horizontal(|ui| {
                        let unique = !name.trim().is_empty()
                            && !self
                                .planner
                                .templates
                                .iter()
                                .chain(&self.planner.custom)
                                .any(|t| t.name == name.trim());
                        save = ui
                            .add_enabled(unique, Button::new("Save template"))
                            .clicked();
                        cancel = ui.button("Cancel").clicked();
                        if !unique {
                            ui.label("Choose a unique name.");
                        }
                    });
                });
            if save {
                let mut t = recipe.clone();
                t.name = name.trim().to_owned();
                recipe = t.clone();
                self.planner.custom.push(t);
                self.planner.naming = None;
            }
            if cancel {
                self.planner.naming = None;
            }
        }
        let mut row = control(ui, rect(x, y + 244., w, 28.), "rules");
        left(&p, pos2(x, y + 258.), "Plants / m²", 12.5, MUTED, true);
        row.add_space(71.);
        row.add(
            DragValue::new(&mut recipe.density)
                .speed(0.01)
                .range(0.0..=4.0)
                .max_decimals(4)
                .min_decimals(2),
        )
        .on_hover_text("Drag or click to type. Zero clears earlier patches.");
        left(&p, pos2(x + w - 114., y + 258.), "Clump", 12.5, MUTED, true);
        let mut row = control(ui, rect(x + w - 63., y + 244., 63., 28.), "clusters");
        row.add(
            DragValue::new(&mut recipe.cluster_m)
                .speed(0.1)
                .range(0.0..=30.0)
                .suffix(" m"),
        )
        .on_hover_text(
            "Distance over which nearby plants tend to share a species. Zero mixes freely.",
        );
        let picker = rect(x + w - 94., y + 282., 94., 28.);
        left(
            &p,
            pos2(x, y + 296.),
            format!("Weights  ·  {} species", recipe.mix.len()),
            14.,
            INK,
            true,
        );
        let mut row = control(ui, picker, "species");
        ComboBox::from_id_salt("add")
            .width(94.)
            .selected_text("+  Add")
            .show_ui(&mut row, |ui| {
                let mut last = None;
                for s in &self.catalog.plants {
                    if last != Some(s.group) {
                        ui.strong(format!("{:?}", s.group));
                        last = Some(s.group);
                    }
                    let exists = recipe.mix.iter().any(|(id, _)| id == &s.id);
                    if ui
                        .add_enabled(
                            !exists,
                            Button::selectable(
                                exists,
                                format!("{}   ·   {}", s.name, s.scientific),
                            ),
                        )
                        .clicked()
                    {
                        recipe.mix.insert(0, (s.id.clone(), 10));
                        if recipe.density == 0. {
                            recipe.density = 0.1;
                        }
                    }
                }
            });
        let sum = recipe.mix.iter().map(|(_, v)| *v as f32).sum::<f32>();
        let mut start = x;
        for (id, v) in &recipe.mix {
            if let Some(s) = self.catalog.get(id) {
                let [a, b, c] = s.foliage;
                let len = w * (*v as f32) / sum;
                p.rect_filled(
                    rect(start, y + 318., (len - 1.).max(0.), 5.),
                    1,
                    Color32::from_rgb(a, b, c),
                );
                start += len;
            }
        }
        let list = rect(x, y + 331., w, r.height() - 430.);
        let mut child = ui.new_child(UiBuilder::new().max_rect(list));
        child.set_clip_rect(list);
        let mut remove = None;
        if recipe.mix.is_empty() {
            left(
                &p,
                list.left_top() + vec2(0., 16.),
                "Clears existing patch planting.",
                13.,
                MUTED,
                false,
            );
        }
        let multiple = recipe.mix.len() > 1;
        ScrollArea::vertical()
            .id_salt(("mix", selected))
            .scroll_bar_visibility(scroll_area::ScrollBarVisibility::AlwaysVisible)
            .auto_shrink([false, false])
            .show(&mut child, |ui| {
                for (j, (id, weight)) in recipe.mix.iter_mut().enumerate() {
                    let Some(s) = self.catalog.get(id) else {
                        continue;
                    };
                    let (r, _) = ui.allocate_exact_size(vec2(w, 34.), Sense::hover());
                    if !ui.is_rect_visible(r) {
                        continue;
                    }
                    let p = ui.painter().clone();
                    let at = r.left_center();
                    p.image(
                        self.thumbs[id].id(),
                        Rect::from_center_size(at + vec2(15., 0.), Vec2::splat(30.)),
                        rect(0., 0., 1., 1.),
                        WHITE,
                    );
                    let name = p.with_clip_rect(p.clip_rect().intersect(rect(
                        x + 34.,
                        r.top(),
                        w - 138.,
                        34.,
                    )));
                    left(&name, at + vec2(35., -1.), &s.name, 13., INK, true);
                    let count = selected.map(|i| {
                        self.plan.counts[i][self
                            .catalog
                            .plants
                            .iter()
                            .position(|v| v.id == s.id)
                            .unwrap()]
                    });
                    let inspect = ui
                        .interact(
                            rect(x, r.top(), w - 100., 34.),
                            ui.scope_id().with(("species", j)),
                            Sense::click(),
                        )
                        .on_hover_text(format!(
                            "{}  ·  {}\n{}\nClick to study",
                            s.name,
                            s.scientific,
                            count.map_or_else(
                                || s.signature.clone(),
                                |n| format!("{} plants in this patch", quantity(n))
                            )
                        ));
                    if inspect.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                        self.study = Some(study::Study::new(id, 87));
                        self.playing = false;
                    }
                    super::super::style::label(
                        &p,
                        pos2(x + w - 78., at.y),
                        format!("{:.0}%", 100. * (*weight as f32) / sum),
                        12.,
                        MUTED,
                        false,
                        Align2::RIGHT_CENTER,
                    );
                    let mut row = control(ui, rect(x + w - 73., r.top() + 4., 42., 26.), id);
                    row.add(DragValue::new(weight).range(1..=999))
                        .on_hover_text("Relative weight. Drag or click to type.");
                    let cut = rect(x + w - 30., r.top() + 4., 25., 26.);
                    if multiple {
                        let resp = hit(ui, cut, ("delete", j)).on_hover_text("Remove from mix");
                        icon(
                            &p,
                            cut.center(),
                            Icon::Close,
                            if resp.hovered() { GREEN } else { MUTED },
                        );
                        if resp.clicked() {
                            remove = Some(j);
                        }
                    }
                }
            });
        if let Some(j) = remove {
            recipe.mix.remove(j);
        }
        // Keep a drag local until release so one edit takes one undo step.
        if recipe != original || selected.is_some_and(|i| self.park.patches[i].recipe != recipe) {
            if let Err(e) = recipe.validate(&self.catalog) {
                self.notify(&ctx, e);
            } else if ctx.input(|i| i.pointer.primary_down()) || ctx.egui_wants_keyboard_input() {
                self.planner.recipe = recipe;
            } else if let Some(i) = selected {
                let mut patch = self.park.patches[i].clone();
                patch.recipe = recipe;
                self.planner.recipe = self.park.patches[i].recipe.clone();
                self.commit_patch(&ctx, patch, Some(i));
            } else {
                self.planner.recipe = recipe;
            }
        }
        let fy = r.bottom() - 88.;
        p.line_segment(
            [pos2(x, fy - 9.), pos2(x + w, fy - 9.)],
            Stroke::new(1., LINE),
        );
        let draw = self.planner.drawing;
        if action(
            ui,
            rect(x, fy, w * 0.55 - 3., 36.),
            if draw { "Finish shape" } else { "Draw patch" },
            true,
        ) {
            if draw {
                self.add_patch(&ctx, self.planner.points.clone());
            } else {
                self.choose_patch(None);
                self.planner.drawing = true;
            }
        }
        if action(
            ui,
            rect(x + w * 0.55 + 3., fy, w * 0.45 - 3., 36.),
            if draw { "Cancel" } else { "Fill site" },
            false,
        ) {
            if draw {
                self.planner.reset()
            } else {
                self.add_patch(&ctx, site.corners())
            }
        }
        let mut row = control(ui, rect(x, fy + 44., w, 30.), "export_csv");
        let mut export = None;
        ComboBox::from_id_salt("export")
            .selected_text("Export planting list   ·   CSV")
            .width(w)
            .show_ui(&mut row, |ui| {
                if ui.button("Quantities by patch and species").clicked() {
                    export = Some(false)
                }
                if ui.button("Every plant with coordinates").clicked() {
                    export = Some(true)
                }
            });
        if let Some(positions) = export {
            self.csv(&ctx, positions)
        }
    }
}
