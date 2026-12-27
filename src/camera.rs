use crate::planting::Site;
use egui::{Pos2, Rect, Vec2};
use glam::{Mat4, Vec3, vec3};

#[derive(Clone, Copy)]
pub struct Camera {
    pub focus: Vec3,
    pub yaw: f32,
    pub tilt: f32,
    pub zoom: f32,
    pub walk: bool,
}

impl Default for Camera {
    fn default() -> Self {
        Self {
            focus: vec3(0., 1.05, 0.),
            yaw: 0.54,
            tilt: 0.63,
            zoom: 1.,
            walk: false,
        }
    }
}
impl Camera {
    pub(crate) const MAX_WALK_ZOOM: f32 = 3.5;

    pub fn fit(site: Site) -> Self {
        Self {
            zoom: 1. / site.scale(),
            ..Default::default()
        }
    }
    pub fn walker() -> Self {
        Self {
            focus: vec3(2.42, 1.63, 8.35),
            yaw: 0.56,
            tilt: 0.11,
            walk: true,
            zoom: 1.,
        }
    }
    pub fn navigate(&mut self, forward: f32, right: f32, site: Site) {
        let v = glam::Quat::from_rotation_y(self.yaw) * vec3(right, 0., -forward);
        self.focus += v;
        self.focus.x = self.focus.x.clamp(-site.x(), site.x());
        self.focus.z = self.focus.z.clamp(-site.z(), site.z());
    }
    fn direction(&self) -> Vec3 {
        vec3(
            self.yaw.sin() * self.tilt.cos(),
            self.tilt.sin(),
            self.yaw.cos() * self.tilt.cos(),
        )
    }
    pub fn grid_step(&self) -> f32 {
        if self.zoom < 0.08 {
            20.
        } else if self.zoom < 0.24 {
            5.
        } else {
            1.
        }
    }
    pub fn height(&self, r: Rect) -> f32 {
        21.7_f32.max(35.85 / r.aspect_ratio()) / self.zoom
    }
    pub fn pick_tolerance(&self, r: Rect) -> f32 {
        if self.walk {
            0.
        } else {
            self.height(r) * 4. / r.height()
        }
    }
    pub fn matrix(&self, r: Rect) -> Mat4 {
        let d = self.direction();
        if self.walk {
            // Keep the eye fixed. Vary focal length, so doubling zoom also
            // doubles projected sizes, without changing picking or movement.
            let fov = 2. * (33.5_f32.to_radians().tan() / self.zoom).atan();
            glam::camera::rh::proj::opengl::perspective(fov, r.aspect_ratio(), 0.035, 1200.)
                * glam::camera::rh::view::look_to_mat4(self.focus, -d, Vec3::Y)
        } else {
            let h = self.height(r) * 0.5;
            let w = h * r.aspect_ratio();
            glam::camera::rh::proj::opengl::orthographic(-w, w, -h, h, 0.1, 1640.)
                * glam::camera::rh::view::look_to_mat4(self.focus + d * 810., -d, Vec3::Y)
        }
    }
    /// Conservative clip test for idle ripple animation. Reject a pond only
    /// if all its control points are beyond the same side of the viewport.
    pub(crate) fn sees_water(&self, r: Rect, surfaces: &[crate::terrain::garden::Surface]) -> bool {
        use crate::terrain::garden::Kind;
        let vp = self.matrix(r);
        surfaces.iter().filter(|s| s.kind == Kind::Water).any(|s| {
            let mut outside = 0b111111;
            for &[x, z] in &s.points {
                let p = vp * glam::vec4(x, Kind::Water.height(), z, 1.);
                let edge = p.w * 1.1;
                outside &= u8::from(p.x < -edge)
                    | (u8::from(p.x > edge) << 1)
                    | (u8::from(p.y < -edge) << 2)
                    | (u8::from(p.y > edge) << 3)
                    | (u8::from(p.z < -p.w) << 4)
                    | (u8::from(self.walk && p.w > 110.) << 5);
                if outside == 0 {
                    return true;
                }
            }
            false
        })
    }

    pub fn screen(&self, r: Rect, point: Vec3) -> Pos2 {
        let ndc = self.matrix(r).project_point3(point);
        r.center() + Vec2::new(ndc.x * r.width(), -ndc.y * r.height()) * 0.5
    }
    pub fn ray(&self, r: Rect, p: Pos2) -> (Vec3, Vec3) {
        let t = (p - r.center()) * 2.;
        let inv = self.matrix(r).inverse();
        let start = inv.project_point3(vec3(t.x / r.width(), -t.y / r.height(), -1.));
        let direction = if self.walk {
            (start - self.focus).normalize()
        } else {
            -self.direction()
        };
        (start, direction)
    }
    pub fn ground(&self, r: Rect, p: Pos2) -> Vec3 {
        let (a, d) = self.ray(r, p);
        a - d * (a.y / d.y)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn idle_water_animation_only_needs_visible_ponds() {
        use crate::terrain::garden::{Kind, Surface};
        let r = Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1024., 606.));
        let cam = Camera {
            yaw: 0.,
            focus: vec3(0., 1.63, 0.),
            ..Camera::walker()
        };
        let mut pond = Surface {
            kind: Kind::Water,
            width: 1.,
            points: vec![[-2., -4.], [2., -4.], [0., -7.]],
            smooth: true,
            closed: true,
        };
        assert!(cam.sees_water(r, std::slice::from_ref(&pond)));
        for p in &mut pond.points {
            p[1] += 10.;
        }
        assert!(!cam.sees_water(r, std::slice::from_ref(&pond)));
        assert!(Camera::default().sees_water(r, std::slice::from_ref(&pond)));
        pond.kind = Kind::Gravel;
        assert!(!Camera::default().sees_water(r, &[pond]));
    }
    #[test]
    fn walk_zoom_changes_framing_and_preserves_the_picking_ray() {
        let r = Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1024., 606.));
        let wide = Camera::walker();
        let zoomed = Camera { zoom: 2., ..wide };
        let target = wide.focus - 3. * wide.direction() + Vec3::X * 0.6;
        let offset = wide.screen(r, target) - r.center();
        let pos = zoomed.screen(r, target);
        assert!((pos - r.center() - offset * 2.).length() < 0.001);
        let (_, d) = zoomed.ray(r, pos);
        assert!(d.distance((target - wide.focus).normalize()) < 0.0001);
    }

    #[test]
    fn walk_ray_points_at_off_center_plant() {
        let camera = Camera::walker();
        let r = Rect::from_min_size(egui::pos2(0., 66.), egui::vec2(1024., 606.));
        let plant = vec3(3.9, 1.5, 1.1);
        let (a, d) = camera.ray(r, camera.screen(r, plant));
        assert!(d.dot(plant - a) > 0.);
        assert!(d.cross(plant - a).length() < 0.001);
    }
    #[test]
    fn cursor_plane_roundtrip() {
        let r = Rect::from_min_size(egui::pos2(320., 70.), egui::vec2(970., 632.));
        for yaw in [0., 1., 3., 5.] {
            let c = Camera {
                yaw,
                ..Default::default()
            };
            let p = vec3(7., 0., -2.);
            assert!(c.ground(r, c.screen(r, p)).distance(p) < 0.0001);
        }
    }
}
