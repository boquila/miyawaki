use super::shapes::{Color, shade};
use crate::mesh::Mesh;
use glam::{Vec3, vec3};

const IRON: Color = [42, 59, 61];
const CEDAR: Color = [201, 117, 55];

/// Slats run along X. Cut the corners of the cross-section for light-catching edges.
fn slat(m: &mut Mesh, center: Vec3, normal: Vec3, color: Color) {
    let across = Vec3::X.cross(normal);
    let edge = Vec3::X * 0.93;
    let corners = [
        (-0.057, 0.012),
        (-0.051, 0.018),
        (0.051, 0.018),
        (0.057, 0.012),
        (0.057, -0.012),
        (0.051, -0.018),
        (-0.051, -0.018),
        (-0.057, -0.012),
    ]
    .map(|(z, y)| center + across * z + normal * y);
    for i in 0..8 {
        let a = corners[i];
        let b = corners[(i + 1) % 8];
        m.quad(a - edge, b - edge, b + edge, a + edge, color);
        m.tri(center + edge, a + edge, b + edge, shade(color, 0.86));
        m.tri(center - edge, b - edge, a - edge, shade(color, 0.86));
    }

    for side in [-0.76, 0.76] {
        let bolt = center + Vec3::X * side + normal * 0.0185;
        let peak = bolt + normal * 0.004;
        let u = Vec3::X * 0.011;
        let v = across * 0.011;
        for (a, b) in [(u, v), (v, -u), (-u, -v), (-v, u)] {
            m.tri(peak, bolt + b, bolt + a, IRON);
        }
    }
}

fn rail(m: &mut Mesh, a: Vec3, b: Vec3, width: f32, depth: f32, color: Color) {
    let axis = (b - a).normalize();
    let u = if axis.x.abs() > 0.9 { Vec3::Z } else { Vec3::X } * width * 0.5;
    let v = axis.cross(u) * depth * 0.5;
    let corners = [-u - v, u - v, u + v, -u + v];
    for i in 0..4 {
        let p = corners[i];
        let q = corners[(i + 1) % 4];
        m.quad(a + p, a + q, b + q, b + p, color);
    }
    let [p, q, r, s] = corners;
    m.quad(a + s, a + r, a + q, a + p, color);
    m.quad(b + p, b + q, b + r, b + s, color);
}

/// Cedar and painted iron, facing local +Z, seat at 46 cm.
pub fn bench(m: &mut Mesh) {
    for (i, gain) in [0.94, 1., 0.97, 1.05].into_iter().enumerate() {
        slat(
            m,
            vec3(0., 0.442, -0.178 + i as f32 * 0.126),
            Vec3::Y,
            shade(CEDAR, gain),
        );
    }
    let back = vec3(0., 0.58, -0.214);
    let normal = vec3(0., 0.16, 1.).normalize();
    let up = normal.cross(Vec3::X);
    for (i, gain) in [0.94, 1.04, 0.98].into_iter().enumerate() {
        slat(
            m,
            back + up * (0.128 * i as f32),
            normal,
            shade(CEDAR, gain),
        );
    }

    rail(
        m,
        vec3(-0.76, 0.285, 0.),
        vec3(0.76, 0.285, 0.),
        0.04,
        0.062,
        IRON,
    );
    for x in [-0.76, 0.76] {
        let p = |y, z| vec3(x, y, z);
        for sign in [-1., 1.] {
            let foot = p(0.016, sign * 0.248);
            rail(
                m,
                foot - Vec3::Z * 0.064,
                foot + Vec3::Z * 0.064,
                0.095,
                0.032,
                IRON,
            );
            rail(m, foot, p(0.4, sign * 0.141), 0.065, 0.061, IRON);
            rail(m, p(0.287, 0.), p(0.298, sign * 0.176), 0.048, 0.055, IRON);
        }
        rail(m, p(0.39, -0.24), p(0.39, 0.238), 0.075, 0.07, IRON);
        let post = back + Vec3::X * x - normal * 0.045;
        rail(m, post - up * 0.209, post + up * 0.29, 0.064, 0.057, IRON);
        rail(m, p(0.45, 0.165), p(0.6, 0.211), 0.039, 0.043, IRON);
        rail(m, p(0.59, 0.204), p(0.651, 0.155), 0.04, 0.042, IRON);
        rail(m, p(0.636, 0.17), p(0.636, -0.215), 0.055, 0.038, IRON);
        rail(
            m,
            p(0.665, 0.163),
            p(0.665, -0.194),
            0.076,
            0.03,
            shade(CEDAR, 0.9),
        );
    }
}
