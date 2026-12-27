use super::*;
use crate::{
    models::people::{ADULT, CHILD},
    terrain::garden::Layout,
};
use glam::{Vec3, vec3};

#[derive(Clone, Copy, Default)]
pub(super) struct Scale {
    pub dimensions: bool,
    // World pose. Only an explicit People click or design load sets it.
    // Cameras and exporters can read the pair but cannot move it.
    people: Option<(Vec3, f32)>,
    pub ruler: Option<(Vec3, Option<Vec3>)>,
}

fn measure(p: &Painter, a: Pos2, b: Pos2, offset: f32, text: String) {
    let v = b - a;
    if v.length() < 10. {
        return;
    }
    let axis = v.normalized();
    let n = vec2(-axis.y, axis.x);
    let u = a + n * offset;
    let v = b + n * offset;
    let tick = (axis + n) * 4.;
    for stroke in [
        Stroke::new(3., Color32::from_white_alpha(205)),
        Stroke::new(1.25, INK),
    ] {
        for (pt, end) in [(a, u), (b, v)] {
            if offset != 0. {
                p.line_segment([pt, end + n * offset.signum() * 5.], stroke);
            }
            p.line_segment([end - tick, end + tick], stroke);
        }
        p.line_segment([u - axis * 4., v + axis * 4.], stroke);
    }
    let at = u.lerp(v, 0.5);
    let w = text.chars().count() as f32 * 7.1 + 15.;
    if v.distance(u) > 30. {
        let r = Rect::from_center_size(at, vec2(w, 21.));
        p.rect_filled(r, 5, INK);
        center(p, at - vec2(0., 0.6), text, 12., WHITE, true);
    }
}

impl Scale {
    pub(super) fn people(&self) -> Option<(Vec3, f32)> {
        self.people
    }
}

impl Gui {
    pub(super) fn restore_view(&mut self, view: DesignView) {
        self.daylight = view.daylight;
        if view.yaw.is_finite() && view.tilt.is_finite() {
            self.god.yaw = view.yaw;
            self.god.tilt = view.tilt.clamp(0.16, 1.569);
        }
        self.scale.people = if view.people {
            // Earlier JSON and RON files only specified visibility. Choose
            // their initial position once, then retain it like any other pose.
            view.people_pose
                .and_then(|pose| {
                    let at = Vec3::from_array(pose.position);
                    (at.is_finite()
                        && pose.yaw.is_finite()
                        && (0.0..=0.1).contains(&at.y)
                        && self.park.site.contains([at.x, at.z]))
                    .then_some((at, pose.yaw))
                })
                .or_else(|| Some(self.place_people()))
        } else {
            None
        };
    }

    fn people_choice(&self) -> Option<(Vec3, f32)> {
        self.scale.people.is_none().then(|| self.place_people())
    }
    fn place_people(&self) -> (Vec3, f32) {
        let site = self.park.site;
        let cam = if self.walking { self.person } else { self.god };
        let forward = vec3(-cam.yaw.sin(), 0., -cam.yaw.cos());
        let mut at = cam.focus
            + if self.walking {
                forward * 5.5
            } else {
                Vec3::ZERO
            };
        if !self.walking
            && let Some(i) = self.selected
        {
            at = self.park.items[i].center() - forward * 1.1;
        }
        at.x = at.x.clamp(1. - site.x(), site.x() - 1.);
        at.z = at.z.clamp(1. - site.z(), site.z() - 1.);
        at.y = 0.;
        let mut yaw = cam.yaw + std::f32::consts::PI + 0.65;
        let layout = Layout::new(&self.park.surfaces);
        if let Some(([x, z], direction, width, y)) = layout.nearest_path(at.x, at.z)
            && ((at.x - x).hypot(at.z - z)
                <= width
                    + if self.walking || self.selected.is_some() {
                        0.
                    } else {
                        2. / cam.zoom
                    }
                || layout.excludes(at.x, at.z))
        {
            at = vec3(x, y, z);
            yaw = std::f32::consts::PI + direction;
        }
        (at, yaw)
    }

    pub(super) fn scale_buttons(&mut self, ui: &Ui, r: Rect) {
        let bar = if self.walking {
            rect(r.left() + 20., r.top() + 20., 212., 36.)
        } else {
            rect(r.left() + 20., r.top() + 62., 212., 36.)
        };
        let p = ui.painter();
        panel(p, bar);
        for people in [false, true] {
            let b = if people {
                rect(bar.left() + 118., bar.top() + 3., 91., 30.)
            } else {
                rect(bar.left() + 3., bar.top() + 3., 113., 30.)
            };
            let title = if people { "People" } else { "Dimensions" };
            let tip = if people {
                format!(
                    "Place a {ADULT:.2} m adult and a {CHILD:.2} m child near the view centre. Switching views keeps them in place. Turn off and on to reposition."
                )
            } else {
                if self.walking {
                    "Hover over a plant to see its estimated height at the current age."
                } else {
                    "Hover to see height. Select a plant to keep measuring as it grows. Alt-click two ground points to measure distance."
                }.into()
            };
            let response = hit(ui, b, title).on_hover_text(tip);
            let active = if people {
                self.scale.people.is_some()
            } else {
                self.scale.dimensions
            };
            if active || response.hovered() {
                p.rect_filled(b, 7, if active { TINT } else { PALE });
            }
            let c = if active { GREEN } else { MUTED };
            let a = b.left_center() + vec2(17., 0.);
            if people {
                icon(p, a, Icon::Walk, c);
            } else {
                p.line_segment([a - vec2(8., 0.), a + vec2(8., 0.)], Stroke::new(1.5, c));
                for k in [-6., 6.] {
                    p.line_segment(
                        [a + vec2(k - 2., 4.), a + vec2(k + 2., -4.)],
                        Stroke::new(1.5, c),
                    );
                }
            }
            left(p, a + vec2(14., -0.8), title, 13., c, true);
            if self.preview.hovering(&response) {
                if people {
                    self.preview.request = Some(Change::People(self.people_choice()));
                } else {
                    self.preview.dimensions = true;
                }
            }
            if response.clicked() {
                if people {
                    self.scale.people = self.people_choice();
                } else {
                    self.scale.dimensions = !active;
                    self.scale.ruler = None;
                }
                ui.ctx().request_repaint();
            }
        }
    }

    pub(super) fn height_target(
        &self,
        camera: Camera,
        r: Rect,
        cursor: Option<Pos2>,
    ) -> Option<(Vec3, &Species)> {
        if let Some(pos) = cursor
            && let Some(i) = self.scene.pick(
                &self.park,
                &self.catalog,
                camera.pick_tolerance(r),
                camera.ray(r, pos),
            )
        {
            if let Some(item) = self.park.items.get(i) {
                if let Some(s) = self.catalog.get(&item.id) {
                    return Some((item.center(), s));
                }
            } else {
                let stem = self.scene.generated[i - self.park.items.len()];
                return Some((
                    vec3(stem.at[0], 0., stem.at[1]),
                    &self.catalog.plants[stem.species],
                ));
            }
        }
        self.selection_center().zip(self.selection_species())
    }

    pub(super) fn height_guide(
        &self,
        p: &Painter,
        camera: Camera,
        r: Rect,
        cursor: Option<Pos2>,
        year: f32,
        replacement: Option<usize>,
    ) {
        let Some((at, species)) = self.height_target(camera, r, cursor) else {
            return;
        };
        let species = replacement.map_or(species, |i| &self.catalog.plants[i]);
        let (height, _) = species.size(year);
        let point = |v| camera.screen(r, v);
        let foot = point(at);
        let tip = point(at + Vec3::Y * height);
        if !foot.is_finite()
            || !tip.is_finite()
            || !Rect::from_two_pos(foot, tip).expand(18.).intersects(r)
        {
            return;
        }
        let text = format!("{}  ·  {:.2} m tall", species.name, height);
        let size = p
            .layout_no_wrap(
                text.clone(),
                FontId::new(13., FontFamily::Name("strong".into())),
                WHITE,
            )
            .size()
            + vec2(22., 12.);
        let mut bounds = r.shrink2(size * 0.5 + vec2(12., 14.));
        bounds.min.y += if self.walking { 54. } else { 96. };
        bounds.max.y -= 46.;
        if !self.walking {
            bounds.max.x -= 62.;
            if self.swap.is_none()
                && let Some(selected) = self.selection_center()
            {
                if point(selected).x < r.center().x {
                    bounds.max.x -= 262.;
                } else {
                    bounds.min.x += 266.;
                }
            }
        }
        if bounds.is_negative() {
            return;
        }
        let label = (tip - vec2(0., size.y * 0.5 + 12.)).clamp(bounds.min, bounds.max);
        let line = Stroke::new(1.7, GREEN);
        if replacement.is_some() && !self.scale.dimensions {
            // Keep the new silhouette and trunk clear during a swap.
            p.line_segment([label + vec2(0., size.y * 0.5), tip], line);
            p.circle(tip, 3., GREEN, Stroke::new(1.3, WHITE));
        } else {
            let a = foot.clamp(r.min, r.max);
            let b = tip.clamp(r.min, r.max);
            for stroke in [Stroke::new(4., WHITE), line] {
                p.line_segment([a, b], stroke);
                for end in [a, b] {
                    p.line_segment([end - vec2(5., 0.), end + vec2(5., 0.)], stroke);
                }
            }
            p.circle(b, 3.8, GREEN, Stroke::new(1.4, WHITE));
        }
        p.rect_filled(Rect::from_center_size(label, size), 8, GREEN);
        center(p, label - vec2(0., 0.5), text, 13., WHITE, true);
    }

    pub(super) fn ruler_point(&self, r: Rect, pos: Pos2) -> Vec3 {
        let at = self.god.ground(r, pos);
        let mut closest = (10., at);
        let site = self.park.site.corners();
        let radius = 10. * self.god.height(r) / (r.height() * self.god.tilt.sin());
        for pt in self.park.items.iter().map(|i| i.center()).chain(
            site.iter()
                .chain(self.park.patches.iter().flat_map(|b| &b.points))
                .map(|&[x, z]| vec3(x, 0., z)),
        ) {
            if pt.distance_squared(at) > radius * radius {
                continue;
            }
            let d = self.god.screen(r, pt).distance(pos);
            if d < closest.0 {
                closest = (d, pt);
            }
        }
        closest.1
    }
    pub(super) fn dimensions_overlay(&self, p: &Painter, r: Rect, cursor: Option<Pos2>, alt: bool) {
        let screen = |pt| self.god.screen(r, pt);
        let site = self.park.site;
        let (sx, sz) = (site.x(), site.z());
        let corners = [
            vec3(-sx, 0., -sz),
            vec3(sx, 0., -sz),
            vec3(sx, 0., sz),
            vec3(-sx, 0., sz),
        ];
        if self.selection_center().is_none() && self.scale.ruler.is_none() {
            let points = corners.map(screen);
            let front = points
                .iter()
                .enumerate()
                .max_by(|a, b| a.1.y.total_cmp(&b.1.y))
                .unwrap()
                .0;
            for i in [front, (front + 3) % 4] {
                let j = (i + 1) % 4;
                measure(
                    p,
                    points[i],
                    points[j],
                    -20.,
                    format!("{:.2} m", corners[i].distance(corners[j])),
                );
            }
        }
        if let Some(at) = self.selection_center()
            && self.scale.ruler.is_none()
        {
            let (h, d, crown) = self.displayed_size();
            let axis = if let Some(item) = self.selected.map(|i| &self.park.items[i])
                && item.id == BENCH
            {
                let yaw = if matches!(self.preview.request, Some(Change::Rotate(_)))
                    && self.preview.displayed(&self.scene).is_some()
                {
                    item.yaw + std::f32::consts::FRAC_PI_4
                } else {
                    item.yaw
                };
                vec3(yaw.cos(), 0., -yaw.sin())
            } else {
                vec3(self.god.yaw.cos(), 0., -self.god.yaw.sin())
            };
            let dir = glam::vec2(axis.x, axis.z);
            let a = crown.reach(-dir, h, d);
            let b = crown.reach(dir, h, d);
            let d = a + b;
            let left_edge = at - axis * a;
            let right_edge = at + axis * b;
            if screen(left_edge).distance(screen(right_edge)) > 72. {
                measure(
                    p,
                    screen(left_edge),
                    screen(right_edge),
                    16.,
                    format!("{d:.2} m"),
                );
            }
            if self.selection_species().is_none() {
                measure(
                    p,
                    screen(right_edge),
                    screen(right_edge + Vec3::Y * h),
                    30.,
                    format!("H {h:.2} m"),
                );
            }
            let dx = if at.x < 0. { -sx } else { sx };
            let dz = if at.z < 0. { -sz } else { sz };
            for pt in [vec3(dx, 0., at.z), vec3(at.x, 0., dz)] {
                if screen(at).distance(screen(pt)) > 98. {
                    measure(
                        p,
                        screen(at),
                        screen(pt),
                        0.,
                        format!("{:.2} m", at.distance(pt)),
                    );
                }
            }
        }
        let hover = cursor.filter(|_| alt).map(|pos| self.ruler_point(r, pos));
        let dot = |pt| {
            p.circle(screen(pt), 4., GREEN, Stroke::new(1.6, WHITE));
        };
        if let Some(pt) = hover {
            dot(pt);
        }
        if let Some((a, b)) = self.scale.ruler {
            dot(a);
            if let Some(b) = b.or(hover) {
                measure(
                    p,
                    screen(a),
                    screen(b),
                    0.,
                    format!("{:.2} m", a.distance(b)),
                );
                dot(b);
                if screen(a).distance(screen(b)) <= 30. {
                    let pos = screen(b) - vec2(0., 22.);
                    p.rect_filled(Rect::from_center_size(pos, vec2(74., 23.)), 5, INK);
                    center(p, pos, format!("{:.2} m", a.distance(b)), 12., WHITE, true);
                }
            }
        }
    }
    pub(super) fn patch_dimensions(&self, p: &Painter, r: Rect, points: &[Point], closed: bool) {
        if points.len() < 2 || !self.scale.dimensions {
            return;
        }
        let project = |[x, z]: Point| self.god.screen(r, vec3(x, 0., z));
        for (a, b) in points
            .iter()
            .zip(points.iter().cycle().skip(1))
            .take(points.len() - usize::from(!closed))
        {
            let (u, v) = (project(*a), project(*b));
            if u.distance(v) > 76. {
                let d = (a[0] - b[0]).hypot(a[1] - b[1]);
                measure(p, u, v, -15., format!("{d:.2} m"));
            }
        }
    }
}
