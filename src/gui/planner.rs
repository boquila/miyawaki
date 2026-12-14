use super::*;
use crate::planting::{self, area, contains, rectangle};
use glam::vec3;

mod panel;

#[derive(Clone, Copy)]
pub(super) enum Drag {
    Corner(usize),
    Move { origin: Point, copy: bool },
}

pub(super) struct Planner {
    pub active: bool,
    pub fit: bool,
    pub drawing: bool,
    pub templates: Vec<Recipe>,
    pub custom: Vec<Recipe>,
    pub(super) recipe: Recipe,
    selected: Option<usize>,
    points: Vec<Point>,
    pub drag: Option<Drag>,
    box_start: Option<Point>,
    naming: Option<String>,
}
impl Planner {
    pub fn new(
        c: &Catalog,
        storage: Option<&dyn eframe::Storage>,
        message: &mut Option<(String, f64)>,
    ) -> Self {
        let templates = planting::templates(c).unwrap_or_else(|e| {
            *message = Some((format!("Check planting templates. {e}"), 14.));
            vec![Recipe {
                name: "Custom mix".into(),
                density: 0.1,
                cluster_m: 0.,
                mix: c
                    .plants
                    .first()
                    .map(|s| vec![(s.id.clone(), 1)])
                    .unwrap_or_default(),
            }]
        });
        let custom = storage
            .and_then(|s| eframe::get_value::<Vec<Recipe>>(s, "custom"))
            .unwrap_or_default();
        Self {
            recipe: templates[0].clone(),
            templates,
            custom,
            fit: false,
            active: false,
            drawing: false,
            selected: None,
            points: vec![],
            drag: None,
            box_start: None,
            naming: None,
        }
    }
    pub fn reload(&mut self, templates: Vec<Recipe>, c: &Catalog) {
        self.templates = templates;
        if self.selected.is_none() && (self.recipe.validate(c).is_err() || !self.drawing) {
            self.recipe = self.templates[0].clone();
        }
    }
    pub fn reset(&mut self) {
        self.points.clear();
        self.drawing = false;
        self.drag = None;
        self.box_start = None;
    }
    pub fn close(&mut self) {
        self.reset();
        self.selected = None;
        self.active = false;
        self.naming = None;
    }
}
pub fn quantity(n: usize) -> String {
    if n >= 1000 {
        format!("{},{:03}", quantity(n / 1000), n % 1000)
    } else {
        n.to_string()
    }
}
fn surface(a: f32) -> String {
    if a >= 10000. {
        format!("{:.2} ha", a / 10000.)
    } else {
        format!("{a:.1} m²")
    }
}
pub fn example() -> Result<Park, String> {
    serde_json::from_str::<Design>(include_str!("../../data/reserva-central.json"))
        .map(|d| d.park)
        .map_err(|e| format!("Invalid example file. {e}"))
}
impl Gui {
    pub(super) fn fit_view(&mut self, r: Rect) {
        if !self.planner.active {
            self.god = Camera::fit(self.park.site);
            return;
        }
        let site = self.park.site;
        let mut cam = Camera {
            yaw: 0.,
            tilt: 1.569,
            focus: glam::Vec3::ZERO,
            ..Default::default()
        };
        let pixels = ((r.width() - 160.) / site.width).min((r.height() - 188.) / site.depth);
        cam.zoom = cam.height(r) * pixels / r.height();
        cam.focus.x = 16. / pixels;
        cam.focus.z = -14. / pixels;
        self.god = cam;
    }
    pub(super) fn open_planner(&mut self) {
        self.scale.ruler = None;
        self.cancel();
        self.comparison = None;
        self.planner.active = true;
        self.planner.fit = true;
        self.planner.reset();
        self.playing = false;
    }
    pub(super) fn choose_patch(&mut self, i: Option<usize>) {
        self.planner.reset();
        self.planner.selected = i.filter(|&j| j < self.park.patches.len());
        if let Some(j) = self.planner.selected {
            self.planner.recipe = self.park.patches[j].recipe.clone();
        }
    }
    fn commit_patch(&mut self, ctx: &Context, patch: Patch, index: Option<usize>) {
        let mut next = self.park.clone();
        let k = index.unwrap_or(next.patches.len());
        if index.is_some() {
            next.patches[k] = patch;
        } else {
            next.patches.push(patch);
        }
        if let Err(e) = next.validate(&self.catalog) {
            self.notify(ctx, e);
            return;
        }
        self.edit();
        self.park = next;
        self.choose_patch(Some(k));
        self.plan.sync(&self.park, &self.catalog);
        ctx.request_repaint();
    }
    fn add_patch(&mut self, ctx: &Context, points: Vec<Point>) {
        let seed = 381729u32.wrapping_mul(self.park.patches.len() as u32 + 1);
        self.commit_patch(
            ctx,
            Patch {
                prior_spacing: None,
                swaps: Default::default(),
                points,
                recipe: self.planner.recipe.clone(),
                seed,
            },
            None,
        );
    }
    fn remove_patch(&mut self) {
        if let Some(i) = self.planner.selected {
            self.edit();
            self.park.patches.remove(i);
            self.choose_patch(None);
        }
    }
    pub(super) fn planner_keys(&mut self, ctx: &Context) {
        if self.planner.naming.is_some() {
            return;
        }
        if self.planner.drawing {
            if ctx.input(|i| i.key_pressed(Key::Enter)) {
                self.add_patch(ctx, self.planner.points.clone());
            }
            if ctx.input(|i| i.key_pressed(Key::Backspace)) {
                self.planner.points.pop();
            }
        } else if ctx.input(|i| i.key_pressed(Key::Delete)) {
            self.remove_patch();
        }
    }
    fn project(&self, r: Rect, [x, z]: Point) -> Pos2 {
        self.god.screen(r, vec3(x, 0., z))
    }
    fn location(&self, r: Rect, pos: Pos2) -> Point {
        let at = self.god.ground(r, pos);
        let s = self.park.site;
        [at.x.clamp(-s.x(), s.x()), at.z.clamp(-s.z(), s.z())]
    }
    fn badge(&self, points: &[Point], r: Rect, active: bool) -> Rect {
        let at = points
            .iter()
            .fold(Vec2::ZERO, |acc, &pt| acc + self.project(r, pt).to_vec2())
            / points.len() as f32;
        Rect::from_center_size(
            at.to_pos2(),
            if active {
                vec2(98., 28.)
            } else {
                vec2(27., 27.)
            },
        )
    }
    fn transform(&self, points: &mut [Point], drag: Drag, end: Point) {
        match drag {
            Drag::Corner(j) => points[j] = end,
            Drag::Move { origin, .. } => {
                for k in 0..2 {
                    let bound = [self.park.site.x(), self.park.site.z()][k];
                    let mut delta = end[k] - origin[k];
                    for p in points.iter() {
                        delta = delta.clamp(-bound - p[k], bound - p[k]);
                    }
                    for p in points.iter_mut() {
                        p[k] = (p[k] + delta).clamp(-bound, bound);
                    }
                }
            }
        }
    }
    pub(super) fn planner_input(&mut self, ui: &Ui, r: Rect, resp: &Response) {
        let ctx = ui.ctx();
        if resp.secondary_clicked() {
            self.choose_patch(None);
            return;
        }
        if resp.drag_started_by(PointerButton::Primary)
            && !ui.input(|i| i.modifiers.shift)
            && let Some(origin) = ui.input(|i| i.pointer.press_origin())
        {
            if self.planner.drawing && self.planner.points.is_empty() {
                self.planner.box_start = Some(self.location(r, origin));
            } else if !self.planner.drawing
                && let Some(i) = self.planner.selected
            {
                self.planner.drag = self.park.patches[i]
                    .points
                    .iter()
                    .position(|&a| self.project(r, a).distance(origin) < 12.)
                    .map(Drag::Corner);
                if self.planner.drag.is_none()
                    && self
                        .badge(&self.park.patches[i].points, r, true)
                        .contains(origin)
                {
                    self.planner.drag = Some(Drag::Move {
                        origin: self.location(r, origin),
                        copy: ui.input(|i| i.modifiers.command),
                    });
                }
            }
        }
        if resp.drag_stopped_by(PointerButton::Primary) {
            let end = resp.interact_pointer_pos().map(|v| self.location(r, v));
            if let Some(a) = self.planner.box_start.take()
                && let Some(b) = end
            {
                self.add_patch(ctx, rectangle(a, b));
            }
            if let (Some(i), Some(j), Some(end)) =
                (self.planner.selected, self.planner.drag.take(), end)
            {
                let mut patch = self.park.patches[i].clone();
                self.transform(&mut patch.points, j, end);
                if patch == self.park.patches[i] {
                    return;
                }
                let copy = matches!(j, Drag::Move { copy: true, .. });
                if copy {
                    patch.swaps.clear();
                    patch.seed = patch
                        .seed
                        .wrapping_add(self.park.patches.len() as u32 * 7919);
                }
                self.commit_patch(ctx, patch, (!copy).then_some(i));
            }
        }
        if resp.clicked()
            && let Some(pos) = resp.hover_pos()
        {
            let at = self.location(r, pos);
            if self.planner.drawing {
                if self.planner.points.len() >= 3
                    && (self.project(r, self.planner.points[0]).distance(pos) < 11.
                        || resp.double_clicked()
                        || resp.triple_clicked())
                {
                    self.add_patch(ctx, self.planner.points.clone());
                } else if self.planner.points.last() != Some(&at) && self.planner.points.len() < 128
                {
                    self.planner.points.push(at);
                }
            } else {
                let raw = self.god.ground(r, pos);
                if (resp.double_clicked() || resp.triple_clicked())
                    && self.park.site.contains([raw.x, raw.z])
                {
                    self.planner.close();
                    self.god = Camera {
                        focus: raw + glam::Vec3::Y * 1.05,
                        ..Camera::default()
                    };
                    return;
                }
                self.choose_patch(
                    self.park
                        .patches
                        .iter()
                        .rposition(|b| contains(&b.points, [raw.x, raw.z])),
                );
            }
            ctx.request_repaint();
        }
    }
    pub(super) fn draw_patches(&self, ui: &Ui, r: Rect, cursor: Option<Pos2>) {
        let p = ui.painter().with_clip_rect(r);
        let cursor = cursor.or_else(|| {
            ui.input(|i| i.pointer.interact_pos())
                .filter(|_| self.planner.drag.is_some() || self.planner.box_start.is_some())
        });
        let outline = |points: &[Point], active: bool, closed: bool| {
            let pts: Vec<_> = points.iter().map(|&a| self.project(r, a)).collect();
            if pts.len() > 1 {
                let line = if closed {
                    Shape::closed_line
                } else {
                    Shape::line
                };
                p.add(line(
                    pts.clone(),
                    Stroke::new(
                        if active { 4.5 } else { 2.8 },
                        Color32::from_black_alpha(85),
                    ),
                ));
                p.add(line(
                    pts.clone(),
                    Stroke::new(
                        if active { 2.5 } else { 1.4 },
                        if active {
                            Color32::from_rgb(255, 244, 161)
                        } else {
                            WHITE
                        },
                    ),
                ));
            }
            if active {
                for pos in pts {
                    p.circle_filled(pos, 5., WHITE);
                    p.circle_stroke(pos, 5., Stroke::new(1.7, GREEN));
                    if cursor.is_some_and(|q| q.distance(pos) < 10.) {
                        ui.ctx().set_cursor_icon(CursorIcon::Grab);
                    }
                }
            }
        };
        for (i, b) in self.park.patches.iter().enumerate() {
            let active = Some(i) == self.planner.selected;
            let mut pts = b.points.clone();
            if active
                && let Some(j) = self.planner.drag
                && let Some(pos) = cursor
            {
                self.transform(&mut pts, j, self.location(r, pos))
            }
            outline(&pts, active, true);
            if active {
                self.patch_dimensions(&p, r, &pts, true);
            }
            let badge = self.badge(&pts, r, active);
            let at = badge.center();
            if active && cursor.is_some_and(|q| badge.contains(q)) {
                ui.ctx().set_cursor_icon(CursorIcon::Grab);
                let tip = Rect::from_center_size(at - vec2(0., 35.), vec2(200., 26.));
                p.rect_filled(tip, 6, INK);
                center(
                    &p,
                    tip.center(),
                    "Drag to move   ·   Ctrl-drag to copy",
                    12.,
                    WHITE,
                    true,
                );
            }
            let text = if active {
                format!("{}   ·   {}", i + 1, surface(area(&pts)))
            } else {
                (i + 1).to_string()
            };
            p.rect(
                badge,
                9,
                if active { GREEN } else { INK },
                Stroke::new(1.4, WHITE),
                StrokeKind::Inside,
            );
            center(&p, at, text, 12., WHITE, true);
        }
        if self.planner.drawing {
            let mut pts = self.planner.points.clone();
            if let Some(pos) = cursor {
                ui.ctx().set_cursor_icon(CursorIcon::Crosshair);
                let at = self.location(r, pos);
                if let Some(a) = self.planner.box_start {
                    pts = rectangle(a, at)
                } else {
                    pts.push(at);
                }
                if pts.len() >= 3 {
                    let a = area(&pts);
                    let text = format!(
                        "{}   ·   ≈ {} plants",
                        surface(a),
                        quantity((a * self.planner.recipe.density).round() as usize)
                    );
                    let x = pos.x.clamp(r.left() + 98., r.right() - 98.);
                    let b = rect(x - 94., pos.y - 45., 188., 28.);
                    p.rect_filled(b, 7, INK);
                    center(&p, b.center(), text, 12., WHITE, true);
                }
            }
            outline(&pts, true, pts.len() > 2);
            self.patch_dimensions(&p, r, &pts, pts.len() > 2);
        }
    }
}
