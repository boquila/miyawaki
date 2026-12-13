use super::*;
use crate::{
    models::people::{ADULT, CHILD},
    terrain::path_profile,
};
use glam::{Vec3, vec3};

#[derive(Default)]
pub(super) struct Scale {
    pub dimensions: bool,
    pub people: Option<(Vec3, f32)>,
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

impl Gui {
    pub(super) fn set_people(&mut self) {
        if self.scale.people.take().is_some() {
            return;
        }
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
        use crate::terrain::garden::{Garden, deck};
        if self.park.path && self.park.garden != Garden::Meadow {
            match self.park.garden {
                Garden::Lagoon => {
                    let a = if self.walking {
                        at.z.atan2(at.x / 1.36)
                    } else {
                        1.05
                    };
                    at = vec3(7.15 * 1.36 * a.cos(), 0.013, 7.15 * a.sin());
                    yaw = (-1.36 * a.sin()).atan2(a.cos());
                }
                Garden::Plaza => {
                    if !self.walking {
                        at = vec3(3.1, 0., 2.1);
                    }
                    at.y = 0.016;
                }
                Garden::Boardwalk => {
                    at.x = deck(at.z);
                    yaw =
                        std::f32::consts::PI + ((deck(at.z + 0.1) - deck(at.z - 0.1)) * 5.).atan();
                    at.y = 0.025;
                }
                _ => {}
            }
        } else if self.park.path {
            let path = |z| path_profile(z, site).0;
            let (x, width) = path_profile(at.z, site);
            if (at.x - x).abs()
                <= width
                    + if self.walking || self.selected.is_some() {
                        0.
                    } else {
                        2. / cam.zoom
                    }
            {
                at.x = x.clamp(1. - site.x(), site.x() - 1.);
                at.y = 0.012;
                yaw = std::f32::consts::PI + ((path(at.z + 0.1) - path(at.z - 0.1)) * 5.).atan();
            }
        }
        self.scale.people = Some((at, yaw));
    }

    pub(super) fn scale_buttons(&mut self, ui: &Ui, r: Rect) {
        let bar = if self.walking {
            rect(r.left() + 20., r.top() + 20., 104., 36.)
        } else {
            rect(r.left() + 20., r.top() + 62., 212., 36.)
        };
        let p = ui.painter();
        panel(p, bar);
        for people in [false, true] {
            if !people && self.walking {
                continue;
            }
            let b = if self.walking {
                bar.shrink(3.)
            } else if people {
                rect(bar.left() + 118., bar.top() + 3., 91., 30.)
            } else {
                rect(bar.left() + 3., bar.top() + 3., 113., 30.)
            };
            let title = if people { "People" } else { "Dimensions" };
            let tip = if people {
                format!(
                    "Place a {ADULT:.2} m adult and a {CHILD:.2} m child near the view centre. Toggle again to reposition."
                )
            } else {
                "Site, patch and selected object dimensions. Alt-click two ground points to measure.".into()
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
            if response.clicked() {
                if people {
                    self.set_people();
                } else {
                    self.scale.dimensions = !active;
                    self.scale.ruler = None;
                }
                ui.ctx().request_repaint();
            }
        }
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
        if self.selected.is_none() && self.scale.ruler.is_none() {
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
        if let Some(i) = self.selected
            && self.scale.ruler.is_none()
        {
            let item = &self.park.items[i];
            let at = item.center();
            let (h, d) = item.size(&self.catalog, self.year);
            let axis = if item.id == BENCH {
                vec3(item.yaw.cos(), 0., -item.yaw.sin())
            } else {
                vec3(self.god.yaw.cos(), 0., -self.god.yaw.sin())
            };
            let half = axis * d * 0.5;
            if screen(at - half).distance(screen(at + half)) > 72. {
                measure(
                    p,
                    screen(at - half),
                    screen(at + half),
                    16.,
                    format!("{d:.2} m"),
                );
            }
            let right = screen(at + half);
            let top = screen(at + half + Vec3::Y * h);
            if right.distance(top) > 42. {
                measure(p, right, top, 30., format!("H {h:.2} m"));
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
