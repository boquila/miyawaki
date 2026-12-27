use super::*;
use glam::{Vec3, vec3};

impl Gui {
    pub(super) fn build_scene(&mut self, r: Rect) {
        self.refresh_scene(r, None);
    }
    fn refresh_scene(&mut self, r: Rect, ctx: Option<&Context>) {
        let previous = self.scene.scope;
        let camera = if self.walking { self.person } else { self.god };
        self.plan.sync(&self.park, &self.catalog);
        let synchronous = self.profile.as_ref().is_some_and(|p| p.synchronous);
        let live = ctx.is_some() && !synchronous && self.capture.is_none();
        let mut scope = self
            .scene_builder
            .scope(camera, r, &self.park, &self.plan, live);
        if !self.export_plan {
            scope.people = self.scale.people();
        }
        if self.export.is_none() && self.export_result.is_none() && !self.clean_capture() {
            self.graphics.quality().apply(&mut scope);
        }
        // A 144 Hz display need not regenerate every branch 144 times per
        // second. Keep interaction at display rate and bound geometry uploads.
        // Clicks, pauses, manual scrubbing and exports take the exact path.
        let year = if self.playing && ctx.is_some() && self.profile.is_none() {
            let steps = if scope.laptop { 30. } else { 60. };
            (self.year * steps).floor() / steps
        } else {
            self.year
        };
        if self.dirty || self.scene.scope != scope || self.scene.year != year {
            // A synchronized benchmark may run much faster than a real
            // walker. Wait for the requested scene so two runs draw the
            // same route even when a background job would be superseded.
            let background =
                ctx.filter(|_| !synchronous && (self.playing || self.scene.year == year));
            self.scene_builder.update(
                &mut self.scene,
                &self.park,
                &self.catalog,
                &self.plan,
                scope,
                self.season,
                year,
                background,
            );
            self.dirty = false;
        }
        if self.scene_builder.settle_zoom(previous, self.scene.scope)
            && let Some(ctx) = ctx
        {
            ctx.request_repaint();
        }
    }
    fn animation_times(&self, ui: &Ui, animate: bool) -> (f32, f32) {
        if self.capture.is_some() {
            return sample::motion_times();
        }
        if let Some(profile) = &self.profile {
            return (0., profile.wind_seconds());
        }
        // Only schedule extra frames for nearby water or a walk in a focused design.
        // Movement already repaints at the normal interactive rate.
        let (seconds, focused) = ui.input(|i| (i.time as f32, i.focused));
        if focused
            && !self.planner.active
            && !self.ground.active
            && !self.care.open
            && self.project.is_none()
            && !self.help
            && !self.gallery
            && self.study.is_none()
            && self.comparison.is_none()
            && !self.playing
            && animate
        {
            let hz = if self.graphics.laptop() { 20. } else { 30. };
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_secs_f32(1. / hz));
        }
        (seconds, seconds)
    }
    pub(super) fn viewport(&mut self, ui: &mut Ui, r: Rect, walked: bool) {
        let response = ui.interact(r, ui.scope_id().with("scene"), Sense::click_and_drag());
        let p = ui.painter().with_clip_rect(r);
        let site = self.park.site;
        let was_planning = self.planner.active;
        let was_ground = self.ground.active;
        if (self.planner.active || self.ground.active) && self.planner.fit {
            self.fit_view(r);
            self.planner.fit = false;
        }
        let focus_key = self.walking
            && !self.care.open
            && self.project.is_none()
            && !self.help
            && !ui.ctx().egui_wants_keyboard_input()
            && ui.input(|i| {
                i.modifiers.is_none()
                    && i.events.iter().any(|e| {
                        matches!(
                            e,
                            Event::Key {
                                key: Key::F,
                                pressed: true,
                                repeat: false,
                                ..
                            }
                        )
                    })
            });
        // Beginning a look-around drag in Walk never needs a pick. Let the
        // pending neighbourhood finish in the background while turning.
        if response.clicked()
            || (!self.walking && (response.secondary_clicked() || response.drag_started()))
            || focus_key
            || ui.input(|i| i.key_pressed(Key::I))
        {
            self.build_scene(r);
        }
        let cursor = response.hover_pos();
        let delta = response.drag_delta();
        let initial_zoom = if self.walking {
            self.person.zoom
        } else {
            self.god.zoom
        };
        let shift = ui.input(|i| i.modifiers.shift);
        let measuring = self.scale.dimensions && !self.walking && ui.input(|i| i.modifiers.alt);
        if measuring && let Some(pos) = cursor {
            ui.ctx().set_cursor_icon(CursorIcon::Crosshair);
            if response.clicked() {
                let b = self.ruler_point(r, pos);
                self.scale.ruler = Some(match self.scale.ruler {
                    Some((a, None)) => (a, Some(b)),
                    _ => (b, None),
                });
            }
        }
        if (self.walking && response.clicked()
            || ui.input(|i| i.key_pressed(Key::I))
                && !ui.ctx().egui_wants_keyboard_input()
                && self.swap.is_none())
            && self.project.is_none()
            && !self.help
            && !self.ground.active
            && !self.planner.drawing
        {
            let camera = if self.walking { self.person } else { self.god };
            let pick = cursor
                .and_then(|pos| self.pick_visible(camera, r, pos))
                .or(self.selected);
            if let Some(k) = pick {
                let (id, seed) = if let Some(item) = self.park.items.get(k) {
                    (item.id.as_str(), item.seed)
                } else {
                    let plant = self.scene.generated[k - self.park.items.len()];
                    (self.catalog.plants[plant.species].id.as_str(), plant.seed)
                };
                if id != BENCH {
                    self.study = Some(study::Study::new(id, seed));
                    self.playing = false;
                    ui.ctx().request_repaint();
                }
            } else if let Some(stem) = self.selected_stem {
                self.study = Some(study::Study::new(
                    &self.catalog.plants[stem.species].id,
                    stem.seed,
                ));
                self.playing = false;
                ui.ctx().request_repaint();
            }
        }
        if self.walking {
            if cursor.is_some() && self.project.is_none() && !self.help && !self.care.open {
                let scroll = ui.input(|i| i.smooth_scroll_delta.y);
                self.person.zoom =
                    (self.person.zoom * (scroll * 0.003).exp()).clamp(1., Camera::MAX_WALK_ZOOM);
            }
            if response.dragged() {
                let turn = 0.005 / self.person.zoom;
                self.person.yaw -= delta.x * turn;
                self.person.tilt = (self.person.tilt + delta.y * turn).clamp(-1.45, 1.45);
            }
            if !self.graphics.quality().options.post {
                self.focus_metres = None;
                if focus_key {
                    self.notify(
                        ui.ctx(),
                        "Enable cinematic lighting in Graphics (F8) to focus the lens.",
                    );
                }
            } else if focus_key {
                self.focus_metres = if self.focus_metres.is_some() {
                    None
                } else {
                    let ray = self.person.ray(r, cursor.unwrap_or(r.center()));
                    let point = self.scene.focus_point(&self.park, &self.catalog, ray);
                    // A lens focuses on a plane perpendicular to the view axis.
                    // Project to view depth even when picking off-centre.
                    let distance = (self.person.matrix(r) * point.extend(1.)).w;
                    Some(distance.clamp(0.35, 120.))
                };
                ui.ctx().request_repaint();
            }
        } else {
            let editing = !self.planner.active && !self.ground.active && !self.care.open;
            let quick_edit = editing
                && !measuring
                && self.scale.ruler.is_none()
                && self.brush.is_none()
                && self.swap.is_none()
                && response.secondary_clicked();
            if (editing || self.care.open) && response.secondary_clicked() && !quick_edit {
                self.cancel();
            }
            if let Some(pos) = cursor {
                let scroll = ui.input(|i| i.smooth_scroll_delta.y);
                if scroll != 0. {
                    let world = self.god.ground(r, pos);
                    self.god.zoom =
                        (self.god.zoom * (scroll * 0.003).exp()).clamp(0.55 / site.scale(), 9.);
                    self.pan(world - self.god.ground(r, pos));
                }
                if !measuring && (editing || self.care.open) && (response.clicked() || quick_edit) {
                    self.scale.ruler = None;
                    let at = self.god.ground(r, pos);
                    if let Some(id) = self.brush.clone() {
                        if site.contains([at.x, at.z]) {
                            self.edit();
                            if id == PATCH {
                                self.park.patch(at.x, at.z);
                            } else {
                                self.park.add(&id, at.x, at.z, self.rotation);
                                self.last_placed = self.park.items.len().checked_sub(1);
                            }
                        }
                    } else {
                        let pick = self.pick_at(r, pos);
                        self.swap = None;
                        self.selected = pick.filter(|&i| i < self.park.items.len());
                        self.selected_stem = pick
                            .and_then(|k| k.checked_sub(self.park.items.len()))
                            .map(|i| self.scene.generated[i]);
                        if quick_edit {
                            if self.selection_species().is_some() {
                                self.open_swap(ui.ctx());
                            } else if pick.is_none() {
                                let point = [at.x, at.z];
                                if let Some(i) = self.surface_at(point, 0.) {
                                    self.open_ground();
                                    self.ground.selected = Some(i);
                                } else if let Some(i) = self
                                    .park
                                    .patches
                                    .iter()
                                    .rposition(|b| crate::planting::contains(&b.points, point))
                                {
                                    self.open_planner();
                                    self.choose_patch(Some(i));
                                }
                                ui.ctx().request_repaint();
                            }
                        }
                    }
                }
            }
            if was_planning && !self.care.open && !measuring {
                if response.clicked() || response.drag_started() {
                    self.scale.ruler = None;
                }
                self.planner_input(ui, r, &response);
            }
            let copy = ui.input(|i| i.modifiers.command);
            if editing
                && !measuring
                && self.brush.is_none()
                && self.swap.is_none()
                && self.scale.ruler.is_none()
                && response.drag_started_by(PointerButton::Primary)
                && !shift
                && (copy || self.selected.is_some())
                && let Some(pos) = ui.input(|i| i.pointer.press_origin())
                && let Some(i) = self.pick_at(r, pos)
                && (copy || Some(i) == self.selected)
            {
                self.edit();
                let i = if copy { self.copy_at(i) } else { i };
                self.moving = Some(self.park.items[i].center() - self.god.ground(r, pos));
            }
            if response.dragged()
                && let Some(pos) = response.interact_pointer_pos()
            {
                if (self.planner.active || self.ground.active)
                    && !shift
                    && response.dragged_by(PointerButton::Primary)
                    && (self.ground.active || self.planner.drawing || self.planner.drag.is_some())
                {
                    // Drawing and boundary edits own this drag.
                } else if let (Some(offset), Some(i)) = (self.moving, self.selected) {
                    let at = self.god.ground(r, pos) + offset;
                    self.park.items[i].x = at.x.clamp(-self.park.site.x(), self.park.site.x());
                    self.park.items[i].z = at.z.clamp(-self.park.site.z(), self.park.site.z());
                    self.dirty = true;
                } else if self.planner.active
                    || shift
                    || response.dragged_by(PointerButton::Secondary)
                    || response.dragged_by(PointerButton::Middle)
                {
                    self.pan(self.god.ground(r, pos - delta) - self.god.ground(r, pos));
                } else {
                    self.god.yaw -= delta.x * 0.008;
                    self.god.tilt = (self.god.tilt + delta.y * 0.006).clamp(0.16, 1.56);
                }
            }
            if response.drag_stopped() {
                self.moving = None;
            }
        }
        // A held drag, keys captured by a text field and scrolling a panel
        // can all coincide with a deliberately slow idle animation.
        let camera = if self.walking { self.person } else { self.god };
        let moving = self.playing || walked || delta != Vec2::ZERO || camera.zoom != initial_zoom;
        if self.profile.is_none()
            && self.capture.is_none()
            && let Some(message) = self
                .graphics
                .motion(ui, moving && self.project.is_none() && !self.help)
        {
            if !self.graphics.quality().options.post {
                self.focus_metres = None;
            }
            self.notify(ui.ctx(), message);
        }
        self.refresh_scene(r, Some(ui.ctx()));
        let mut preview = mesh::Mesh::new(self.season);
        if let (Some(id), Some(pos)) = (&self.brush, cursor)
            && !measuring
            && id != PATCH
            && !response.dragged()
            && !response.clicked()
        {
            let at = camera.ground(r, pos);
            if site.contains([at.x, at.z]) {
                let item = self.park.preview(id, at.x, at.z, self.rotation);
                preview.item(&item, &self.catalog, self.year);
            }
        }
        let comparison = self.care.open && self.care.visible_change(&self.catalog, self.year);
        let hold = Rect::from_center_size(r.center_bottom() - vec2(0., 32.), vec2(192., 37.));
        self.care.holding = comparison
            && hit(ui, hold, "hold_before")
                .on_hover_text("Compare the previous care settings on this planting")
                .is_pointer_button_down_on();
        // Reserve the park's layer so controls above it can request a preview
        // in this same frame. The actual GL callback is filled below.
        let park_layer = p.add(Shape::Noop);
        let daylight = if self.hide_controls {
            self.daylight
        } else {
            self.season_bar(ui, r);
            self.scale_buttons(ui, r);
            self.daylight_bar(ui, r)
        };
        let dimensions = !self.hide_controls && (self.scale.dimensions ^ self.preview.dimensions);
        if !self.walking {
            if let Some(id) = self.brush.as_ref().filter(|_| !measuring) {
                if let Some(pos) = cursor {
                    let at = camera.ground(r, pos);
                    if site.contains([at.x, at.z]) {
                        ui.ctx().set_cursor_icon(CursorIcon::Crosshair);
                        let project = |v| camera.screen(r, v);
                        if id == PATCH {
                            let mid = at.clamp(
                                vec3(1. - site.x(), 0., 1. - site.z()),
                                vec3(site.x() - 1., 0., site.z() - 1.),
                            );
                            let corners = [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)];
                            p.add(Shape::convex_polygon(
                                corners.map(|(x, z)| project(mid + vec3(x, 0., z))).to_vec(),
                                Color32::from_white_alpha(70),
                                Stroke::new(2., WHITE),
                            ));
                        } else {
                            let diameter =
                                self.catalog.get(id).map_or(1.86, |s| s.size(self.year).1);
                            self.ring(&p, r, at, diameter, None);
                            let end = at
                                + vec3(self.rotation.sin(), 0., self.rotation.cos())
                                    * diameter
                                    * 0.5;
                            p.line_segment([pos, project(end)], Stroke::new(2., WHITE));
                        }
                    } else {
                        ui.ctx().set_cursor_icon(CursorIcon::NotAllowed);
                    }
                }
            } else if let Some(center) = self.selection_center()
                && self.scale.ruler.is_none()
                && !measuring
                && !self.care.open
                && self.swap.is_none()
            {
                self.inspector(ui, r, self.god.screen(r, center));
            }
        }
        let projected = self.preview_scene(ui.ctx(), camera, r);
        let shown = projected.as_ref().unwrap_or(&self.scene);
        let change = projected.as_ref().and(self.preview.request.as_ref());
        let water_visible = camera.sees_water(r, &self.park.surfaces)
            || matches!(change, Some(Change::Surface(_, s)) if s.kind == crate::terrain::garden::Kind::Water)
            || matches!(change, Some(Change::History(_)));
        let hidden = matches!(change, Some(Change::Delete(_) | Change::History(_)));
        let replacement = match change {
            Some(Change::Species(_, i)) => Some(*i),
            _ => None,
        };
        let displayed = self
            .care
            .displayed(shown, &self.park, &self.plan, self.season);
        if dimensions && !self.walking && !hidden {
            self.dimensions_overlay(&p, r, cursor, measuring);
        }
        if !self.walking
            && self.brush.is_none()
            && !hidden
            && let Some(center) = self.selection_center()
        {
            let (height, spread, crown) = self.displayed_size();
            self.ring(
                &p,
                r,
                center,
                spread,
                crown.crowded().then_some((crown, height)),
            );
        }
        let dimensions = dimensions && !hidden;
        let preview_year = shown.year;
        if self.planner.active && !self.care.open {
            self.draw_patches(ui, r, cursor);
        }
        // A right-click that opened this tool must not also remove a corner.
        if was_ground && self.ground.active && !self.care.open {
            self.ground_map(ui, r, &response);
        }
        if (dimensions || replacement.is_some())
            && !measuring
            && self.scale.ruler.is_none()
            && self.brush.is_none()
            && !self.ground.active
            && !self.planner.drawing
            && !self.care.open
        {
            let hover = cursor.filter(|_| {
                replacement.is_none()
                    && !response.dragged()
                    && !ui.input(|i| i.pointer.any_down())
                    && !self.playing
                    && !moving
            });
            self.height_guide(&p, camera, r, hover, preview_year, replacement);
        }
        if !self.hide_controls {
            self.overlay(ui, r, camera, comparison);
            self.graphics.counter(ui, r);
        }
        let options = self.graphics.quality().options;
        let wind = camera.walk && options.wind;
        let (water_time, breeze) = self.animation_times(
            ui,
            wind || (options.water_motion
                && water_visible
                && (camera.walk || camera.height(r) <= 100.)),
        );
        let ghost = self.care.overlay(&self.scene, &self.park, &self.catalog);
        p.set(
            park_layer,
            self.park_shape(
                ui.ctx(),
                r,
                displayed,
                crate::render::View {
                    camera,
                    lod_eye: self.scene_builder.lod_eye,
                    options,
                    still: false,
                    focus_metres: self.focus_metres,
                    daylight,
                    water_visible,
                    water_time,
                    breeze: if wind { breeze } else { 0. },
                    grid: self.grid ^ self.preview.grid,
                    selected: if hidden || replacement.is_some() {
                        None
                    } else {
                        self.selected
                    },
                    ghost,
                    preview,
                },
            ),
        );

        if self.care.open && self.preview.request.is_none() {
            let preview = self.care.previewing();
            if preview || comparison {
                let b = if preview {
                    hold.expand2(vec2(32., 0.))
                } else {
                    hold
                };
                panel(&p, b);
                let text = if preview {
                    if self.care.showing_ghost() {
                        "Blue preview  ·  Click to apply"
                    } else {
                        "Preview  ·  No visible change"
                    }
                } else if self.care.holding {
                    "Before  ·  Release for now"
                } else {
                    "Hold to see before"
                };
                center(
                    &p,
                    b.center(),
                    text,
                    13.8,
                    if preview {
                        Color32::from_rgb(0, 104, 151)
                    } else {
                        GREEN
                    },
                    true,
                );
            }
        }
        if !self.hide_controls
            && !measuring
            && !self.scale.dimensions
            && self.scale.ruler.is_none()
            && !self.ground.active
            && !self.planner.drawing
            && self.planner.drag.is_none()
            && (!self.planner.active || self.god.zoom > 0.22)
            && self.brush.is_none()
            && !self.dirty
            && !self.playing
            && !response.dragged()
            && let Some(pos) = cursor
            && !ui.input(|i| i.pointer.any_down() || !i.keys_down.is_empty())
        {
            let delay = 0.42
                - ui.input(|i| {
                    i.pointer
                        .time_since_last_movement()
                        .min(i.pointer.time_since_last_click())
                });
            if delay > 0. {
                ui.ctx()
                    .request_repaint_after(std::time::Duration::from_secs_f32(delay));
            } else if let Some(idx) = self.pick_visible(camera, r, pos)
                && self.selected != Some(idx)
                && !self.selected_stem.is_some_and(|s| {
                    idx.checked_sub(self.park.items.len())
                        .and_then(|i| self.scene.generated.get(i))
                        == Some(&s)
                })
                && let Some(species) = self
                    .park
                    .items
                    .get(idx)
                    .and_then(|item| self.catalog.get(&item.id))
                    .or_else(|| {
                        idx.checked_sub(self.park.items.len())
                            .and_then(|j| self.scene.generated.get(j))
                            .map(|plant| &self.catalog.plants[plant.species])
                    })
            {
                self.plant_card(&p, r, pos, species);
            }
        }
        if self.dirty {
            ui.ctx().request_repaint();
        }
    }

    fn plant_card(&self, p: &Painter, r: Rect, pos: Pos2, species: &Species) {
        let area = r.shrink(6.);
        let space = (area.right() - pos.x).max(pos.x - area.left()) - 16.;
        let limit = space.clamp(244., 352.).min(area.width());
        let column = (limit - 84.).max(1.);
        let bold = |size| FontId::new(size, FontFamily::Name("strong".into()));
        let action = if self.walking {
            "Click to study"
        } else if self.planner.active || self.care.open || self.swap.is_some() {
            "I to study"
        } else {
            "Right-click to swap"
        };
        let status = species.status(self.season, self.year);
        let hint = p.layout_no_wrap(format!("{status}  ·  {action}"), bold(12.), GREEN);
        let lines = [
            p.layout(species.name.clone(), bold(15.), INK, column),
            p.layout(
                species.scientific.clone(),
                FontId::proportional(12.5),
                MUTED,
                column,
            ),
            if hint.size().x <= column {
                hint
            } else {
                p.layout(format!("{status}\n{action}"), bold(12.), GREEN, column)
            },
        ];

        // Keep short labels compact. Allow wrapped botanical names and
        // habitat descriptions to take as many lines as their font needs.
        let widest = lines.iter().map(|line| line.size().x).fold(160., f32::max);
        let width = (84. + widest).min(limit);
        let header = (lines.iter().map(|line| line.size().y).sum::<f32>() + 8.).max(56.);
        let habitat = (!species.habitat.is_empty()).then(|| {
            p.layout(
                species.habitat.clone(),
                FontId::proportional(12.5),
                MUTED,
                (width - 24.).max(1.),
            )
        });
        let height = 20. + header + habitat.as_ref().map_or(0., |line| line.size().y + 8.);
        let x = if pos.x + 16. + width <= area.right() {
            pos.x + 16.
        } else {
            (pos.x - 16. - width).max(area.left())
        };
        let y = (pos.y - 10. - header * 0.5)
            .min(area.bottom() - height)
            .max(area.top());
        panel(p, rect(x, y, width, height));
        p.image(
            self.thumbs[&species.id].id(),
            Rect::from_center_size(pos2(x + 36., y + 10. + header * 0.5), Vec2::splat(56.)),
            rect(0., 0., 1., 1.),
            WHITE,
        );
        let mut at = pos2(x + 72., y + 10.);
        for line in lines {
            let step = line.size().y + 4.;
            p.galley(at, line, INK);
            at.y += step;
        }
        if let Some(line) = habitat {
            p.galley(pos2(x + 12., y + 18. + header), line, MUTED);
        }
    }

    fn pick_at(&self, r: Rect, pos: Pos2) -> Option<usize> {
        self.pick_visible(self.god, r, pos)
    }

    pub(super) fn pick_visible(&self, camera: Camera, r: Rect, pos: Pos2) -> Option<usize> {
        self.scene.pick(
            &self.park,
            &self.catalog,
            camera,
            r,
            pos,
            self.scene_builder.lod_eye,
        )
    }

    // A copy becomes a new placement, even when taken from a generated patch.
    // Keep the original rotation and let Park assign a new variation seed.
    fn copy_at(&mut self, i: usize) -> usize {
        let (id, x, z, yaw) = if let Some(item) = self.park.items.get(i) {
            (item.id.clone(), item.x, item.z, item.yaw)
        } else {
            let stem = self.scene.generated[i - self.park.items.len()];
            let id = self.catalog.plants[stem.species].id.clone();
            (id, stem.at[0], stem.at[1], stem.yaw())
        };
        let index = self.park.items.len();
        self.park.add(&id, x, z, yaw);
        self.clear_stem();
        self.selected = Some(index);
        index
    }

    fn open_swap(&mut self, ctx: &Context) {
        self.swap = Some(swap::Picker::default());
        self.playing = false;
        ctx.request_repaint();
    }

    pub(super) fn selection_center(&self) -> Option<Vec3> {
        self.selected
            .map(|i| self.park.items[i].center())
            .or_else(|| self.selected_stem.map(|s| vec3(s.at[0], 0., s.at[1])))
    }

    pub(super) fn selection_size(&self) -> (f32, f32) {
        self.selection_species()
            .map_or((0.92, 1.86), |s| s.size(self.scene.year))
    }

    pub(super) fn displayed_size(&self) -> (f32, f32, crate::crowns::Crown) {
        let Some(scene) = self.preview.displayed(&self.scene) else {
            let (h, d) = self.selection_size();
            return (h, d, self.selected_crown());
        };
        let species = match self.preview.request {
            Some(Change::Species(_, i)) => Some(&self.catalog.plants[i]),
            _ => self.selection_species(),
        };
        let (h, d) = species.map_or((0.92, 1.86), |s| s.size(scene.year));
        let crown = if let Some(i) = self.selected {
            scene.crowns.manual(i)
        } else if let Some(mut stem) = self.selected_stem {
            if let Some(Change::Species(_, i)) = self.preview.request {
                stem.species = i;
            }
            scene.crowns.generated(stem)
        } else {
            Default::default()
        };
        (h, d, crown)
    }
    pub(super) fn selected_crown(&self) -> crate::crowns::Crown {
        if let Some(i) = self.selected {
            self.scene.crowns.manual(i)
        } else if let Some(stem) = self.selected_stem {
            self.scene.crowns.generated(stem)
        } else {
            Default::default()
        }
    }

    fn ring(
        &self,
        p: &Painter,
        r: Rect,
        at: Vec3,
        diameter: f32,
        profile: Option<(crate::crowns::Crown, f32)>,
    ) {
        let pts: Vec<_> = (0..48)
            .map(|k| {
                let a = k as f32 * std::f32::consts::TAU / 48.;
                let dir = glam::Vec2::from_angle(a);
                let radius = profile.map_or(diameter.max(0.55) * 0.54, |(crown, h)| {
                    crown.reach(dir, h, diameter)
                });
                self.god.screen(r, at + vec3(dir.x, 0., dir.y) * radius)
            })
            .collect();
        p.add(Shape::closed_line(
            pts.clone(),
            Stroke::new(4., Color32::from_black_alpha(65)),
        ));
        p.add(Shape::closed_line(pts, Stroke::new(2., WHITE)));
    }
    fn pan(&mut self, delta: Vec3) {
        self.god.focus.x =
            (self.god.focus.x + delta.x).clamp(-self.park.site.x(), self.park.site.x());
        self.god.focus.z =
            (self.god.focus.z + delta.z).clamp(-self.park.site.z(), self.park.site.z());
    }

    fn overlay(&mut self, ui: &Ui, r: Rect, camera: Camera, comparison: bool) {
        let p = ui.painter();

        let export = rect(r.right() - 62., r.top() + 87., 42., 39.);
        panel(p, export);
        if tool(
            ui,
            export.shrink(2.),
            Icon::Camera,
            "Export clean PNG  (Ctrl+E)",
            false,
        ) {
            self.export_png(ui.ctx());
        }
        if !self.walking {
            let info = rect(r.left() + 20., r.top() + 20., 212., 35.);
            panel(p, info);
            let edit =
                hit(ui, info, "edit_site").on_hover_text("Change site size and park settings");
            if edit.hovered() {
                p.rect_filled(info, 9, TINT);
            }
            if edit.clicked() && !self.unfinished_patch(ui.ctx()) {
                self.open_settings();
            }
            center(
                p,
                info.right_center() - vec2(13., 1.),
                "›",
                20.,
                GREEN,
                true,
            );
            icon(p, info.left_center() + vec2(19., 0.), Icon::Tree, GREEN);
            let count =
                self.park.items.iter().filter(|i| i.id != BENCH).count() + self.plan.plants.len();
            let site = self.park.site;
            let count_text = planner::quantity(count);
            let plants = if count == 1 { "plant" } else { "plants" };
            let size = if site.area() >= 10_000. {
                format!("{:.1} ha", site.area() / 10_000.)
            } else {
                format!("{:.0} × {:.0} m", site.width, site.depth)
            };
            // Leave room for the settings chevron, even with seven-digit counts.
            let summary = format!("{count_text} {plants}   ·   {size}");
            let font = FontId::new(13.4, FontFamily::Name("strong".into()));
            let text = p.layout_no_wrap(summary, font.clone(), INK);
            let available = info.width() - 59.;
            let text = if text.size().x > available {
                let mut smaller = font;
                smaller.size *= available / text.size().x;
                p.layout_no_wrap(text.text().to_owned(), smaller, INK)
            } else {
                text
            };
            p.galley(
                info.left_center() + vec2(36., -text.size().y * 0.5),
                text,
                INK,
            );
            if self.planner.active
                || self.ground.active
                || site.scale() > 1.
                || self.grid
                || self.scale.dimensions
            {
                let ppm = r.height() / camera.height(r);
                let scale = [0.1, 0.2, 0.5, 1., 2., 5., 10., 20., 50., 100., 200., 500.]
                    .into_iter()
                    .rev()
                    .find(|m| m * ppm <= 84.)
                    .unwrap_or(0.1);
                let a = r.left_bottom() + vec2(23., -21.);
                let b = a + vec2(scale * ppm, 0.);
                let frame = rect(a.x - 7., a.y - 29., (scale * ppm + 14.).max(60.), 37.);
                p.rect_filled(frame, 6, Color32::from_white_alpha(226));
                let stroke = Stroke::new(1.6, INK);
                p.line_segment([a, b], stroke);
                for q in [a, b] {
                    p.line_segment([q, q - vec2(0., 6.)], stroke);
                }
                left(p, a - vec2(0., 17.), format!("{scale} m"), 12., INK, true);
                if self.grid {
                    left(
                        p,
                        r.left_bottom() + vec2(23., -64.),
                        format!("Grid  {} m", camera.grid_step()),
                        12.,
                        INK,
                        true,
                    );
                }
            }
            if self.scene.sampled && !self.grid && self.selected.is_none() {
                let tag = rect(info.left(), r.bottom() - 77., 154., 21.);
                p.rect_filled(tag, 6, Color32::from_white_alpha(225));
                left(
                    p,
                    tag.left_center() + vec2(8., -1.),
                    "Sampled view  ·  full counts",
                    11.6,
                    MUTED,
                    true,
                );
            }
            let tools = rect(r.right() - 62., r.center().y - 83., 42., 166.);
            panel(p, tools);
            for (j, (ico, tip)) in [
                (Icon::Plus, "Zoom in"),
                (Icon::Minus, "Zoom out"),
                (Icon::Fit, "Fit park"),
                (Icon::Grid, "Toggle scale grid"),
            ]
            .into_iter()
            .enumerate()
            {
                let response = tool_response(
                    ui,
                    rect(
                        tools.left() + 3.,
                        tools.top() + 5. + 40. * j as f32,
                        36.,
                        36.,
                    ),
                    ico,
                    tip,
                    j == 3 && self.grid,
                );
                if j == 3 && self.preview.hovering(&response) {
                    self.preview.grid = true;
                }
                if response.clicked() {
                    match j {
                        0 => self.god.zoom = (self.god.zoom * 1.25).min(9.),
                        1 => self.god.zoom = (self.god.zoom / 1.25).max(0.55 / site.scale()),
                        2 => self.fit_view(r),
                        _ => self.grid = !self.grid,
                    }
                    ui.ctx().request_repaint();
                }
            }
        }
        let at = r.right_top() + vec2(-45., 48.);
        p.circle_filled(at, 26., Color32::from_white_alpha(212));
        let n = vec2(camera.yaw.sin(), -camera.yaw.cos());
        let e = vec2(-n.y, n.x);
        for (dir, c) in [(1., GREEN), (-1., Color32::from_rgb(157, 176, 168))] {
            p.add(Shape::convex_polygon(
                vec![at - e * 4.8, at + n * dir * 13., at + e * 4.8],
                c,
                Stroke::NONE,
            ));
        }
        center(p, at + n * 19., "N", 10., INK, true);
        if hit(ui, Rect::from_center_size(at, Vec2::splat(52.)), "north")
            .on_hover_text("Face north")
            .clicked()
        {
            if self.walking {
                self.person.yaw = 0.;
            } else {
                self.god.yaw = 0.;
            }
            ui.ctx().request_repaint();
        }
        if self.care.open
            && (comparison || self.care.previewing())
            && self.preview.request.is_none()
        {
            return;
        }
        let pos = r.center_bottom() - vec2(0., 30.);
        if let Some(id) = self.brush.as_deref()
            && !self.walking
            && self.scale.ruler.is_none()
        {
            let name = match id {
                BENCH => "bench",
                PATCH => "quick bed",
                _ => self.catalog.get(id).map_or("plant", |s| s.name.as_str()),
            };
            let b = Rect::from_center_size(pos, vec2(366., 41.));
            panel(p, b);
            ui.interact(
                b,
                ui.scope_id().with("placement_bar"),
                Sense::click_and_drag(),
            );
            let done = rect(b.right() - 91., b.top() + 4., 87., 33.);
            let action =
                hit(ui, done, "finish_planting").on_hover_text(if self.last_placed.is_some() {
                    "Stop placing and select the last item  (Esc to stop without selecting)"
                } else {
                    "Finish placing  (Esc)"
                });
            left(
                &p.with_clip_rect(rect(b.left(), b.top(), 265., b.height())),
                b.left_center() + vec2(15., 0.),
                format!("Click to place {name}"),
                13.8,
                INK,
                true,
            );
            p.rect_filled(done, 7, if action.hovered() { INK } else { GREEN });
            center(p, done.center(), "Done", 14., WHITE, true);
            if action.clicked() {
                let placed = self.last_placed;
                self.cancel();
                self.selected = placed;
                ui.ctx().request_repaint();
            }
            return;
        }
        if self.ground.active && !self.care.open && self.preview.request.is_none() {
            return;
        }
        let label = self.preview.status(&self.scene, &self.catalog);
        let lens = self.focus_metres.map(|m|
            format!("Focus at {m:.1} m   ·   F Clear focus   ·   Scroll Zoom   ·   L Light   ·   H Hide UI   ·   Esc Exit"));
        let hint = if let Some(label) = label.as_deref() {
            label
        } else if let Some(label) = lens.as_deref() {
            label
        } else if self.walking && self.scale.dimensions {
            "Hover for height   ·   Click to study   ·   Esc to exit"
        } else if self.walking && self.graphics.quality().options.post {
            "WASD Move  ·  Drag Look  ·  Scroll Zoom  ·  Click Study  ·  F Focus  ·  L Light  ·  H Hide UI  ·  Esc Exit"
        } else if self.walking {
            "WASD Move  ·  Drag Look  ·  Scroll Zoom  ·  Click Study  ·  L Light  ·  H Hide UI  ·  Esc Exit"
        } else if self.swap.is_some() {
            "Hover to preview   ·   Click to replace   ·   Esc cancels"
        } else if self.scale.ruler.is_some() {
            "Alt-click two points to measure   ·   Esc clears the ruler"
        } else if self.care.open {
            "Click a tree or shrub to see its estimate"
        } else if self.planner.drawing {
            "Drag a box or click corners   ·   Enter to finish"
        } else if self.planner.active {
            if self.planner.selected.is_some() {
                "Drag corners or + handles   ·   Drag the badge to move"
            } else if self.park.patches.is_empty() {
                "Choose a mix, then click Draw patch or Fill site"
            } else {
                "Click a patch to edit   ·   Drag to pan   ·   Double-click to visit"
            }
        } else if self.selected_stem.is_some() {
            "Ctrl-drag to copy one plant    ·    Edit patch to change the mix"
        } else if self.selected.is_some() {
            "Drag to move    ·    Ctrl-drag to copy    ·    R to rotate"
        } else if self.scale.dimensions {
            "Hover for height   ·   Click to pin   ·   Alt-click to measure distance"
        } else if self.park.items.is_empty()
            && self.park.patches.is_empty()
            && self.park.surfaces.is_empty()
        {
            "Choose a plant on the left, then click the ground"
        } else {
            "Click to select  ·  Right-click to edit  ·  Drag to orbit  ·  Right-drag to pan"
        };
        if (self.selected.is_some() || self.selected_stem.is_some())
            && r.height() < 470.
            && !self.care.open
        {
            return;
        }
        if self.walking || self.planner.active || self.god.zoom * self.park.site.scale() > 1.15 {
            // The Linux bold face can be wider than the whole control strip.
            // Measure the actual hint, including focus distances and previews.
            let line = p.layout(
                hint.into(),
                FontId::new(13., FontFamily::Name("strong".into())),
                WHITE,
                (r.width() - 48.).max(1.),
            );
            let width = if self.walking { 598. } else { 478. };
            let size = line.size() + vec2(36., 14.);
            let size = vec2(size.x.max(width).min(r.width() - 12.), size.y.max(34.));
            let y = pos.y.min(r.bottom() - size.y * 0.5 - 8.);
            let bg = Rect::from_center_size(pos2(pos.x, y), size);
            p.rect_filled(bg, 17, Color32::from_black_alpha(150));
            p.galley(bg.center() - line.size() * 0.5, line, WHITE);
        } else {
            center(p, pos, hint, 13., MUTED, true);
        }
    }

    pub(super) fn selection_species(&self) -> Option<&Species> {
        self.selected
            .and_then(|i| self.catalog.get(&self.park.items[i].id))
            .or_else(|| self.selected_stem.map(|s| &self.catalog.plants[s.species]))
    }

    fn inspector(&mut self, ui: &mut Ui, r: Rect, target: Pos2) {
        let species = self.selection_species();
        let x = if target.x < r.center().x {
            r.right() - 326.
        } else {
            r.left() + 20.
        };
        let y = r.top() + if x < r.left() + 40. { 108. } else { 69. };
        let bounds = rect(x, y, 245., if species.is_some() { 307. } else { 154. });
        let p = ui.painter();
        panel(p, bounds);
        ui.interact(
            bounds,
            ui.scope_id().with("inspector"),
            Sense::click_and_drag(),
        );
        let mut scrub = None;
        let mut hover_year = None;
        if let Some(s) = species {
            let name = rect(x + 9., y + 7., 192., 32.);
            let resp = hit(ui, name, "species_name").on_hover_text(
                "Change this plant. Hover over the choices to preview them in the park.",
            );
            p.rect_filled(name, 7, if resp.hovered() { LINE } else { TINT });
            compare::fit_left(
                p,
                name.left_center() + vec2(7., 0.),
                name.width() - 37.,
                &s.name,
                18.,
                GREEN,
                true,
            );
            icon(p, name.right_center() - vec2(16., 0.), Icon::Down, GREEN);
            if resp.clicked() {
                self.open_swap(ui.ctx());
                return;
            }
        } else {
            left(p, pos2(x + 16., y + 24.), "Park bench", 18., INK, true);
        }
        compare::fit_left(
            p,
            pos2(x + 16., y + 48.),
            215.,
            species.map_or("Wood & cast iron", |s| &s.scientific),
            13.,
            MUTED,
            false,
        );
        let (h, w) = self.selection_size();
        let crown = self.selected_crown();
        let width = crown.mean_width(h, w);
        let limited = w - width > 0.005;
        for (j, (title, val)) in [
            ("Height", h),
            (
                if limited {
                    "Mean crown"
                } else if species.is_some() {
                    "Spread"
                } else {
                    "Width"
                },
                width,
            ),
        ]
        .into_iter()
        .enumerate()
        {
            let at = pos2(x + 16. + j as f32 * 112., y + 72.);
            left(p, at, title, 12., MUTED, false);
            left(
                p,
                at + vec2(0., 19.),
                format!("{val:.2} m"),
                16.,
                GREEN,
                true,
            );
        }
        if let Some(s) = species {
            let graph = rect(x + 17., y + 118., 210., 42.);
            let max = s.height_m.iter().copied().fold(0., f32::max);
            let pt = |year: f32, height: f32| {
                pos2(
                    graph.left() + graph.width() * year / LAST_YEAR as f32,
                    graph.bottom() - graph.height() * height / max,
                )
            };
            let mut line = vec![];
            for (k, v) in s.height_m.iter().enumerate() {
                let at = pt(k as f32, *v);
                p.line_segment([pos2(at.x, graph.bottom()), at], Stroke::new(2., LINE));
                line.push(at);
            }
            p.add(Shape::line(line, Stroke::new(2., GREEN)));
            p.circle_filled(pt(self.scene.year, h), 4., GREEN);
            let graph_hit = ui
                .interact(graph, ui.scope_id().with("growth"), Sense::click_and_drag())
                .on_hover_cursor(CursorIcon::PointingHand);
            if let Some(pos) = graph_hit
                .interact_pointer_pos()
                .or_else(|| graph_hit.hover_pos())
            {
                let yr = ((pos.x - graph.left()) / graph.width() * LAST_YEAR as f32)
                    .round()
                    .clamp(0., LAST_YEAR as f32);
                let (height, spread) = s.size(yr);
                if graph_hit.is_pointer_button_down_on() || graph_hit.clicked() {
                    scrub = Some(yr);
                } else if yr != self.year {
                    hover_year = Some(yr);
                }
                p.circle_filled(pt(yr, height), 3., INK);
                let source = s
                    .growth_source
                    .as_deref()
                    .unwrap_or("Illustrative growth estimates");
                graph_hit.on_hover_text(format!(
                    "Year {yr}    Height {height:.2} m    Open spread {spread:.2} m\n{source}{}",
                    s.projection_label(yr)
                        .map_or_else(String::new, |label| format!(
                            "\n{label} from the last annual gain."
                        ))
                ));
            }
            left(
                p,
                pos2(x + 16., y + 173.),
                s.projection_label(self.scene.year).map_or_else(
                    || "Est. height   ·   Years 0–20".to_owned(),
                    |label| format!("{label}  ·  0–20 yr"),
                ),
                12.,
                MUTED,
                false,
            );
            if limited || crown.conflict {
                let info = rect(x + 13., y + 181., 220., 22.);
                ui.interact(info, ui.scope_id().with("crowding"), Sense::hover())
                    .on_hover_text(format!("Open spread {w:.2} m. The ring estimates the crown at 65% of tree height. Mean crown averages 16 widths. Branches above shorter neighbors have more room. Height and survival are unchanged."));
                left(
                    p,
                    pos2(x + 16., y + 192.),
                    if crown.conflict {
                        "Trunks conflict · move apart".to_owned()
                    } else {
                        format!("Crowded  ·  {w:.2} m in open space")
                    },
                    12.,
                    Color32::from_rgb(151, 85, 25),
                    true,
                );
            } else if let Some(max) = s.rasgos_max_height_m {
                left(
                    p,
                    pos2(x + 16., y + 192.),
                    format!("Rasgos-CL max. height   {max} m"),
                    12.,
                    MUTED,
                    false,
                );
            }
        }
        let mut compare = false;
        if let Some(s) = species {
            let study = rect(x + 119., y + 229., 112., 30.);
            let response = hit(ui, study, "study_selected")
                .on_hover_text("Inspect leaves, flowers and growth  (I)");
            p.rect_filled(study, 7, if response.hovered() { LINE } else { TINT });
            center(p, study.center(), "Study  ↗", 13., GREEN, true);
            if response.clicked() {
                let seed = self
                    .selected
                    .map(|i| self.park.items[i].seed)
                    .or_else(|| self.selected_stem.map(|s| s.seed))
                    .unwrap_or(0);
                self.study = Some(study::Study::new(&s.id, seed));
                self.playing = false;
                ui.ctx().request_repaint();
                return;
            }
            let status = s.status(self.season, self.year);
            left(
                p,
                pos2(x + 16., y + 211.),
                format!("{:?}   ·   {status}", s.habit),
                12.,
                GREEN,
                true,
            );
            let button = rect(x + 14., y + 229., 99., 30.);
            let resp = hit(ui, button, "compare_selected");
            p.rect_filled(button, 7, if resp.hovered() { LINE } else { TINT });
            center(p, button.center(), "Compare", 13., GREEN, true);
            compare = resp.clicked();
        }
        if let Some(yr) = hover_year {
            self.preview.request = Some(Change::Year(yr));
        }
        if let Some(year) = scrub {
            self.playing = false;
            self.set_year(year);
            ui.ctx().request_repaint();
        }
        if compare {
            self.compare();
            return;
        }
        let bottom = bounds.bottom() - 40.;
        if tool(
            ui,
            rect(x + 207., y + 8., 30., 30.),
            Icon::Close,
            "Deselect",
            false,
        ) {
            self.cancel();
            return;
        }
        if let Some(stem) = self.selected_stem {
            let b = rect(x + 14., bottom, 217., 32.);
            let response = hit(ui, b, "edit_stem_patch");
            p.rect_filled(b, 7, if response.hovered() { LINE } else { PALE });
            center(
                p,
                b.center(),
                format!("Edit patch {}", stem.patch + 1),
                13.,
                GREEN,
                true,
            );
            if response.clicked() {
                self.open_planner();
                self.planner.fit = false;
                self.choose_patch(Some(stem.patch));
            }
            return;
        }
        for (i, (ico, name, tip)) in [
            (Icon::Rotate, "Rotate", "Rotate 45°  (R)"),
            (Icon::Copy, "Copy", "Place a copy  (Ctrl+D)"),
            (Icon::Trash, "Delete", "Delete object  (Del)"),
        ]
        .into_iter()
        .enumerate()
        {
            let b = rect(x + 10. + i as f32 * 76., bottom, 73., 32.);
            let resp = hit(ui, b, tip).on_hover_text(tip);
            let color = if i == 2 && resp.hovered() {
                Color32::DARK_RED
            } else {
                INK
            };
            p.rect_filled(b, 6, if resp.hovered() { LINE } else { PALE });
            icon(p, b.left_center() + vec2(15., 0.), ico, color);
            left(p, b.left_center() + vec2(28., -0.8), name, 12., color, true);
            if let Some(index) = self.selected
                && self.preview.hovering(&resp)
            {
                self.preview.request = match i {
                    0 => Some(Change::Rotate(index)),
                    2 => Some(Change::Delete(index)),
                    _ => None,
                };
            }
            if resp.clicked() {
                match i {
                    0 => self.rotate(),
                    1 => self.place_copy(),
                    _ => self.remove(),
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plant_cards_keep_names_actions_and_habitats_inside_a_compact_view() {
        let ctx = Context::default();
        let app = Gui::new(&ctx, None);
        let area = rect(50., 70., 480., 300.);
        let cards = ctx.run_ui(Default::default(), |ui| {
            for (i, species) in app.catalog.plants.iter().enumerate() {
                let at = if i % 2 == 0 {
                    area.center_top()
                } else {
                    area.right_bottom()
                };
                app.plant_card(ui.painter(), area, at, species);
            }
        });
        let mut panel = Rect::NOTHING;
        let mut labels = 0;
        for item in cards.shapes {
            match item.shape {
                Shape::Rect(bg) if bg.fill == WHITE => {
                    panel = bg.rect;
                    assert!(area.contains_rect(panel));
                }
                Shape::Text(line) => {
                    assert!(!line.galley.elided);
                    assert!(
                        panel.contains_rect(line.visual_bounding_rect()),
                        "{}",
                        line.galley.text()
                    );
                    labels += 1;
                }
                _ => {}
            }
        }
        assert_eq!(
            labels,
            app.catalog
                .plants
                .iter()
                .map(|p| 3 + usize::from(!p.habitat.is_empty()))
                .sum::<usize>()
        );
    }
}

#[cfg(test)]
mod timing {
    use super::*;

    #[test]
    #[ignore = "local release-mode benchmark, see docs/performance.md"]
    fn rebuild_year() {
        let mut app = Gui::new(&egui::Context::default(), None);
        app.prepare_sample(&std::env::var("MIYAWAKI_VIEW").unwrap_or_default())
            .unwrap();
        let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1085., 718.));
        app.build_scene(rect);
        let mut times = Vec::new();
        for frame in 0..31 {
            app.set_year(6. + frame as f32 * 0.02);
            let start = std::time::Instant::now();
            app.build_scene(rect);
            if frame > 2 {
                times.push(start.elapsed().as_secs_f64() * 1000.);
            }
        }
        times.sort_by(f64::total_cmp);
        println!(
            "{} vertices, CPU scene {:.2} ms median, {:.2} ms p95",
            app.scene.mesh.vertices.len(),
            times[13].midpoint(times[14]),
            times[26]
        );
    }
}
