use super::*;
use crate::gui::{
    files,
    library::{search_key, species_rank},
};

fn action(ui: &Ui, r: Rect, name: &str, primary: bool) -> Response {
    let response = hit(ui, r, name);
    let response = match name {
        "Site size ›" => response.on_hover_text("Resize this site while keeping the existing planting."),
        "Draw patch" => response.on_hover_text("Start a new patch with this mix. Drag a rectangle or click corners."),
        "Fill site" | "Cover site" => response.on_hover_text("Plant this mix across the site. Earlier patches remain underneath. Manual placements stay in place."),
        "Remix" => response.on_hover_text("Regenerate this patch with the same mix. This clears individual plant swaps."),
        _ => response,
    };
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
    response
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

// Keep search in place while scrolling a long catalog. Only a choice (or a
// click outside the popup) should dismiss it, never a click in the text field.
fn choose_species(
    button: &Response,
    catalog: &Catalog,
    thumbs: &HashMap<String, TextureHandle>,
    recipe: &Recipe,
    replace: Option<&Species>,
    filter: &mut Option<String>,
    hovered: &mut Option<Recipe>,
) -> Option<String> {
    if button.clicked() {
        *filter = None;
    }
    let mut choice = None;
    Popup::menu(button)
        .width(320.)
        .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
        .show(|ui| {
            if let Some(s) = replace {
                ui.strong(format!("Replace {} in this mix", s.name));
            }
            let first_frame = filter.is_none();
            let term = filter.get_or_insert_default();
            let search = ui.add(
                TextEdit::singleline(term)
                    .hint_text("Name or habitat")
                    .desired_width(f32::INFINITY)
                    .background_color(PALE)
                    .margin(vec2(8., 6.)),
            );
            if first_frame {
                search.request_focus();
            }
            let query = search_key(term);
            let enter = search.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
            let mut matches: Vec<_> = catalog
                .plants
                .iter()
                .enumerate()
                .filter_map(|(i, s)| {
                    if replace.is_some() && recipe.mix.iter().any(|(id, _)| id == &s.id) {
                        return None;
                    }
                    if query.is_empty() {
                        Some((u8::from(replace.is_some_and(|old| old.group != s.group)), i))
                    } else {
                        species_rank(&query, s).map(|rank| (rank, i))
                    }
                })
                .collect();
            if !query.is_empty() || replace.is_some() {
                matches.sort_unstable();
            }
            let mut first_available = true;
            let mut group = None;
            let mut list = ScrollArea::vertical().max_height(207.);
            if search.changed() || first_frame {
                list = list.vertical_scroll_offset(0.);
            }
            list.show(ui, |ui| {
                for &(_, i) in &matches {
                    let s = &catalog.plants[i];
                    if query.is_empty() && group != Some(s.group) {
                        ui.strong(match s.group {
                            Group::Tree => "Trees",
                            Group::Shrub => "Shrubs and cacti",
                            Group::Flower => "Flowers, grasses and ferns",
                        });
                        group = Some(s.group);
                    }
                    let exists = recipe.mix.iter().any(|(id, _)| id == &s.id);
                    let row = ui
                        .add_enabled(
                            !exists,
                            Button::selectable(
                                !query.is_empty() && !exists && first_available,
                                (
                                    Image::new((thumbs[&s.id].id(), Vec2::splat(25.))),
                                    format!("{}   ·   {}", s.name, s.scientific),
                                ),
                            )
                            .min_size(vec2(ui.available_width(), 31.)),
                        )
                        .on_disabled_hover_text("Already in this mix");
                    if row.hovered() && !exists {
                        let mut next = recipe.clone();
                        if let Some(old) = replace {
                            if let Some(entry) = next.mix.iter_mut().find(|(id, _)| id == &old.id) {
                                entry.0.clone_from(&s.id);
                            }
                        } else {
                            next.mix.insert(0, (s.id.clone(), 10));
                            if next.density == 0. {
                                next.density = 0.1;
                            }
                        }
                        *hovered = Some(next);
                    }
                    if row.clicked() || (enter && !query.is_empty() && !exists && first_available) {
                        choice = Some(s.id.clone());
                    }
                    if !s.habitat.is_empty() {
                        row.on_hover_text(&s.habitat);
                    }
                    first_available &= exists;
                }
                if matches.is_empty() {
                    ui.label("No matching plants");
                } else if first_available {
                    ui.label("All matches are already in this mix.");
                }
            });
            if choice.is_some() {
                search.surrender_focus();
                ui.close();
            } else if enter {
                search.request_focus();
            }
        });
    choice
}
impl Gui {
    fn csv(&mut self, ctx: &Context, positions: bool) {
        if !self.commit_pending_recipe(ctx) {
            return;
        }
        self.plan.sync(&self.park, &self.catalog);
        let name = if positions { "positions" } else { "quantities" };
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("Planting CSV", &["csv"])
            .set_file_name(format!(
                "{} - {name}.csv",
                files::file_stem(&self.park.name)
            ))
            .save_file()
        {
            let result = files::write_atomic(&path, |writer| {
                self.plan.csv(&self.park, &self.catalog, writer, positions)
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
        p.line_segment([r.right_top(), r.right_bottom()], Stroke::new(1., LINE));
        left(&p, pos2(x, y + 29.), "Patch planner", 20., INK, true);
        if tool(
            ui,
            rect(x + w - 30., y + 14., 30., 30.),
            Icon::Close,
            "Return to God view  (Esc)",
            false,
        ) {
            if !self.unfinished_patch(&ctx) {
                self.change_view(false);
            }
            return;
        }
        let site = self.park.site;
        if action(ui, rect(x, y + 52., w, 32.), "Site size ›", false).clicked()
            && !self.unfinished_patch(&ctx)
        {
            self.open_settings();
        }
        let mut selected = self.planner.selected;
        let covered = self.covered_count();
        let label = |i: usize| {
            format!(
                "{:02}   {}{}",
                i + 1,
                if i < covered { "Covered · " } else { "" },
                self.park.patches[i].recipe.name
            )
        };
        let mut row = control(ui, rect(x, y + 94., w, 32.), "layers");
        ComboBox::from_id_salt("patches")
            .width(if selected.is_some() { w - 39. } else { w })
            .truncate()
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
        if selected != self.planner.selected && self.unfinished_patch(&ctx) {
            selected = self.planner.selected;
        }
        if selected != self.planner.selected {
            self.choose_patch(selected);
        }
        if let Some(index) = selected
            && self.preview.choice(
                &tool_response(
                    ui,
                    rect(x + w - 34., y + 94., 32., 32.),
                    Icon::Trash,
                    "Remove patch",
                    false,
                ),
                || Change::RemovePatch(index),
            )
        {
            self.remove_patch();
            return;
        }
        if let Some(i) = selected {
            let n: usize = self.plan.counts[i].iter().sum();
            ui.interact(
                rect(x, y + 128., w - 72., 32.),
                ui.scope_id().with("net"),
                Sense::hover(),
            )
            .on_hover_text(if i<covered {
                format!("Patch {} covers the whole site. Reshape or remove it to reveal earlier patches.",covered+1)
            } else {
                "Area includes overlaps. Count excludes the path and all later patch boundaries.".into()
            });
            left(
                &p,
                pos2(x, y + 145.),
                if i < covered {
                    format!("Covered by patch {}", covered + 1)
                } else {
                    format!(
                        "{}   ·   {} plants",
                        surface(area(&self.park.patches[i].points)),
                        quantity(n)
                    )
                },
                13.,
                GREEN,
                true,
            );
            let remix = action(ui, rect(x + w - 68., y + 132., 68., 27.), "Remix", false);
            if self.preview.hovering(&remix) || remix.clicked() {
                let mut patch = self.park.patches[i].clone();
                patch.seed = patch.seed.wrapping_add(568093);
                patch.swaps.clear();
                if remix.clicked() {
                    self.commit_patch(&ctx, patch, Some(i));
                } else {
                    self.preview.request = Some(Change::Patch(Some(i), patch));
                }
            }
        } else {
            left(
                &p,
                pos2(x, y + 145.),
                if self.planner.drawing {
                    self.planner.drawing_hint()
                } else {
                    "Choose a mix, then click Draw patch."
                },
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
        let request_name =
            action(ui, rect(x + w - 76., y + 171., 76., 27.), "Save mix", false).clicked();
        if request_name {
            self.planner.naming = Some(String::new());
        }
        let mut recipe = self.planner.recipe.clone();
        let original = recipe.clone();
        let mut hovered = None;
        let mut row = control(ui, rect(x, y + 203., w, 31.), "template");
        ComboBox::from_id_salt("recipe")
            .width(w)
            .truncate()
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
                    if let Err(message) = t.validate(&self.catalog) {
                        ui.add_enabled(false, Button::new(format!("{}  ·  unavailable", t.name)))
                            .on_disabled_hover_text(message);
                    } else {
                        let response = ui.selectable_label(t == &recipe, &t.name);
                        if response.clicked() {
                            recipe = t.clone();
                        } else if response.hovered() && t != &recipe {
                            hovered = Some(t.clone());
                        }
                    }
                }
            });
        if let Some(name) = &mut self.planner.naming {
            let mut save = false;
            let mut cancel = false;
            let modal = Modal::new(Id::unique("save_mix"))
                .frame(
                    Frame::window(ui.style())
                        .inner_margin(20.)
                        .corner_radius(12),
                )
                .show(&ctx, |ui| {
                    ui.set_width(300.);
                    ui.spacing_mut().item_spacing.y = 9.;
                    ui.heading("Save planting template");
                    ui.label("Name for reuse in other designs");
                    let field = ui.add(
                        TextEdit::singleline(name)
                            .desired_width(f32::INFINITY)
                            .hint_text("Name this mix")
                            .background_color(PALE)
                            .margin(vec2(8., 6.)),
                    );
                    if request_name {
                        field.request_focus();
                    }
                    let unique = !name.trim().is_empty()
                        && !self
                            .planner
                            .templates
                            .iter()
                            .chain(&self.planner.custom)
                            .any(|t| t.name == name.trim());
                    if !unique && !name.trim().is_empty() {
                        ui.colored_label(Color32::DARK_RED, "Choose a unique name.");
                    }
                    ui.horizontal(|ui| {
                        cancel = ui.add_sized([92., 32.], Button::new("Cancel")).clicked();
                        save = ui
                            .add_enabled(
                                unique,
                                Button::new(RichText::new("Save template").color(WHITE))
                                    .fill(GREEN)
                                    .min_size(vec2(200., 32.)),
                            )
                            .clicked()
                            || unique
                                && field.lost_focus()
                                && ui.input(|i| i.key_pressed(Key::Enter));
                    });
                });
            if save {
                let mut t = recipe.clone();
                t.name = name.trim().to_owned();
                recipe = t.clone();
                self.planner.custom.push(t);
                self.planner.naming = None;
            }
            if cancel || modal.should_close() {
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
        let previous_count = recipe.mix.len();
        let add = row.add_sized([94., 28.], Button::new("+  Add"));
        if let Some(id) = choose_species(
            &add,
            &self.catalog,
            &self.thumbs,
            &recipe,
            None,
            &mut self.planner.species_filter,
            &mut hovered,
        ) {
            recipe.mix.insert(0, (id, 10));
            if recipe.density == 0. {
                recipe.density = 0.1;
            }
        }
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
        let mut scroll = ScrollArea::vertical()
            .id_salt(("mix", selected))
            .scroll_bar_visibility(scroll_area::ScrollBarVisibility::AlwaysVisible)
            .auto_shrink([false, false]);
        if recipe.mix.len() > previous_count || recipe.name != original.name {
            scroll = scroll.vertical_scroll_offset(0.);
        }
        scroll.show(&mut child, |ui| {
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
                let extra = if *weight >= 1_000 { 14. } else { 0. };
                let name = rect(x + 31., r.top() + 2., w - 138. - extra, 30.);
                let swap = hit(ui, name, ("replace", j, id.as_str()));
                let tint = if swap.hovered() || Popup::menu(&swap).is_open() {
                    p.rect_filled(name, 6, TINT);
                    GREEN
                } else {
                    INK
                };
                let font = FontId::new(13., FontFamily::Name("strong".into()));
                let mut job = egui::text::LayoutJob::simple_singleline(s.name.clone(), font, tint);
                job.wrap = egui::text::TextWrapping::truncate_at_width(name.width() - 20.);
                let text = p.layout_job(job);
                p.galley(at + vec2(35., -text.size().y * 0.5), text, tint);
                icon(&p, name.right_center() - vec2(8., 0.), Icon::Down, MUTED);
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
                        rect(x, r.top(), 30., 34.),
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
                let swap = swap.on_hover_text(format!(
                    "{}  ·  {}\n{}Replace in this mix and keep the same weight.",
                    s.name,
                    s.scientific,
                    count.map_or_else(String::new, |n| format!(
                        "{} plants in this patch\n",
                        quantity(n)
                    )),
                ));
                if let Some(next) = choose_species(
                    &swap,
                    &self.catalog,
                    &self.thumbs,
                    &original,
                    Some(s),
                    &mut self.planner.species_filter,
                    &mut hovered,
                ) {
                    *id = next;
                }
                let share = 100. * (*weight as f32) / sum;
                super::super::style::label(
                    &p,
                    pos2(x + w - 78. - extra, at.y),
                    if share < 0.5 {
                        "<1%".into()
                    } else {
                        format!("{share:.0}%")
                    },
                    12.,
                    MUTED,
                    false,
                    Align2::RIGHT_CENTER,
                );
                let field = rect(x + w - 73. - extra, r.top() + 4., 42. + extra, 26.);
                let mut row = control(ui, field, id);
                row.add(DragValue::new(weight).range(1..=u16::MAX))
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
                    let hover_remove = self.preview.hovering(&resp);
                    if resp.clicked() {
                        remove = Some(j);
                    } else if hover_remove {
                        let mut next = original.clone();
                        next.mix.remove(j);
                        hovered = Some(next);
                    }
                }
            }
        });
        if !Popup::is_any_open(&ctx) {
            self.planner.species_filter = None;
        }
        if let Some(j) = remove {
            recipe.mix.remove(j);
        }
        if let Some(next) = hovered {
            if let Some(i) = selected {
                self.preview.request = Some(Change::Patch(
                    Some(i),
                    Patch {
                        recipe: next,
                        ..self.park.patches[i].clone()
                    },
                ));
            } else if self.planner.drawing && planting::simple(&self.planner.points) {
                self.preview.request = Some(Change::Patch(
                    None,
                    Patch {
                        recipe: next,
                        ..self.proposed_patch(self.planner.points.clone())
                    },
                ));
            }
        }
        // Keep a drag local until release so one edit takes one undo step.
        if recipe != original || selected.is_some_and(|i| self.park.patches[i].recipe != recipe) {
            if let Err(e) = recipe.validate(&self.catalog) {
                self.notify(&ctx, e);
            } else {
                self.planner.recipe = recipe;
                if !ctx.input(|i| i.pointer.primary_down()) && !ctx.egui_wants_keyboard_input() {
                    self.commit_pending_recipe(&ctx);
                }
            }
        }
        let fy = r.bottom() - 88.;
        p.line_segment(
            [pos2(x, fy - 9.), pos2(x + w, fy - 9.)],
            Stroke::new(1., LINE),
        );
        let draw = self.planner.drawing;
        let primary = rect(x, fy, w * 0.55 - 3., 36.);
        if draw && !planting::simple(&self.planner.points) {
            p.rect_filled(primary, 8, LINE);
            center(&p, primary.center(), "Finish shape", 13.3, MUTED, true);
            ui.interact(primary,ui.scope_id().with("finish_disabled"),Sense::hover())
                .on_hover_text("Place at least three corners around 0.25 m² or more without crossing the boundary.");
        } else {
            let begin = action(
                ui,
                primary,
                if draw { "Finish shape" } else { "Draw patch" },
                true,
            );
            if begin.clicked() {
                if draw {
                    self.add_patch(&ctx, self.planner.points.clone());
                } else {
                    self.choose_patch(None);
                    self.planner.drawing = true;
                }
            } else if draw && begin.hovered() {
                self.preview.request = Some(Change::Patch(
                    None,
                    self.proposed_patch(self.planner.points.clone()),
                ));
            }
        }
        let fill = action(
            ui,
            rect(x + w * 0.55 + 3., fy, w * 0.45 - 3., 36.),
            if draw {
                "Cancel"
            } else if self.park.patches.is_empty() {
                "Fill site"
            } else {
                "Cover site"
            },
            false,
        );
        let hover_fill = self.preview.hovering(&fill);
        if fill.clicked() {
            if draw {
                self.planner.reset()
            } else {
                self.add_patch(&ctx, site.corners())
            }
        } else if !draw && hover_fill {
            self.preview.request = Some(Change::Patch(None, self.proposed_patch(site.corners())));
        }
        let mut row = control(ui, rect(x, fy + 44., w, 30.), "export_csv");
        let mut export = None;
        ComboBox::from_id_salt("export")
            .selected_text("Export plan or planting list")
            .width(w)
            .show_ui(&mut row, |ui| {
                if ui.button("Labeled site plan  ·  PNG").clicked() && !self.unfinished_patch(&ctx)
                {
                    self.export_plan_png(&ctx);
                }
                if ui
                    .button("Quantities by patch and species  ·  CSV")
                    .clicked()
                {
                    export = Some(false)
                }
                if ui.button("Every plant with coordinates  ·  CSV").clicked() {
                    export = Some(true)
                }
            });
        if let Some(positions) = export
            && !self.unfinished_patch(&ctx)
        {
            self.csv(&ctx, positions)
        }
    }
}
