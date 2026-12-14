//! Edit every path and pond through the same control points. Drafts and drag
//! previews stay outside the park so a gesture costs a single undo step.
use super::*;
use crate::{
    planting::{area, contains},
    terrain::garden::{Kind, Surface, outline},
};
use planner::Drag;

#[derive(Default)]
pub(super) struct Editor {
    pub(super) active: bool,
    pub(super) draft: Option<Surface>,
    pub(super) future: Vec<Point>,
    pub(super) previous: Option<Camera>,
    pub(super) selected: Option<usize>,
    drag: Option<Drag>,
    width_preview: Option<f32>,
}

impl Editor {
    pub(super) fn unfinished(&self) -> bool {
        self.draft.as_ref().is_some_and(|s| !s.points.is_empty())
    }

    pub(super) fn step(&mut self, redo: bool) -> bool {
        let Some(draft) = &mut self.draft else {
            return false;
        };
        let (from, to) = if redo {
            (&mut self.future, &mut draft.points)
        } else {
            (&mut draft.points, &mut self.future)
        };
        if let Some(point) = from.pop() {
            to.push(point);
        }
        true
    }
    pub(super) fn after_history(&mut self, park: &Park) {
        self.select(self.selected.filter(|&i| i < park.surfaces.len()));
    }
    fn select(&mut self, index: Option<usize>) {
        self.selected = index;
        self.drag = None;
        self.width_preview = None;
        self.draft = None;
        self.future.clear();
    }
    fn begin(&mut self, kind: Kind) {
        self.select(None);
        self.draft = Some(Surface {
            kind,
            points: vec![],
            width: 2.,
            closed: kind == Kind::Water,
            smooth: true,
        });
    }
}

fn minimum(s: &Surface) -> usize {
    if s.is_loop() { 3 } else { 2 }
}
fn material(kind: Kind) -> (&'static str, Color32) {
    match kind {
        Kind::Gravel => ("Gravel", Color32::from_rgb(201, 164, 103)),
        Kind::Stone => ("Stone", Color32::from_rgb(144, 139, 123)),
        Kind::Timber => ("Timber", Color32::from_rgb(162, 100, 60)),
        Kind::Water => ("Pond", Color32::from_rgb(49, 144, 153)),
    }
}
fn size(s: &Surface) -> String {
    let points = outline(s);
    if s.kind == Kind::Water {
        return format!("{:.1} m²", area(&points));
    }
    let length = segments(&points, s.is_loop())
        .map(|(a, b)| (a - b).length())
        .sum::<f32>();
    format!("{length:.1} m")
}
fn segments(points: &[Point], closed: bool) -> impl Iterator<Item = (Vec2, Vec2)> {
    points
        .iter()
        .zip(points.iter().cycle().skip(1))
        .take(if closed {
            points.len()
        } else {
            points.len().saturating_sub(1)
        })
        .map(|(&a, &b)| (a.into(), b.into()))
}
fn touches(s: &Surface, at: Point, tolerance: f32) -> bool {
    let path = outline(s);
    if s.kind == Kind::Water && contains(&path, at) {
        return true;
    }
    let reach = if s.kind == Kind::Water {
        tolerance
    } else {
        tolerance.max(s.width / 2.)
    };
    let at = Vec2::from(at);
    segments(&path, s.is_loop()).any(|(a, b)| {
        let d = b - a;
        let t = ((at - a).dot(d) / d.length_sq().max(1e-10)).clamp(0., 1.);
        (at - a - d * t).length_sq() <= reach * reach
    })
}

impl Gui {
    // Sample the same curve as the renderer so a + stays on the path through
    // sharp turns. The last edge belongs only to closed loops and ponds.
    fn ground_handles(&self, r: Rect, s: &Surface) -> Vec<(Drag, Pos2)> {
        let mut handles = Vec::with_capacity(s.points.len() * 2);
        for (i, &point) in s.points.iter().enumerate() {
            handles.push((Drag::Corner(i), self.project(r, point)));
        }
        if s.points.len() == 128 {
            return handles;
        }
        let samples = outline(s);
        let n = s.points.len();
        let edges = if s.is_loop() { n } else { n - 1 };
        let stride = if s.is_loop() {
            samples.len()
        } else {
            samples.len() - 1
        } / edges;
        for i in 0..edges {
            let a = handles[i].1;
            let b = handles[(i + 1) % n].1;
            if a.distance(b) >= 38. {
                let mid = if stride == 1 {
                    a.lerp(b, 0.5)
                } else {
                    self.project(r, samples[i * stride + stride / 2])
                };
                handles.push((Drag::Insert(i + 1), mid));
            }
        }
        handles
    }

    fn ground_handle_at(&self, r: Rect, pos: Pos2) -> Option<Drag> {
        let s = self.park.surfaces.get(self.ground.selected?)?;
        self.ground_handles(r, s)
            .into_iter()
            .filter_map(|(drag, point)| {
                let d = pos.distance_sq(point);
                (d <= 12. * 12.).then_some((drag, d))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|pair| pair.0)
    }

    fn ground_pick(&self, r: Rect, pos: Pos2) -> Option<usize> {
        let at = self.god.ground(r, pos);
        let delta = at.distance(self.god.ground(r, pos + vec2(8., 0.)));
        self.ground
            .selected
            .filter(|&i| touches(&self.park.surfaces[i], [at.x, at.z], delta))
            .or_else(|| self.surface_at([at.x, at.z], delta))
    }

    // At crossings, pick what the designer sees, e.g. a boardwalk over water.
    pub(super) fn surface_at(&self, at: Point, tolerance: f32) -> Option<usize> {
        self.park
            .surfaces
            .iter()
            .enumerate()
            .filter(|(_, s)| touches(s, at, tolerance))
            .max_by(|(_, a), (_, b)| a.kind.height().total_cmp(&b.kind.height()))
            .map(|(i, _)| i)
    }

    fn ground_input(&mut self, ui: &Ui, r: Rect, resp: &Response) {
        let ctx = ui.ctx();
        if resp.secondary_clicked() {
            if self.ground.step(false) {
                return;
            }
            if let Some(i) = self.ground.selected
                && let Some(pos) = resp.hover_pos()
                && let Some(Drag::Corner(j)) = self.ground_handle_at(r, pos)
            {
                let mut s = self.park.surfaces[i].clone();
                s.points.remove(j);
                self.commit_ground(ctx, s, Some(i));
            } else {
                self.ground.select(None);
            }
            return;
        }
        if resp.drag_started_by(PointerButton::Primary)
            && self.ground.draft.is_none()
            && !ui.input(|i| i.modifiers.shift)
            && let Some(pos) = ui.input(|i| i.pointer.press_origin())
        {
            self.ground.drag = self.ground_handle_at(r, pos);
            if self.ground.drag.is_none()
                && let Some(i) = self.ground_pick(r, pos)
            {
                self.ground.select(Some(i));
                self.ground.drag = Some(Drag::Move {
                    origin: self.location(r, pos),
                    copy: ui.input(|i| i.modifiers.command),
                });
            }
        }
        if resp.drag_stopped_by(PointerButton::Primary)
            && let (Some(i), Some(drag), Some(pos)) = (
                self.ground.selected,
                self.ground.drag.take(),
                resp.interact_pointer_pos(),
            )
        {
            let mut s = self.park.surfaces[i].clone();
            self.transform(&mut s.points, drag, self.location(r, pos));
            let copy = matches!(drag, Drag::Move { copy: true, .. });
            self.commit_ground(ctx, s, (!copy).then_some(i));
        }
        if resp.clicked()
            && let Some(pos) = resp.hover_pos()
        {
            let at = self.god.ground(r, pos);
            let point = [at.x, at.z];
            if let Some(s) = self.ground.draft.as_ref() {
                if s.points.len() >= minimum(s)
                    && (resp.double_clicked()
                        || (s.is_loop() && self.project(r, s.points[0]).distance(pos) < 11.))
                {
                    self.finish_ground(ctx);
                } else if !self.park.site.contains(point) {
                    self.notify(ctx, "Place each point inside the site.");
                } else if s.points.len() >= 128 {
                    self.notify(ctx, "Maximum of 128 points reached. Press Enter to finish.");
                } else if s.points.last() != Some(&point)
                    && let Some(s) = &mut self.ground.draft
                {
                    self.ground.future.clear();
                    s.points.push(point);
                }
            } else if self.ground_handle_at(r, pos).is_none() {
                self.ground.select(self.ground_pick(r, pos));
            }
            ctx.request_repaint();
        }
    }

    pub(super) fn ground_map(&mut self, ui: &Ui, r: Rect, resp: &Response) {
        let measuring = self.scale.dimensions && ui.input(|i| i.modifiers.alt);
        if !measuring || self.ground.drag.is_some() {
            self.ground_input(ui, r, resp);
        }
        let p = ui.painter().with_clip_rect(r);
        let cursor = resp.hover_pos().or_else(|| resp.interact_pointer_pos());
        let draft = self.ground.draft.is_some();
        let mut hint = if draft {
            "Click to place points   ·   Enter to finish   ·   Esc cancels"
        } else if self.park.surfaces.is_empty() {
            "Choose Draw path or Draw pond to start"
        } else {
            "Click a shape to edit   ·   Right-drag to pan"
        };
        if let Some(mut surface) = self
            .ground
            .draft
            .clone()
            .or_else(|| self.ground.selected.map(|i| self.park.surfaces[i].clone()))
        {
            if let Some(Change::Surface(_, candidate)) = &self.preview.request {
                surface = candidate.clone();
            }
            if let Some(Change::RemoveSurface(_)) = self.preview.request
                && self.preview.displayed(&self.scene).is_some()
            {
                return;
            }
            let preview =
                draft || self.ground.drag.is_some() || self.ground.width_preview.is_some();
            if !draft {
                hint = "Drag the shape to move   ·   Ctrl-drag to copy";
            }
            if let Some(pos) = cursor
                && !measuring
            {
                if draft {
                    let at = self.god.ground(r, pos);
                    if self.park.site.contains([at.x, at.z]) {
                        ui.ctx().set_cursor_icon(CursorIcon::Crosshair);
                        surface.points.push([at.x, at.z]);
                    }
                } else if let Some(drag) = self.ground.drag {
                    self.transform(&mut surface.points, drag, self.location(r, pos));
                    ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
                } else if let Some(handle) = self.ground_handle_at(r, pos) {
                    hint = match handle {
                        Drag::Insert(_) => "Drag + to add a point",
                        _ => "Drag to reshape   ·   Right-click to remove",
                    };
                    ui.ctx().set_cursor_icon(CursorIcon::Grab);
                }
            }
            let line = if surface.is_loop() && surface.points.len() >= 3 {
                Shape::closed_line
            } else {
                Shape::line
            };
            let pts: Vec<_> = outline(&surface)
                .into_iter()
                .map(|pt| self.project(r, pt))
                .collect();
            if pts.len() > 1 {
                if preview && surface.kind != Kind::Water {
                    let width = self.ground.width_preview.unwrap_or(surface.width);
                    let pixels = self
                        .project(r, [0., 0.])
                        .distance(self.project(r, [width, 0.]));
                    p.add(line(
                        pts.clone(),
                        Stroke::new(pixels, material(surface.kind).1.gamma_multiply(0.55)),
                    ));
                }
                p.add(line(
                    pts.clone(),
                    Stroke::new(4.5, Color32::from_black_alpha(120)),
                ));
                p.add(line(
                    pts,
                    Stroke::new(2.4, Color32::from_rgb(255, 244, 161)),
                ));
            }
            if draft {
                for pt in surface.points {
                    p.circle(self.project(r, pt), 5., WHITE, Stroke::new(1.7, GREEN));
                }
            } else {
                for (drag, pos) in self.ground_handles(r, &surface) {
                    if matches!(drag, Drag::Corner(_)) {
                        p.circle(pos, 5., WHITE, Stroke::new(1.7, GREEN));
                    } else if !preview {
                        p.circle(pos, 7., GREEN, Stroke::new(1.2, WHITE));
                        for axis in [vec2(3.2, 0.), vec2(0., 3.2)] {
                            p.line_segment([pos - axis, pos + axis], Stroke::new(1.4, WHITE));
                        }
                    }
                }
            }
        }
        if self.preview.request.is_some() {
            return;
        }
        if !measuring {
            let badge = Rect::from_center_size(r.center_bottom() - vec2(0., 30.), vec2(396., 34.));
            p.rect_filled(badge, 17, Color32::from_black_alpha(150));
            center(&p, badge.center(), hint, 13., WHITE, true);
        }
    }
}

fn button(ui: &Ui, r: Rect, name: &str, primary: bool) -> Response {
    let resp = hit(ui, r, ("surface", name));
    let fill = match (primary, resp.hovered()) {
        (true, true) => INK,
        (true, false) => GREEN,
        (false, true) => LINE,
        _ => TINT,
    };
    ui.painter().rect_filled(r, 8, fill);
    center(
        ui.painter(),
        r.center(),
        name,
        13.4,
        if primary { WHITE } else { GREEN },
        true,
    );
    resp
}

impl Gui {
    pub(super) fn save_ground_draft(&self, storage: &mut dyn eframe::Storage) {
        if let Some(s) = &self.ground.draft
            && !s.points.is_empty()
        {
            eframe::set_value(storage, "ground_draft", s);
        } else {
            storage.remove_string("ground_draft");
        }
    }

    pub(super) fn resume_ground_draft(&mut self, storage: &dyn eframe::Storage) {
        if !self.planner.active
            && let Some(s) = eframe::get_value::<Surface>(storage, "ground_draft")
            && (1..=128).contains(&s.points.len())
            && s.points.iter().all(|&at| self.park.site.contains(at))
            && (0.5..=12.).contains(&s.width)
        {
            self.open_ground();
            self.ground.select(None);
            self.ground.draft = Some(s);
        }
    }

    pub(super) fn open_ground(&mut self) {
        if self.ground.active {
            return;
        }
        self.change_view(false);
        self.scale.ruler = None;
        self.ground = Editor {
            active: true,
            previous: Some(self.god),
            selected: self
                .park
                .surfaces
                .iter()
                .position(|s| s.kind != Kind::Water)
                .or_else(|| (!self.park.surfaces.is_empty()).then_some(0)),
            ..Default::default()
        };
        self.planner.fit = true;
        self.playing = false;
    }
    pub(super) fn close_ground(&mut self) {
        if let Some(cam) = self.ground.previous {
            self.god = cam;
        }
        self.ground = Default::default();
    }
    fn commit_ground(&mut self, ctx: &Context, surface: Surface, index: Option<usize>) {
        let mut next = self.park.clone();
        let k = index.unwrap_or(next.surfaces.len());
        if let Some(i) = index {
            if next.surfaces[i] == surface {
                return;
            }
            next.surfaces[i] = surface;
        } else {
            next.surfaces.push(surface);
        }
        if let Err(e) = next.validate(&self.catalog) {
            self.notify(ctx, e);
            return;
        }
        self.edit();
        self.park = next;
        self.ground.select(Some(k));
        ctx.request_repaint();
    }
    fn delete_ground(&mut self, ctx: &Context) {
        if let Some(i) = self.ground.selected {
            self.edit();
            self.park.surfaces.remove(i);
            self.ground.select(None);
            ctx.request_repaint();
        }
    }
    fn finish_ground(&mut self, ctx: &Context) {
        if let Some(draft) = &self.ground.draft {
            if draft.points.len() < minimum(draft) {
                self.notify(
                    ctx,
                    format!(
                        "Place at least {} points on the site to finish.",
                        minimum(draft)
                    ),
                );
            } else {
                self.commit_ground(ctx, draft.clone(), None);
            }
        }
    }
    pub(super) fn ground_keys(&mut self, ctx: &Context) {
        let key = |k| ctx.input(|i| i.key_pressed(k));
        if key(Key::Escape) {
            if self.ground.drag.is_some() {
                self.ground.drag = None;
            } else if self.ground.draft.is_some() {
                self.ground.select(None);
            } else {
                self.close_ground();
            }
        } else if self.ground.draft.is_some() {
            if key(Key::Enter) {
                self.finish_ground(ctx);
            } else if key(Key::Backspace) {
                self.ground.step(false);
            }
        } else if key(Key::Delete) {
            self.delete_ground(ctx);
        }
    }

    pub(super) fn ground_panel(&mut self, ui: &mut Ui, r: Rect) {
        let p = ui.painter().clone();
        let x = r.left() + 17.;
        let y = r.top();
        let w = r.width() - 34.;
        let half = (w - 6.) / 2.;
        let ctx = ui.ctx().clone();
        p.line_segment([r.right_top(), r.right_bottom()], Stroke::new(1., LINE));
        left(&p, pos2(x, y + 29.), "Paths & ponds", 20., INK, true);
        if tool(
            ui,
            rect(x + w - 30., y + 14., 30., 30.),
            Icon::Close,
            "Return to God view  (Esc)",
            false,
        ) {
            if !self.unfinished_patch(&ctx) {
                self.close_ground();
            }
            return;
        }
        let first = rect(x, y + 54., half, 36.);
        let second = first.translate(vec2(half + 6., 0.));
        let mut editing = if let Some(s) = self.ground.draft.clone() {
            if self
                .preview
                .choice(&button(ui, first, "Finish  ·  Enter", true), || {
                    Change::Surface(None, s.clone())
                })
            {
                self.finish_ground(&ctx);
                return;
            }
            if button(ui, second, "Cancel", false).clicked() {
                self.ground.select(None);
                return;
            }
            let n = s.points.len();
            p.rect_filled(rect(x, y + 108., w, 106.), 10, PALE);
            let heading = if s.kind == Kind::Water {
                "Drawing pond"
            } else {
                "Drawing path"
            };
            left(&p, pos2(x + 12., y + 128.), heading, 15., INK, true);
            let progress = if n < minimum(&s) {
                format!("Click the map to add {} more.", minimum(&s) - n)
            } else {
                format!("{n} points   ·   {}", size(&s))
            };
            left(&p, pos2(x + 12., y + 153.), progress, 13., GREEN, true);
            left(
                &p,
                pos2(x + 12., y + 177.),
                "Right-click to undo a point.",
                13.,
                MUTED,
                false,
            );
            left(
                &p,
                pos2(x + 12., y + 195.),
                "Press Enter when done.",
                13.,
                MUTED,
                false,
            );
            s
        } else {
            let path = button(ui, first, "+  Draw path", true).clicked();
            let water = button(ui, second, "+  Draw pond", false).clicked();
            if path || water {
                self.ground
                    .begin(if water { Kind::Water } else { Kind::Gravel });
                ctx.request_repaint();
                return;
            }
            if self.park.surfaces.is_empty() {
                left(
                    &p,
                    pos2(x, y + 125.),
                    "Start with a path or pond",
                    15.,
                    INK,
                    true,
                );
                for (i, t) in [
                    "Click to place points on the map.",
                    "Press Enter to finish drawing.",
                    "Generated plants avoid these areas.",
                ]
                .into_iter()
                .enumerate()
                {
                    left(&p, pos2(x, y + 154. + i as f32 * 21.), t, 13., MUTED, false);
                }
                return;
            }
            left(&p, pos2(x, y + 117.), "On this site", 14., INK, true);
            let list = rect(x, y + 136., w, (r.height() - 462.).max(60.));
            let mut child = ui.new_child(UiBuilder::new().id_salt("grounds").max_rect(list));
            ScrollArea::vertical().show(&mut child, |ui| {
                for (i, s) in self.park.surfaces.iter().enumerate() {
                    let (row, resp) =
                        ui.allocate_exact_size(vec2(ui.available_width(), 34.), Sense::click());
                    let resp = resp.on_hover_cursor(CursorIcon::PointingHand);
                    if resp.clicked() {
                        self.ground.select(Some(i));
                    }
                    let selected = self.ground.selected == Some(i);
                    if !ui.is_rect_visible(row) {
                        continue;
                    }
                    let p = ui.painter();
                    if selected || resp.hovered() {
                        p.rect_filled(row, 8, if selected { TINT } else { PALE });
                    }
                    let (name, color) = material(s.kind);
                    let title = if s.kind == Kind::Water {
                        name.to_string()
                    } else {
                        format!("{name} path")
                    };
                    p.circle_filled(row.left_center() + vec2(13., 0.), 5., color);
                    left(
                        p,
                        row.left_center() + vec2(26., 0.),
                        format!("{:02}   {title}", i + 1),
                        13.3,
                        if selected { GREEN } else { INK },
                        selected,
                    );
                    label(
                        p,
                        row.right_center() - vec2(10., 0.),
                        size(s),
                        12.,
                        MUTED,
                        false,
                        Align2::RIGHT_CENTER,
                    );
                }
            });
            let Some(i) = self.ground.selected else {
                left(
                    &p,
                    pos2(x, list.bottom() + 28.),
                    "Select a path or pond to edit it.",
                    13.,
                    MUTED,
                    false,
                );
                return;
            };
            self.park.surfaces[i].clone()
        };

        let top = if self.ground.draft.is_some() {
            y + 236.
        } else {
            r.bottom() - 313.
        };
        p.line_segment([pos2(x, top), pos2(x + w, top)], Stroke::new(1., LINE));
        let water = editing.kind == Kind::Water;
        let title = if water { "Pond shape" } else { "Path material" };
        left(&p, pos2(x, top + 24.), title, 15., INK, true);
        if let Some(index) = self.ground.selected
            && self.preview.choice(
                &tool_response(
                    ui,
                    rect(x + w - 32., top + 7., 32., 32.),
                    Icon::Trash,
                    "Delete selected shape",
                    false,
                ),
                || Change::RemoveSurface(index),
            )
        {
            self.delete_ground(&ctx);
            return;
        }
        let selected = self.ground.selected;
        let mut option = |response: Response, edit: &mut Surface, update: &dyn Fn(&mut Surface)| {
            let hovering = self.preview.hovering(&response);
            if response.clicked() {
                update(edit);
            } else if hovering {
                let mut next = edit.clone();
                update(&mut next);
                if next != *edit {
                    self.preview.request = Some(Change::Surface(selected, next));
                }
            }
        };
        let mut row = top + 48.;
        if !water {
            let b = (w - 10.) / 3.;
            for (i, k) in [Kind::Gravel, Kind::Stone, Kind::Timber]
                .into_iter()
                .enumerate()
            {
                let area = rect(x + i as f32 * (b + 5.), row, b, 32.);
                option(
                    button(ui, area, material(k).0, k == editing.kind),
                    &mut editing,
                    &|s| s.kind = k,
                );
            }
            row += 44.;
            left(&p, pos2(x, row + 16.), "Width", 13.5, INK, true);
            let track = rect(x + 58., row, w - 58., 32.);
            for (at, icon, tip, delta) in [
                (track.left(), Icon::Minus, "Narrow path by 10 cm", -0.1),
                (track.right() - 32., Icon::Plus, "Widen path by 10 cm", 0.1),
            ] {
                let response = tool_response(ui, rect(at, row, 32., 32.), icon, tip, false);
                option(response, &mut editing, &|s| {
                    s.width = (s.width + delta).clamp(0.5, 12.)
                });
            }
            let mut value = self.ground.width_preview.unwrap_or(editing.width);
            let mut child = ui.new_child(
                UiBuilder::new()
                    .id_salt("path_width")
                    .max_rect(track.shrink2(vec2(34., 0.))),
            );
            child.style_mut().visuals.widgets.inactive.weak_bg_fill = PALE;
            let resp = child
                .add_sized(
                    child.available_size(),
                    DragValue::new(&mut value)
                        .range(0.5..=12.)
                        .speed(0.05)
                        .min_decimals(1)
                        .max_decimals(2)
                        .suffix(" m")
                        .update_while_editing(false),
                )
                .on_hover_text("Drag to adjust or click to type metres");
            if resp.changed() {
                self.ground.width_preview = Some(value);
            }
            if !resp.dragged()
                && let Some(width) = self.ground.width_preview.take()
            {
                editing.width = width;
            }
            row += 44.;
            for (left, name, closed) in [(x, "Open", false), (x + half + 6., "Closed loop", true)] {
                option(
                    button(
                        ui,
                        rect(left, row, half, 32.),
                        name,
                        editing.closed == closed,
                    ),
                    &mut editing,
                    &|s| s.closed = closed,
                );
            }
            row += 39.;
        }
        for (left, name, smooth) in [(x, "Straight", false), (x + half + 6., "Smooth", true)] {
            option(
                button(
                    ui,
                    rect(left, row, half, 32.),
                    name,
                    editing.smooth == smooth,
                ),
                &mut editing,
                &|s| s.smooth = smooth,
            );
        }
        if self.ground.draft.is_some() {
            self.ground.draft = Some(editing);
        } else if let Some(i) = self.ground.selected {
            left(
                &p,
                pos2(x, row + 58.),
                "Drag points to reshape. Zoom for +.",
                13.,
                MUTED,
                false,
            );
            left(
                &p,
                pos2(x, row + 78.),
                "Right-click a point to remove it.",
                13.,
                MUTED,
                false,
            );
            if self.park.surfaces[i] != editing {
                self.commit_ground(&ctx, editing, Some(i));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gui::tests::{Harness, Memory};

    fn editor() -> Harness {
        let mut t = Harness::new();
        t.gui.open_ground();
        t.frame(vec![]);
        t.frame(vec![]);
        t
    }

    #[test]
    fn restart_recovers_points_and_material_without_committing_the_path() {
        let mut t = editor();
        t.click(80., 138.);
        t.click(219., 365.);
        t.click(530., 307.);
        t.click(670., 415.);
        assert_eq!(t.gui.ground.draft.as_ref().unwrap().kind, Kind::Timber);
        let mut store = Memory::default();
        eframe::App::save(&mut t.gui, &mut store);
        let mut resumed = Gui::new(&Context::default(), Some(&store));
        assert!(resumed.ground.active && resumed.ground.unfinished());
        assert_eq!(resumed.ground.draft, t.gui.ground.draft);
        assert!(resumed.park.surfaces.is_empty());
        resumed.finish_ground(&Context::default());
        eframe::App::save(&mut resumed, &mut store);
        let finished = Gui::new(&Context::default(), Some(&store));
        assert!(!finished.ground.active);
        assert_eq!(finished.park.surfaces.len(), 1);
        assert_eq!(finished.park.surfaces.first(), t.gui.ground.draft.as_ref());
    }

    #[test]
    fn draw_reshape_material_width_remove_and_restore_path() {
        let mut t = editor();
        t.click(80., 138.);
        t.click(513., 312.);
        t.click(759., 312.);
        assert!(t.gui.ground.unfinished());
        t.key(Key::Enter, true);
        t.key(Key::Enter, false);
        assert_eq!(t.gui.park.surfaces.len(), 1);
        assert_eq!(t.gui.park.surfaces[0].kind, Kind::Gravel);
        let timber = t.hover_preview(218., 518.);
        assert_eq!(t.gui.park.surfaces[0].kind, Kind::Gravel);
        assert!(timber.mesh.vertices != t.gui.scene.mesh.vertices);
        t.click(218., 518.);
        assert!(timber.mesh.vertices == t.gui.scene.mesh.vertices);
        assert_eq!(t.gui.park.surfaces[0].kind, Kind::Timber);
        t.click(246., 564.);
        assert_eq!(t.gui.park.surfaces[0].width, 2.1);
        let original = t.gui.park.clone();
        t.pointer(636., 312., true);
        t.frame(vec![Event::PointerMoved(pos2(636., 435.))]);
        t.pointer(636., 435., false);
        assert_eq!(t.gui.park.surfaces[0].points.len(), 3);
        t.gui.step(false);
        assert_eq!(t.gui.park, original);
        t.gui.step(true);
        t.click(203., 607.);
        assert!(t.gui.park.surfaces[0].closed);
        t.key(Key::Delete, true);
        assert!(t.gui.park.surfaces.is_empty());
        t.gui.step(false);
        assert!(t.gui.park.surfaces[0].closed);
    }

    #[test]
    fn pond_draft_undo_uses_only_points_and_escape_keeps_the_park() {
        let mut t = editor();
        t.click(202., 138.);
        t.click(500., 320.);
        t.click(741., 320.);
        t.click(623., 441.);
        t.gui.step(false);
        assert_eq!(t.gui.ground.draft.as_ref().unwrap().points.len(), 2);
        t.gui.step(true);
        t.click(70., 138.);
        assert_eq!(t.gui.park.surfaces[0].kind, Kind::Water);
        let original = t.gui.park.clone();
        t.click(80., 138.);
        t.click(745., 345.);
        t.click(563., 31.);
        assert!(t.gui.ground.unfinished());
        t.key(Key::Escape, true);
        assert!(!t.gui.ground.unfinished());
        assert!(t.gui.ground.active);
        assert_eq!(t.gui.park, original);
    }
}
