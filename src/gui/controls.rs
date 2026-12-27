use super::*;

fn fit_tab(p: &Painter, area: Rect, label: &str, size: f32, color: Color32) {
    let mut font = FontId::new(size, FontFamily::Name("strong".into()));
    let mut text = p.layout_no_wrap(label.into(), font.clone(), color);
    if text.size().x > area.width() {
        font.size *= (area.width() - 1.) / text.size().x;
        text = p.layout_no_wrap(label.into(), font, color);
    }
    p.galley(
        area.center() - text.size() * 0.5 - vec2(0., 0.75),
        text,
        color,
    );
}

impl Gui {
    fn mode_tabs(&mut self, ui: &Ui, w: f32) {
        let p = ui.painter();
        let wide = w >= 1190.;
        let widths = if wide {
            [106., 86., 143., 148.]
        } else {
            [77., 54., 72., if w >= 1010. { 102. } else { 56. }]
        };
        let width = widths.iter().sum::<f32>() + 8.;
        let mut x = ((w - width) * 0.5).max(371.).min(w - 318. - width);
        p.rect_filled(rect(x, 12., width, 42.), 11, PALE);
        x += 4.;
        let modes = [
            (
                Icon::God,
                "God view",
                "Return to the 3D design and asset library",
            ),
            (Icon::Walk, "Walk", "Walk through the park at eye level"),
            (
                Icon::Patch,
                if wide { "Patch planner" } else { "Patches" },
                "Patch planner · Draw areas and edit planting rules",
            ),
            (
                Icon::Path,
                if w >= 1010. { "Paths & ponds" } else { "Paths" },
                "Draw or reshape paths and ponds",
            ),
        ];
        let current = if self.comparison.is_some() {
            None
        } else if self.ground.active {
            Some(Icon::Path)
        } else if self.planner.active {
            Some(Icon::Patch)
        } else if self.walking {
            Some(Icon::Walk)
        } else {
            Some(Icon::God)
        };
        for ((ico, label, hint), width) in modes.into_iter().zip(widths) {
            let b = rect(x, 16., width, 34.);
            x += width;
            let response = hit(ui, b, ("mode", label)).on_hover_text(hint);
            let active = current == Some(ico);
            if active {
                p.rect_filled(b, 8, GREEN);
            } else if response.hovered() {
                p.rect_filled(b, 8, TINT);
            }
            let color = if active { WHITE } else { INK };
            if wide {
                icon(p, b.left_center() + vec2(19., 0.), ico, color);
            }
            let mut text = b.shrink2(vec2(5., 0.));
            if wide {
                text.min.x += 25.;
            }
            fit_tab(p, text, label, if wide { 14. } else { 13. }, color);
            if response.clicked() && (!active || self.care.open) && !self.unfinished_patch(ui.ctx())
            {
                match ico {
                    Icon::Patch => {
                        self.change_view(false);
                        self.open_planner();
                    }
                    Icon::Path => {
                        self.care.close();
                        self.open_ground();
                    }
                    Icon::God if self.comparison.is_some() => self.comparison = None,
                    _ => self.change_view(ico == Icon::Walk),
                }
                ui.ctx().request_repaint();
            }
        }
    }

    pub(super) fn header(&mut self, ui: &Ui, w: f32) {
        let p = ui.painter();
        logo(p, pos2(36., 34.));
        left(p, pos2(60., 32.), "Miyawaki", 23., INK, true);
        p.line_segment([pos2(185., 18.), pos2(185., 48.)], Stroke::new(1., LINE));
        let project = rect(196., 5., 161., 31.);
        let resp = hit(ui, project, "project")
            .on_hover_text("Change park name, size, ground cover or graphics (F8)");
        if resp.hovered() {
            p.rect_filled(project, 7, PALE);
        }
        compare::fit_left(p, pos2(202., 20.), 137., &self.park.name, 15., INK, true);
        icon(p, pos2(348., 20.), Icon::Down, MUTED);
        let browse = rect(196., 34., 80., 28.);
        let create = rect(278., 34., 84., 28.);
        for (area, title) in [(browse, "Scenarios"), (create, "+ New park")] {
            let response = hit(ui, area, title);
            if response.hovered() {
                p.rect_filled(area, 6, TINT);
            }
            fit_tab(p, area.shrink2(vec2(5., 0.)), title, 13., GREEN);
            if response.clicked() && !self.unfinished_patch(ui.ctx()) {
                if area == create {
                    self.new_park();
                } else {
                    self.gallery = true;
                    self.playing = false;
                }
                ui.ctx().request_repaint();
            }
        }
        p.line_segment([pos2(277., 41.), pos2(277., 55.)], Stroke::new(1., LINE));
        if resp.clicked() && !self.unfinished_patch(ui.ctx()) {
            self.open_settings();
        }
        self.mode_tabs(ui, w);
        let x = w - 312.;
        for (redo, i, tip) in [(false, Icon::Undo, "Undo"), (true, Icon::Redo, "Redo")] {
            let button = rect(x + if redo { 40. } else { 0. }, 15., 36., 36.);
            let unavailable = if let Some(draft) = &self.ground.draft {
                if redo {
                    self.ground.future.is_empty()
                } else {
                    draft.points.is_empty()
                }
            } else if self.planner.drawing {
                if redo {
                    self.planner.future.is_empty()
                } else {
                    self.planner.points.is_empty()
                }
            } else if redo {
                self.history.redo.is_empty()
            } else {
                self.history.undo.is_empty()
            };
            if unavailable {
                icon(p, button.center(), i, Color32::from_rgb(170, 185, 179));
            } else {
                let resp = tool_response(ui, button, i, tip, false);
                if self.ground.draft.is_none() && !self.planner.drawing {
                    self.preview.choice(&resp, || Change::History(redo));
                }
                if resp.clicked() {
                    self.step(redo);
                }
            }
        }
        p.line_segment(
            [pos2(x + 87., 20.), pos2(x + 87., 46.)],
            Stroke::new(1., LINE),
        );
        if tool(
            ui,
            rect(x + 98., 15., 36., 36.),
            Icon::Help,
            "Controls and growth estimates",
            false,
        ) {
            self.help = true;
            self.playing = false;
        }
        if tool(
            ui,
            rect(x + 139., 15., 36., 36.),
            Icon::Folder,
            "Open design",
            false,
        ) {
            self.open_file(ui.ctx());
        }
        let save = rect(w - 126., 14., 104., 38.);
        let resp = hit(ui, save, "save").on_hover_text("Save design as JSON");
        p.rect_filled(save, 9, if resp.hovered() { INK } else { GREEN });
        icon(p, save.left_center() + vec2(27., 0.), Icon::Save, WHITE);
        left(
            p,
            save.left_center() + vec2(46., -1.),
            "Save",
            15.,
            WHITE,
            true,
        );
        if resp.clicked() {
            self.save_file(ui.ctx());
        }
        p.line_segment([pos2(0., 65.5), pos2(w, 65.5)], Stroke::new(1., LINE));
    }

    pub(super) fn timeline(&mut self, ui: &Ui, r: Rect) {
        let p = ui.painter();
        p.line_segment([r.left_top(), r.right_top()], Stroke::new(1., LINE));
        let at = r.left_center() + vec2(48., 0.);
        let play = hit(ui, Rect::from_center_size(at, Vec2::splat(46.)), "play")
            .on_hover_text("Play or pause growth  (Space)");
        p.circle_filled(at, 22., if play.hovered() { INK } else { GREEN });
        icon(
            p,
            at,
            if self.playing {
                Icon::Pause
            } else {
                Icon::Play
            },
            WHITE,
        );
        if play.clicked() {
            self.play();
        }
        let end = LAST_YEAR as f32;
        let x = r.left() + 218.;
        let y = r.center().y - 9.;
        let step = (r.right() - x - 48.) / end;
        let bar = rect(x - 14., y - 20., end * step + 28., 60.);
        let response = ui
            .interact(bar, ui.scope_id().with("timeline"), Sense::click_and_drag())
            .on_hover_cursor(CursorIcon::PointingHand);
        if response.is_pointer_button_down_on()
            && let Some(cursor) = response.interact_pointer_pos()
        {
            self.playing = false;
            self.set_year(((cursor.x - x) / step).round());
        }
        let hovered = response
            .hover_pos()
            .filter(|_| !response.is_pointer_button_down_on() && !self.playing)
            .map(|pos| ((pos.x - x) / step).round().clamp(0., end))
            .filter(|year| *year != self.year);
        if let Some(year) = hovered {
            self.preview.request = Some(Change::Year(year));
        }
        let cur = pos2(x + self.year * step, y);
        p.line_segment([pos2(x, y), pos2(x + end * step, y)], Stroke::new(5., LINE));
        p.line_segment([pos2(x, y), cur], Stroke::new(5., GREEN));
        for n in 0..=LAST_YEAR {
            let pt = pos2(x + n as f32 * step, y);
            let active = n as f32 <= self.year;
            let labeled = step >= 30. || n % 2 == 0;
            p.circle_filled(
                pt,
                if labeled { 4.7 } else { 2.8 },
                if active {
                    GREEN
                } else {
                    Color32::from_rgb(193, 207, 200)
                },
            );
            if !labeled {
                continue;
            }
            center(
                p,
                pt + vec2(0., 25.),
                n,
                14.,
                if active { GREEN } else { MUTED },
                active,
            );
        }
        if let Some(year) = hovered {
            p.circle(pos2(x + year * step, y), 7., WHITE, Stroke::new(2., GREEN));
        }
        p.circle_filled(cur, 10., GREEN);
        p.circle_filled(cur, 5.5, WHITE);
        left(
            p,
            at + vec2(39., -11.),
            if self.year.fract() == 0. {
                format!("Year {:.0}", self.year)
            } else {
                format!("Year {:.1}", self.year)
            },
            22.,
            INK,
            true,
        );
        if self.comparison.is_none() {
            let b = rect(at.x + 32., at.y + 5., 110., 29.);
            let response = hit(ui, b, "site_care").on_hover_text("Compare establishment scenarios");
            p.rect_filled(
                b,
                7,
                if self.care.open {
                    GREEN
                } else if response.hovered() {
                    LINE
                } else {
                    TINT
                },
            );
            let col = if self.care.open { WHITE } else { GREEN };
            left(
                p,
                b.left_center() + vec2(8., -1.),
                "Soil & water",
                12.8,
                col,
                true,
            );
            icon(p, b.right_center() - vec2(14., 0.), Icon::Down, col);
            if !self.park.care.reference() {
                p.circle_filled(b.left_center() - vec2(5., 0.), 3., GREEN);
            }
            if response.clicked() && !self.unfinished_patch(ui.ctx()) {
                if self.care.open {
                    self.close_care();
                } else {
                    self.brush = None;
                    self.last_placed = None;
                    self.moving = None;
                    self.close_ground();
                    self.planner.reset();
                    self.scale.ruler = None;
                    self.swap = None;
                    self.care.open = true;
                    self.playing = false;
                }
                ui.ctx().request_repaint();
            }
        }
    }

    pub(super) fn dialogs(&mut self, ctx: &Context) {
        self.project_dialog(ctx);
        if self.help {
            self.help_dialog(ctx);
        }
    }

    fn help_dialog(&mut self, ctx: &Context) {
        let focus = if self.care.open {
            "Soil & water"
        } else if self.walking {
            "Walk"
        } else if self.ground.active {
            "Paths & ponds"
        } else if self.planner.active {
            "Patch planner"
        } else if self.comparison.is_some() || self.swap.is_some() {
            "Plant identification"
        } else {
            "Design"
        };
        let topics: [(&str, &[(&str, &str)]); 7] = [
            (
                "Design",
                &[
                    (
                        "Start",
                        "Choose God view to return to the library. Click the park name to change the size or ground cover.",
                    ),
                    (
                        "Find a plant",
                        "Ctrl+F finds names, habitats, traits and mixes. Look under Flowers for ferns or Shrubs for cacti.",
                    ),
                    (
                        "Place",
                        "Choose a plant or bench, then click the ground. Click Done to select the last item. Esc stops placing.",
                    ),
                    (
                        "Edit",
                        "Select and drag to move. Ctrl-drag a plant or bench to copy it. R rotates and Delete removes it.",
                    ),
                    (
                        "Look around",
                        "Drag to orbit, right-drag to pan and scroll to zoom. Click the four-corner icon to fit the park.",
                    ),
                    (
                        "Measure",
                        "Turn on Dimensions and hover for plant height. Alt-click two points to measure distance. Esc clears the ruler.",
                    ),
                ],
            ),
            (
                "Patch planner",
                &[
                    (
                        "Plant an area",
                        "Choose a mix and click Draw patch. Drag a rectangle or click corners and press Enter.",
                    ),
                    (
                        "Change a species",
                        "Click a name to replace it throughout the mix. Click its picture to study it.",
                    ),
                    (
                        "Correct a corner",
                        "Ctrl+Z removes the last corner while drawing. Drag a + to add a corner. Right-click a white corner to remove it.",
                    ),
                    (
                        "Move or copy",
                        "Drag the patch number to move it. Hold Ctrl while dragging to copy it.",
                    ),
                    (
                        "Overlap",
                        "Newer patches take priority inside their boundaries. Individual placements stay in place.",
                    ),
                    ("Visit", "Double-click a location to see it in 3D."),
                ],
            ),
            (
                "Paths & ponds",
                &[
                    (
                        "Draw",
                        "Choose Draw path or Draw pond. Click points on the site, then press Enter. Esc cancels the draft.",
                    ),
                    (
                        "Reshape",
                        "Select a shape on the map or in the list. Drag a white point to reshape it or drag a + to add a point. Right-click a point to remove it.",
                    ),
                    (
                        "Move or copy",
                        "Drag the shape to move it. Hold Ctrl while dragging to copy. Right-drag to pan.",
                    ),
                    (
                        "Planting",
                        "Patch plants automatically avoid paths and ponds. Check individual placements after moving a path.",
                    ),
                ],
            ),
            (
                "Plant identification",
                &[
                    (
                        "Swap one plant",
                        "Right-click a plant or click its name. Hover to preview it in the park. Click to replace it.",
                    ),
                    (
                        "Compare two",
                        "Choose Compare. Select A or B and click a plant in the library. Drag either portrait to rotate it.",
                    ),
                    (
                        "Study",
                        "Hover a plant and press I. In Compare, press I for the active side. Arrow keys browse species.",
                    ),
                    (
                        "Blind review",
                        "Press Space to reveal the name. Esc returns to the previous screen.",
                    ),
                ],
            ),
            (
                "Soil & water",
                &[
                    (
                        "Compare care",
                        "Choose the same weather for both plans. Try watering for two years, then three. Hold the button below the park to see the last change.",
                    ),
                    (
                        "Inspect growth",
                        "Click a tree or shrub to follow it. Click empty ground for the average. Year 0 is planting time. Space plays growth.",
                    ),
                    (
                        "Check assumptions",
                        "Why? shows the evidence behind the estimates. The model assumes survival. The park adjusts crown shape for neighbors.",
                    ),
                    (
                        "Plan costs",
                        "Costs & limits uses your local rates. Missing rates make the total partial.",
                    ),
                ],
            ),
            (
                "Walk",
                &[
                    (
                        "Move",
                        "Use WASD or the arrow keys. Hold Shift to speed up. Drag to look around. Scroll to zoom.",
                    ),
                    (
                        "Inspect",
                        "Click a plant to study it. Esc returns to the park.",
                    ),
                    (
                        "Focus",
                        "With cinematic lighting, point at a plant and press F to focus at its distance. Press F again to clear.",
                    ),
                    (
                        "Light and controls",
                        "L cycles Morning, Day and Golden hour. Press H to hide or restore the controls while walking.",
                    ),
                    (
                        "Graphics",
                        "F8 opens graphics settings. Choose Auto to target up to 60 fps or switch individual effects off.",
                    ),
                    ("Finish", "Press Esc to leave Walk."),
                ],
            ),
            (
                "Save and export",
                &[
                    (
                        "Design",
                        "Ctrl+S saves an editable JSON file. Ctrl+O opens a saved park. Undo and redo with Ctrl+Z and Ctrl+Y.",
                    ),
                    (
                        "Image",
                        "Click the camera or press Ctrl+E to export a clean PNG.",
                    ),
                    (
                        "Planting list",
                        "In Patch planner, use Export plan or planting list for a labeled PNG, quantities or coordinates.",
                    ),
                ],
            ),
        ];
        let id = Id::unique(("help", focus));
        let topic = id.with("topic");
        let mut current = ctx.data(|d| d.get_temp::<usize>(topic)).unwrap_or_else(|| {
            topics
                .iter()
                .position(|(t, _)| *t == focus)
                .unwrap_or_default()
        });
        let modal = Modal::new(id)
            .area(Modal::default_area(id).fade_in(false))
            .frame(
                Frame::window(&ctx.style_of(Theme::Light))
                    .inner_margin(20.)
                    .corner_radius(14),
            )
            .show(ctx, |ui| {
                ui.set_width(662.);
                ui.spacing_mut().item_spacing.y = 6.;
                let (_, r) = ui.allocate_space(vec2(662., 36.));
                left(
                    ui.painter(),
                    r.left_center(),
                    concat!("Using Miyawaki ", env!("CARGO_PKG_VERSION")),
                    21.,
                    INK,
                    true,
                );
                let close = tool(
                    ui,
                    rect(r.right() - 34., r.top(), 34., 34.),
                    Icon::Close,
                    "Close help",
                    false,
                );
                let (_, body) = ui.allocate_space(vec2(662., 462.));
                for (i, (title, _)) in topics.iter().enumerate() {
                    let tab = rect(body.left(), body.top() + i as f32 * 42., 170., 38.);
                    let response = hit(ui, tab, ("help-section", i));
                    if response.clicked() {
                        current = i;
                        ctx.data_mut(|d| d.insert_temp(topic, i));
                    }
                    if current == i || response.hovered() {
                        ui.painter()
                            .rect_filled(tab, 8, if current == i { TINT } else { PALE });
                    }
                    left(
                        ui.painter(),
                        tab.left_center() + vec2(11., 0.),
                        title,
                        14.,
                        if current == i { GREEN } else { INK },
                        current == i,
                    );
                }
                let mut content = body;
                content.min.x += 194.;
                ui.scope_builder(UiBuilder::new().max_rect(content), |ui| {
                    ScrollArea::vertical().id_salt(current).show(ui, |ui| {
                        for (name, description) in topics[current].1 {
                            ui.label(RichText::new(*name).size(15.).strong().color(INK));
                            ui.label(RichText::new(*description).size(14.).color(MUTED));
                            ui.add_space(4.);
                        }
                    });
                });
                close
            });
        if modal.inner || modal.should_close() {
            self.help = false;
            ctx.data_mut(|d| d.remove::<usize>(topic));
            ctx.request_repaint();
        }
    }

    pub(super) fn shortcuts(&mut self, ctx: &Context) {
        // The focused popup or numeric field gets first refusal on Escape.
        if Popup::is_any_open(ctx) {
            return;
        }
        let search = Id::unique("library_search");
        if !self.walking
            && !self.care.open
            && !self.planner.active
            && !self.ground.active
            && self.swap.is_none()
            && self.project.is_none()
            && !self.help
        {
            if ctx.input(|i| i.modifiers.command && i.key_pressed(Key::F)) {
                ctx.memory_mut(|m| m.request_focus(search));
                return;
            }
            if ctx.input(|i| i.key_pressed(Key::Escape)) && ctx.memory(|m| m.has_focus(search)) {
                self.search.clear();
                ctx.memory_mut(|m| m.surrender_focus(search));
                return;
            }
        }
        if self.help {
            return;
        }
        if ctx.input(|i| i.key_pressed(Key::Escape)) {
            if self.project.is_some() {
                self.project = None;
                return;
            } else if self.ground.active {
                if !ctx.egui_wants_keyboard_input() {
                    self.ground_keys(ctx);
                }
                return;
            } else if self.planner.naming.take().is_some() || self.swap.take().is_some() {
                ctx.request_repaint();
                return;
            } else if ctx.egui_wants_keyboard_input() {
                return;
            } else if self.comparison.is_some() {
                self.comparison = None;
                ctx.request_repaint();
            } else if !self.walking && self.scale.ruler.take().is_some() {
                ctx.request_repaint();
            } else if self.care.open {
                if self.care.tab == care::editor::Tab::Plan {
                    self.close_care();
                } else {
                    self.care.tab = self.care.parent();
                }
                ctx.request_repaint();
            } else if self.planner.drawing {
                self.planner.reset();
            } else if !ctx.egui_wants_keyboard_input() {
                self.change_view(false);
            }
        }
        if self.project.is_some()
            || self.help
            || self.swap.is_some()
            || self.planner.naming.is_some()
        {
            return;
        }
        let key = |k| ctx.input(|i| i.key_pressed(k));
        if ctx.input(|i| i.modifiers.command && i.key_pressed(Key::S)) {
            self.save_file(ctx);
            return;
        }
        if ctx.egui_wants_keyboard_input() {
            return;
        }
        if key(Key::F8) {
            self.hide_controls = false;
            self.open_graphics();
            return;
        }
        if key(Key::Space) {
            self.play();
        }
        if key(Key::F5) {
            self.reload(ctx);
        }
        if ctx.input(|i| i.modifiers.command) {
            if key(Key::E) && self.comparison.is_none() {
                self.export_png(ctx);
            }
            if key(Key::Z) {
                self.step(ctx.input(|i| i.modifiers.shift));
            }
            if key(Key::Y) {
                self.step(true);
            }
            if key(Key::D)
                && self.comparison.is_none()
                && !self.care.open
                && self.scale.ruler.is_none()
            {
                self.place_copy();
            }
            if key(Key::O) {
                self.open_file(ctx);
            }
            return;
        }
        if self.comparison.is_some() || self.care.open && !self.walking {
            return;
        }
        if self.ground.active {
            self.ground_keys(ctx);
            return;
        }
        if self.planner.active {
            self.planner_keys(ctx);
            return;
        }
        if self.scale.ruler.is_some() {
            return;
        }
        if key(Key::R) && !self.walking {
            self.rotate();
        }
        if key(Key::Delete) || key(Key::Backspace) {
            self.remove();
        }
        if self.walking {
            if key(Key::H) && !self.care.open {
                self.hide_controls = !self.hide_controls;
                ctx.request_repaint();
            }
            if key(Key::L) {
                self.daylight = match self.daylight {
                    Daylight::Morning => Daylight::Day,
                    Daylight::Day => Daylight::Golden,
                    Daylight::Golden => Daylight::Morning,
                };
                ctx.request_repaint();
            }
            let axis = |a, b| {
                ctx.input(|i| {
                    if i.key_down(a) || i.key_down(b) {
                        1.
                    } else {
                        0.
                    }
                })
            };
            let forward = axis(Key::W, Key::ArrowUp) - axis(Key::S, Key::ArrowDown);
            let right = axis(Key::D, Key::ArrowRight) - axis(Key::A, Key::ArrowLeft);
            let delta = vec2(forward, right).normalized()
                * ctx.input(|i| i.stable_dt.min(0.06) * if i.modifiers.shift { 5. } else { 2.6 });
            if delta.length_sq() > 0. {
                self.person.navigate(delta.x, delta.y, self.park.site);
                ctx.request_repaint();
            }
        }
    }
    pub(super) fn rotate(&mut self) {
        if let Some(i) = self.selected {
            self.edit();
            self.park.items[i].yaw += std::f32::consts::FRAC_PI_4;
        } else {
            self.rotation += std::f32::consts::FRAC_PI_4;
        }
    }
    pub(super) fn place_copy(&mut self) {
        if let Some(i) = self.selected.take() {
            let item = &self.park.items[i];
            self.rotation = item.yaw;
            self.brush = Some(item.id.clone());
            self.last_placed = None;
        }
    }
    pub(super) fn remove(&mut self) {
        if let Some(i) = self.selected.take() {
            self.edit();
            self.park.items.remove(i);
        }
    }
}
