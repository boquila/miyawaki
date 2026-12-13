//! Static architectural scale references. Local units are fractions of stature.
use super::shapes::{Color, limb};
use crate::mesh::Mesh;
use glam::{Vec3, vec3};
use std::f32::consts::TAU;

pub(crate) const ADULT: f32 = 1.70;
pub(crate) const CHILD: f32 = 1.22;

fn oval(m: &mut Mesh, center: Vec3, r: Vec3, color: Color) {
    let ring = |v: f32| {
        let (s, c) = (v * TAU).sin_cos();
        std::array::from_fn::<_, 10, _>(|i| {
            let (x, z) = (TAU * i as f32 / 10.).sin_cos();
            center + r * vec3(x * c, s, z * c)
        })
    };
    let mut prev = ring(-0.25);
    for v in [-0.16, -0.075, 0., 0.075, 0.16, 0.25] {
        let next = ring(v);
        for i in 0..10 {
            let j = (i + 1) % 10;
            m.quad(prev[i], prev[j], next[j], next[i], color);
        }
        prev = next;
    }
}

pub(crate) fn figure(m: &mut Mesh, child: bool) {
    let shirt = if child { [222, 88, 43] } else { [243, 191, 83] };
    let pants = if child { [42, 104, 121] } else { [52, 69, 87] };
    let skin = [196, 134, 96];
    let hair = [68, 48, 42];
    let shoe = [245, 240, 217];
    let head = if child { 0.087 } else { 0.067 };
    let shoulder = if child { 0.776 } else { 0.813 };
    let hip = if child { 0.47 } else { 0.51 };
    let lead = if child { -1. } else { 1. };
    let neck = vec3(0., shoulder, 0.015);
    limb(m, neck, vec3(0., 1. - head, 0.024), 0.041, 0.035, 9, skin);
    let face = vec3(0., 1. - head, 0.024);
    oval(m, face, vec3(0.75, 1., 0.83) * head, skin);
    oval(
        m,
        face + vec3(0., 0.22, -0.21) * head,
        vec3(0.83, 0.78, 0.86) * head,
        hair,
    );
    oval(
        m,
        face + vec3(0., -0.16, 0.79) * head,
        vec3(0.14, 0.17, 0.15) * head,
        skin,
    );
    if child {
        oval(
            m,
            face + vec3(0., 0.46, 0.73) * head,
            vec3(0.9, 0.10, 0.69) * head,
            [41, 105, 143],
        );
        oval(
            m,
            face + vec3(0., 0.51, -0.05) * head,
            vec3(0.87, 0.49, 0.94) * head,
            [57, 139, 170],
        );
    }
    for side in [-1., 1.] {
        let stride = side * lead;
        let x = 0.052 * side;
        let thigh = vec3(x, hip, 0.);
        let knee = vec3(x, hip * 0.52, 0.042 + 0.07 * stride);
        let heel = vec3(x, 0.049, 0.135 * stride);
        limb(m, thigh, knee, 0.054, 0.039, 9, pants);
        oval(m, knee, Vec3::splat(0.039), pants);
        limb(m, knee, heel, 0.039, 0.026, 9, pants);
        oval(
            m,
            heel + vec3(0., -0.013, 0.029),
            vec3(0.034, 0.032, 0.071),
            pants,
        );
        oval(
            m,
            heel + vec3(0., -0.037, 0.033),
            vec3(0.035, 0.012, 0.073),
            shoe,
        );

        let arm = neck + vec3(0.101 * side, -0.014, -0.012);
        let elbow = arm + vec3(0.034 * side, -0.153, -0.074 * stride);
        let wrist = elbow + vec3(-0.003 * side, -0.136, 0.058 - 0.067 * stride);
        oval(m, arm, Vec3::splat(0.042), shirt);
        limb(m, arm, elbow, 0.042, 0.03, 9, shirt);
        oval(m, elbow, Vec3::splat(0.03), skin);
        limb(m, elbow, wrist, 0.029, 0.018, 8, skin);
        oval(m, wrist, vec3(0.021, 0.038, 0.024), skin);
        oval(
            m,
            face + vec3(0.73 * side, -0.1, 0.) * head,
            vec3(0.13, 0.2, 0.12) * head,
            skin,
        );
    }
    oval(m, vec3(0., hip, 0.), vec3(0.106, 0.066, 0.071), pants);
    let waist = vec3(0., hip - 0.01, 0.);
    let chest = neck - Vec3::Y * 0.053;
    // Elliptical sections, wider through the shoulders.
    let mut last = [waist; 12];
    for (p, w, d) in [
        (waist, 0.11, 0.078),
        (waist + Vec3::Y * 0.11, 0.096, 0.068),
        (chest, 0.119, 0.082),
        (neck, 0.105, 0.056),
        (neck + Vec3::Y * 0.021, 0.044, 0.041),
    ] {
        let ring = std::array::from_fn::<_, 12, _>(|i| {
            let (u, v) = (TAU * i as f32 / 12.).sin_cos();
            p + vec3(u * w, 0., d * v)
        });
        for i in 0..12 {
            let j = (i + 1) % 12;
            m.quad(last[i], last[j], ring[j], ring[i], shirt);
        }
        last = ring;
    }
    if child {
        let bag = chest - vec3(0., 0.033, 0.08);
        oval(m, bag, vec3(0.096, 0.123, 0.052), [39, 90, 111]);
        oval(
            m,
            bag - vec3(0., 0.037, 0.035),
            vec3(0.079, 0.056, 0.031),
            [67, 151, 154],
        );
    }
}

#[test]
fn scale_reaches_from_ground_to_crown() {
    for child in [true, false] {
        let mut m = Mesh::default();
        figure(&mut m, child);
        let y = || m.vertices.iter().map(|v| v[1]);
        assert!(y().min_by(f32::total_cmp).unwrap().abs() < 1e-6);
        assert!((y().max_by(f32::total_cmp).unwrap() - 1.).abs() < 1e-6);
    }
}
