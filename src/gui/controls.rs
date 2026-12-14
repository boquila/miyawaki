use super::*;

impl Gui {
    pub(super) fn header(&mut self, ui: &Ui, w: f32) {
        let p = ui.painter();
        logo(p, pos2(36., 34.));
        left(p, pos2(60., 32.), "Miyawaki", 23., INK, true);
        p.line_segment([pos2(185., 18.), pos2(185., 48.)], Stroke::new(1., LINE));
        let project = rect(196., 5., 161., 31.);
        let resp = hit(ui, project, "project")
            .on_hover_text("Rename park, resize site or change graphics");
        if resp.hovered() {
            p.rect_filled(project, 7, PALE);
        }
        left(
            &p.with_clip_rect(
                project
                    .shrink2(vec2(8., 0.))
                    .shrink2(vec2(0., 2.))
                    .intersect(rect(194., 0., 132., 66.)),
            ),
            pos2(206., 20.),
            &self.park.name,
            if self.park.name.chars().count() > 15 {
                13.
            } else {
                15.
            },
            INK,
            true,
        );
        icon(p, pos2(341., 20.), Icon::Down, MUTED);
        let browse = rect(196., 34., 80., 28.);
        let create = rect(278., 34., 84., 28.);
        for (area, title) in [(browse, "Scenarios"), (create, "+ New park")] {
            let response = hit(ui, area, title);
            if response.hovered() {
                p.rect_filled(area, 6, TINT);
            }
            center(p, area.center() - vec2(0., 1.), title, 13., GREEN, true);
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
        let switch = rect(w * 0.5 - 106., 12., 212., 42.);
        p.rect_filled(switch, 11, PALE);
        for (walk, text, ico) in [(false, "God view", Icon::God), (true, "Walk", Icon::Walk)] {
            let area = rect(
                switch.left() + 4. + if walk { 109. } else { 0. },
                16.,
                if walk { 95. } else { 109. },
                34.,
            );
            let active = self.walking == walk && self.comparison.is_none() && !self.planner.active;
            let response = hit(ui, area, text);
            let col = if active { GREEN } else { MUTED };
            if active {
                p.rect(area, 8, WHITE, Stroke::new(1., LINE), StrokeKind::Inside);
            }
            icon(p, area.left_center() + vec2(21., 0.), ico, col);
            left(p, area.left_center() + vec2(38., -1.), text, 14., col, true);
            if response.clicked() && !active && !self.unfinished_patch(ui.ctx()) {
                self.change_view(walk);
            }
        }
        let x = w - 312.;
        for (redo, i, tip) in [(false, Icon::Undo, "Undo"), (true, Icon::Redo, "Redo")] {
            let button = rect(x + if redo { 40. } else { 0. }, 15., 36., 36.);
            let unavailable = if self.planner.drawing {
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
            } else if tool(ui, button, i, tip, false) {
                self.step(redo);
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
        let cur = pos2(x + self.year * step, y);
        p.line_segment([pos2(x, y), pos2(x + end * step, y)], Stroke::new(5., LINE));
        p.line_segment([pos2(x, y), cur], Stroke::new(5., GREEN));
        for n in 0..=LAST_YEAR {
            let pt = pos2(x + n as f32 * step, y);
            let active = n as f32 <= self.year;
            p.circle_filled(
                pt,
                4.7,
                if active {
                    GREEN
                } else {
                    Color32::from_rgb(193, 207, 200)
                },
            );
            center(
                p,
                pt + vec2(0., 25.),
                n,
                14.,
                if active { GREEN } else { MUTED },
                active,
            );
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
            Window::new("Using Miyawaki").open(&mut self.help).collapsible(false).resizable(false)
              .anchor(Align2::CENTER_CENTER,Vec2::ZERO).show(ctx,|ui|{
                ui.set_width(435.);
                ui.spacing_mut().item_spacing.y=10.;
                ui.heading("Design");
                ui.label("Choose a library card, then click the ground to place it. Repeat to plant more. Right-click or press Esc to finish.");
                ui.label("Select a plant and click Swap plant to replace it. Drag a manual placement to move it. R rotates, Delete removes. Ctrl+Z undoes an edit.");
                ui.label("Drag to orbit, right-drag to pan and scroll to zoom. Use New park for a blank site. Click the park name to change the site or paths.");
                ui.heading("Walk");
                ui.label("Move with WASD or the arrow keys. Drag to look around. Press Esc to return to God view.");
                ui.label("Use the camera button or Ctrl+E to export a clean PNG.");
                ui.heading("Seasons and comparison");
                ui.label("Choose a season independently of age. Click Compare, select a column and pick a plant from the library. Drag either specimen to turn it.");
                ui.label("Hover a plant and press I, or click it while walking. Blind review hides the names. Use the arrow keys to browse and Space to reveal.");
                ui.heading("Growth");
                ui.label("Year 0 is planting time. Sizes are illustrative estimates. Use Soil & water for establishment scenarios. Survival, shade and competition are omitted.");
                ui.label("Open Patch planner to draw areas. Later patches replace earlier planting inside their boundaries. Check the mix against local habitat and soil.");
            });
        }
    }

    pub(super) fn shortcuts(&mut self, ctx: &Context) {
        let search = Id::unique("library_search");
        if !self.walking
            && !self.care.open
            && !self.planner.active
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
        if ctx.input(|i| i.key_pressed(Key::Escape)) {
            if self.project.is_some() || self.help {
                self.project = None;
                self.help = false;
            } else if self.planner.naming.take().is_some() || self.swap.take().is_some() {
                ctx.request_repaint();
                return;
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
        if ctx.egui_wants_keyboard_input()
            || self.project.is_some()
            || self.help
            || self.swap.is_some()
            || self.planner.naming.is_some()
        {
            return;
        }
        let key = |k| ctx.input(|i| i.key_pressed(k));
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
            if key(Key::D) && !self.care.open && self.scale.ruler.is_none() {
                self.place_copy();
            }
            if key(Key::S) {
                self.save_file(ctx);
            }
            if key(Key::O) {
                self.open_file(ctx);
            }
            return;
        }
        if self.care.open && !self.walking {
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
