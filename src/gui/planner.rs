use super::*;
use crate::planting::{self, area, contains, rectangle};
use glam::vec3;

mod panel;

#[derive(Clone, Copy)]
pub(super) enum Drag {
    Corner(usize),
    Insert(usize),
    Move { origin: Point, copy: bool },
}

// Hit testing and drawing use the same projected handles, including the
// closing edge. Leave enough room to grab either end of a short segment.
fn handles(points: &[Pos2]) -> impl Iterator<Item = (Drag, Pos2)> + '_ {
    let corners = points
        .iter()
        .enumerate()
        .map(|(i, &p)| (Drag::Corner(i), p));
    let edges = points
        .iter()
        .copied()
        .zip(points.iter().copied().cycle().skip(1))
        .enumerate()
        .filter(|&(_, (a, b))| points.len() < 128 && a.distance(b) >= 38.)
        .map(|(i, (a, b))| (Drag::Insert(i + 1), a.lerp(b, 0.5)));
    corners.chain(edges)
}

fn handle_at(points: &[Pos2], pos: Pos2) -> Option<Drag> {
    handles(points)
        .filter_map(|(kind, p)| {
            let d = p.distance_sq(pos);
            (d < 12. * 12.).then_some((kind, d))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(kind, _)| kind)
}

pub(super) struct Planner {
    pub(super) previous_view: Option<Camera>,
    pub active: bool,
    pub fit: bool,
    pub drawing: bool,
    pub templates: Vec<Recipe>,
    pub custom: Vec<Recipe>,
    pub(super) recipe: Recipe,
    pub(super) selected: Option<usize>,
    pub(super) points: Vec<Point>,
    pub(super) future: Vec<Point>,
    pub drag: Option<Drag>,
    box_start: Option<Point>,
    pub(super) naming: Option<String>,
    species_filter: Option<String>,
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
            previous_view: None,
            recipe: templates[0].clone(),
            templates,
            custom,
            fit: false,
            active: false,
            drawing: false,
            selected: None,
            points: vec![],
            future: vec![],
            drag: None,
            box_start: None,
            naming: None,
            species_filter: None,
        }
    }
    pub fn reload(&mut self, templates: Vec<Recipe>, c: &Catalog) {
        if self.selected.is_none() {
            if self.recipe.validate(c).is_err() {
                self.recipe = templates[0].clone();
            } else if !self.drawing
                && self.templates.contains(&self.recipe)
                && let Some(updated) = templates.iter().find(|r| r.name == self.recipe.name)
            {
                self.recipe = updated.clone();
            }
        }
        self.templates = templates;
    }
    pub fn reset(&mut self) {
        self.points.clear();
        self.future.clear();
        self.drawing = false;
        self.drag = None;
        self.box_start = None;
    }
    pub fn close(&mut self) {
        self.previous_view = None;
        self.reset();
        self.selected = None;
        self.active = false;
        self.naming = None;
        self.species_filter = None;
    }
    fn drawing_hint(&self) -> &'static str {
        match self.points.len() {
            0 => "Drag a box or click the first corner.",
            1 => "Click at least two more corners.",
            2 => "Add one more corner to close.",
            _ if !planting::simple(&self.points) => "Check crossed edges or small area.",
            _ => "Click the first corner or press Enter.",
        }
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
impl Gui {
    // A site-wide layer supersedes all previous patches, even a clearing.
    // A zero count alone can also mean low density or a path exclusion.
    fn covered_count(&self) -> usize {
        let corners = self.park.site.corners();
        self.park
            .patches
            .iter()
            .rposition(|b| b.points.len() == 4 && corners.iter().all(|p| b.points.contains(p)))
            .unwrap_or(0)
    }

    pub(super) fn fit_view(&mut self, r: Rect) {
        if !self.planner.active && !self.ground.active {
            self.god = self.fitted_camera(self.year);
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
    // Unfinished corners belong only to the local workspace. They have no
    // planting quantities and must not become a patch until the user finishes.
    pub(super) fn save_drawing(&self, storage: &mut dyn eframe::Storage) {
        let p = &self.planner;
        if p.drawing && !p.points.is_empty() {
            eframe::set_value(storage, "drawing", &(&p.points, &p.recipe));
        } else {
            storage.remove_string("drawing");
        }
    }

    pub(super) fn resume_drawing(&mut self, storage: &dyn eframe::Storage) {
        if let Some((points, recipe)) =
            eframe::get_value::<(Vec<Point>, Recipe)>(storage, "drawing")
            && (1..=128).contains(&points.len())
            && points.iter().all(|&at| self.park.site.contains(at))
            && recipe.validate(&self.catalog).is_ok()
        {
            self.open_planner();
            self.planner.drawing = true;
            self.planner.points = points;
            self.planner.recipe = recipe;
        }
    }

    pub(super) fn open_planner(&mut self) {
        self.close_ground();
        if !self.planner.active {
            self.planner.previous_view = Some(self.god);
        }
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
    // Clicks on the header run before the planner fields lose focus. Commit the
    // latest valid typed value here so Save and switching tools see the edit.
    pub(super) fn commit_pending_recipe(&mut self, ctx: &Context) -> bool {
        let Some(i) = self.planner.selected else {
            return true;
        };
        let current = &self.park.patches[i];
        if current.recipe == self.planner.recipe {
            return true;
        }
        let mut patch = current.clone();
        std::mem::swap(&mut self.planner.recipe, &mut patch.recipe);
        self.commit_patch(ctx, patch, Some(i))
    }

    fn commit_patch(&mut self, ctx: &Context, patch: Patch, index: Option<usize>) -> bool {
        let mut next = self.park.clone();
        let k = index.unwrap_or(next.patches.len());
        if index.is_some() {
            next.patches[k] = patch;
        } else {
            next.patches.push(patch);
        }
        if let Err(e) = next.validate(&self.catalog) {
            self.notify(ctx, e);
            return false;
        }
        self.edit();
        self.park = next;
        self.choose_patch(Some(k));
        self.plan.sync(&self.park, &self.catalog);
        ctx.request_repaint();
        true
    }
    fn proposed_patch(&self, points: Vec<Point>) -> Patch {
        Patch {
            prior_spacing: None,
            swaps: Default::default(),
            points,
            recipe: self.planner.recipe.clone(),
            seed: 381729u32.wrapping_mul(self.park.patches.len() as u32 + 1),
        }
    }
    fn add_patch(&mut self, ctx: &Context, points: Vec<Point>) {
        self.commit_patch(ctx, self.proposed_patch(points), None);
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
            if ctx.input(|i| i.key_pressed(Key::Enter)) && planting::simple(&self.planner.points) {
                self.add_patch(ctx, self.planner.points.clone());
            }
            if ctx.input(|i| i.key_pressed(Key::Backspace)) && !self.planner.points.is_empty() {
                self.step(false);
            }
        } else if ctx.input(|i| i.key_pressed(Key::Delete)) {
            self.remove_patch();
        }
    }
    pub(super) fn project(&self, r: Rect, [x, z]: Point) -> Pos2 {
        self.god.screen(r, vec3(x, 0., z))
    }
    pub(super) fn location(&self, r: Rect, pos: Pos2) -> Point {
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
    pub(super) fn transform(&self, points: &mut Vec<Point>, drag: Drag, end: Point) {
        match drag {
            Drag::Corner(j) => points[j] = end,
            Drag::Insert(j) => points.insert(j, end),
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
    fn boundary_handle(&self, i: usize, r: Rect, pos: Pos2) -> Option<Drag> {
        let projected: Vec<_> = self.park.patches[i]
            .points
            .iter()
            .map(|&a| self.project(r, a))
            .collect();
        handle_at(&projected, pos)
    }
    pub(super) fn planner_input(&mut self, ui: &Ui, r: Rect, resp: &Response) {
        let ctx = ui.ctx();
        if resp.secondary_clicked() {
            if self.planner.drawing && !self.planner.points.is_empty() {
                self.step(false);
            } else if let Some(i) = self.planner.selected
                && let Some(pos) = resp.hover_pos()
                && let Some(Drag::Corner(j)) = self.boundary_handle(i, r, pos)
            {
                let mut patch = self.park.patches[i].clone();
                if patch.points.len() > 3 {
                    patch.points.remove(j);
                    self.commit_patch(ctx, patch, Some(i));
                } else {
                    self.notify(ctx, "Keep at least three corners in a patch.");
                }
            } else {
                self.choose_patch(None);
            }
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
                self.planner.drag = self.boundary_handle(i, r, origin);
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
                    self.planner.future.clear();
                    self.planner.points.push(at);
                }
            } else {
                let raw = self.god.ground(r, pos);
                // A handle can project outside the polygon. A click without
                // dragging should keep that patch selected.
                if let Some(i) = self.planner.selected
                    && self.boundary_handle(i, r, pos).is_some()
                {
                    return;
                }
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
                // A concave patch's badge can lie outside its polygon. The
                // visible badge must still select that patch above any overlap.
                let badge = self
                    .planner
                    .selected
                    .filter(|&i| {
                        self.badge(&self.park.patches[i].points, r, true)
                            .contains(pos)
                    })
                    .or_else(|| {
                        self.park
                            .patches
                            .iter()
                            .rposition(|b| self.badge(&b.points, r, false).contains(pos))
                    });
                self.choose_patch(badge.or_else(|| {
                    self.park
                        .patches
                        .iter()
                        .rposition(|b| contains(&b.points, [raw.x, raw.z]))
                }));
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
        let outline = |points: &[Point], active: bool, closed: bool, covered: bool| {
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
                        } else if covered {
                            Color32::from_white_alpha(110)
                        } else {
                            WHITE
                        },
                    ),
                ));
            }
            pts
        };
        let covered_count = self.covered_count();
        let order = (0..self.park.patches.len())
            .filter(|&i| Some(i) != self.planner.selected)
            .chain(self.planner.selected);
        for i in order {
            if matches!(self.preview.request,Some(Change::RemovePatch(j)) if j==i)
                && self.preview.displayed(&self.scene).is_some()
            {
                continue;
            }
            let b = &self.park.patches[i];
            let active = Some(i) == self.planner.selected;
            let covered = i < covered_count;
            let mut pts = b.points.clone();
            if active
                && let Some(j) = self.planner.drag
                && let Some(pos) = cursor
            {
                self.transform(&mut pts, j, self.location(r, pos))
            }
            let screen = outline(&pts, active, true, covered);
            if active {
                self.patch_dimensions(&p, r, &pts, true);
            }
            let badge = self.badge(&pts, r, active);
            let at = badge.center();
            let text = if active {
                format!("{}   ·   {}", i + 1, surface(area(&pts)))
            } else {
                (i + 1).to_string()
            };
            p.rect(
                badge,
                9,
                if active {
                    GREEN
                } else if covered {
                    MUTED
                } else {
                    INK
                },
                Stroke::new(1.4, WHITE),
                StrokeKind::Inside,
            );
            center(&p, at, text, 12., WHITE, true);
            if !active {
                continue;
            }
            for (kind, pos) in handles(&screen) {
                if matches!(kind, Drag::Insert(_)) {
                    if self.planner.drag.is_some() {
                        continue;
                    }
                    p.circle(pos, 7., GREEN, Stroke::new(1.2, WHITE));
                    for axis in [vec2(3.2, 0.), vec2(0., 3.2)] {
                        p.line_segment([pos - axis, pos + axis], Stroke::new(1.4, WHITE));
                    }
                } else {
                    p.circle(pos, 5., WHITE, Stroke::new(1.7, GREEN));
                }
            }
            if let Some(q) = cursor {
                let hint = match self.planner.drag.or_else(|| handle_at(&screen, q)) {
                    Some(Drag::Insert(_)) => "Drag + to add a corner",
                    Some(Drag::Corner(_)) if pts.len() > 3 => {
                        "Drag to reshape · Right-click to remove"
                    }
                    Some(Drag::Corner(_)) => "Drag to reshape · Keep 3 corners",
                    Some(Drag::Move { copy: true, .. }) => "Release to place a copy",
                    Some(Drag::Move { .. }) => "Release to move the patch",
                    None if badge.contains(q) => "Drag to move · Ctrl-drag to copy",
                    None => continue,
                };
                ui.ctx().set_cursor_icon(if self.planner.drag.is_some() {
                    CursorIcon::Grabbing
                } else {
                    CursorIcon::Grab
                });
                let margin = 124_f32.min(r.width() * 0.5);
                let x = q.x.clamp(r.left() + margin, r.right() - margin);
                let y = if q.y < r.top() + 45. {
                    q.y + 32.
                } else {
                    q.y - 32.
                };
                let tip = Rect::from_center_size(pos2(x, y), vec2(240., 26.));
                p.rect_filled(tip, 6, INK);
                center(&p, tip.center(), hint, 12., WHITE, true);
            }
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
            for pos in outline(&pts, true, pts.len() > 2, false) {
                p.circle(pos, 5., WHITE, Stroke::new(1.7, GREEN));
            }
            self.patch_dimensions(&p, r, &pts, pts.len() > 2);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gui::tests::Harness;

    fn planner() -> Harness {
        let mut t = Harness::new();
        t.click(545., 32.);
        t.click(195., 698.);
        assert_eq!(t.gui.planner.selected, Some(0));
        t
    }

    #[test]
    fn typing_a_density_then_switching_tools_commits_one_edit() {
        let mut t = planner();
        let original = t.gui.park.clone();
        let steps = t.gui.history.undo.len();
        t.click(107., 324.);
        t.frame(vec![Event::Text("0.3".into())]);
        t.frame(vec![Event::Text("5".into())]);
        assert_eq!(t.gui.planner.recipe.density, 0.35);
        assert_eq!(t.gui.park, original);
        t.click(478., 32.);
        assert!(t.gui.walking);
        assert_eq!(t.gui.park.patches[0].recipe.density, 0.35);
        assert_eq!(t.gui.history.undo.len(), steps + 1);
        t.gui.step(false);
        assert_eq!(t.gui.park, original);
    }

    #[test]
    fn keyboard_search_adds_a_species_then_saves_the_mix() {
        let mut t = planner();
        let n = t.gui.park.patches[0].recipe.mix.len();
        t.click(203., 362.);
        t.frame(vec![Event::Text("Luma apiculata".into())]);
        assert_eq!(
            t.gui.planner.species_filter.as_deref(),
            Some("Luma apiculata")
        );
        t.key(Key::Enter, true);
        t.key(Key::Enter, false);
        t.frame(vec![]);
        let mix = &t.gui.park.patches[0].recipe.mix;
        assert_eq!(mix.len(), n + 1);
        assert_eq!(mix[0].0, "arrayan");
        assert!(!Popup::is_any_open(&t.ctx));
        t.click(215., 250.);
        t.frame(vec![Event::Text("Understory".into())]);
        assert_eq!(t.gui.planner.naming.as_deref(), Some("Understory"));
        t.key(Key::Enter, true);
        t.key(Key::Enter, false);
        assert!(t.gui.planner.naming.is_none());
        assert_eq!(t.gui.planner.custom[0].name, "Understory");
        assert_eq!(t.gui.planner.custom[0], t.gui.park.patches[0].recipe);
    }

    #[test]
    fn species_name_replaces_in_place_and_thumbnail_studies() {
        let mut t = planner();
        let original = t.gui.park.clone();
        let planted = t.gui.plan.plants.clone();
        let steps = t.gui.history.undo.len();
        t.click(78., 414.);
        assert!(Popup::is_any_open(&t.ctx));
        t.key(Key::Enter, true);
        t.key(Key::Enter, false);
        assert_eq!(t.gui.park, original);
        assert_eq!(t.gui.history.undo.len(), steps);
        assert!(Popup::is_any_open(&t.ctx));
        t.frame(vec![Event::Text("Luma apiculata".into())]);
        t.key(Key::Enter, true);
        t.key(Key::Enter, false);
        t.frame(vec![]);
        assert!(!Popup::is_any_open(&t.ctx));
        let mut expected = original.clone();
        expected.patches[0].recipe.mix[0].0 = "arrayan".into();
        assert_eq!(t.gui.park, expected);
        assert_eq!(t.gui.history.undo.len(), steps + 1);
        assert_eq!(planted.len(), t.gui.plan.plants.len());
        for (a, b) in planted.iter().zip(t.gui.plan.plants.iter()) {
            assert_eq!((a.at, a.seed), (b.at, b.seed));
            let id = t.gui.catalog.plants[a.species].id.as_str();
            assert_eq!(
                t.gui.catalog.plants[b.species].id,
                if id == "quillay" { "arrayan" } else { id }
            );
        }
        t.gui.step(false);
        assert_eq!(t.gui.park, original);
        t.click(30., 414.);
        assert!(t.gui.study.is_some());
    }

    #[test]
    fn two_click_species_change_keeps_the_mix_weight() {
        let mut t = planner();
        let original = t.gui.park.clone();
        t.click(90., 414.);
        let output = t.ctx.run_ui(
            RawInput {
                screen_rect: Some(rect(0., 0., 1024., 768.)),
                ..Default::default()
            },
            |ui| t.gui.show(ui),
        );
        let target = output
            .shapes
            .iter()
            .find_map(|s| {
                if let Shape::Text(line) = &s.shape
                    && line.galley.text().contains("Luma apiculata")
                    && s.clip_rect.contains(line.pos)
                {
                    return Some(line.pos + vec2(12., 6.));
                }
                None
            })
            .expect("first available tree visible without scrolling");
        t.click(target.x, target.y);
        let mut expected = original;
        expected.patches[0].recipe.mix[0].0 = "arrayan".into();
        assert_eq!(t.gui.park, expected);
        assert!(!Popup::is_any_open(&t.ctx));
    }

    #[test]
    fn valid_custom_weights_are_not_clamped_on_open() {
        let mut t = planner();
        t.gui.park.patches[0].recipe.mix[0].1 = 1200;
        t.gui.choose_patch(Some(0));
        let original = t.gui.park.clone();
        t.frame(vec![]);
        assert_eq!(t.gui.park, original);
    }

    #[test]
    fn midpoint_insertion_follows_the_selected_edge_including_the_last() {
        let p = [pos2(0., 0.), pos2(80., 0.), pos2(80., 80.), pos2(0., 80.)];
        assert!(matches!(
            handle_at(&p, pos2(40., 1.)),
            Some(Drag::Insert(1))
        ));
        assert!(matches!(
            handle_at(&p, pos2(1., 40.)),
            Some(Drag::Insert(4))
        ));
        assert!(matches!(
            handle_at(&p, pos2(79., 79.)),
            Some(Drag::Corner(2))
        ));
        assert!(handle_at(&p, pos2(40., 40.)).is_none());
    }

    #[test]
    fn crowded_or_full_boundaries_keep_corner_handles_only() {
        for p in [
            vec![pos2(0., 0.), pos2(18., 0.), pos2(9., 10.)],
            (0..128).map(|i| pos2(i as f32 * 60., 0.)).collect(),
        ] {
            assert_eq!(handles(&p).count(), p.len());
        }
    }
}
