//! A clump of corms with separate leafless scapes. Both views use
//! the same flared perianth and alternating stamens and staminodes.
use super::*;

pub(super) fn draw(
    m: &mut Mesh,
    s: &Seasonal<'_>,
    h: f32,
    r: f32,
    phase: f32,
    bloom: Option<Color>,
    cohorts: &Cohorts,
) {
    let clump = ((r - 0.045) / 0.08).clamp(0., 1.);
    for i in 0..3 {
        let age = cohorts.extension(cohorts.born(i, 1, 3, 5.), 1.3);
        if age <= 0. {
            continue;
        }
        let d = radial(phase + i as f32 * TAU / 3.);
        let root = d * r * clump * 0.42;
        let length = r * (1. - clump * 0.42) * age;
        let count = if i == 1 || age < 0.7 { 2 } else { 3 };
        for j in 0..count {
            let dir = radial(phase + (i as f32 + j as f32 * 0.88) * TAU / 3.);
            let span = length * (1. - j as f32 * 0.205);
            let across = UP.cross(dir) * length * 0.061 * s.leaf_scale;
            let point = |u: f32| {
                root + dir * span * u
                    + UP * h * age * (0.62 * u * (1. - u) + u * (0.15 + 0.19 * j as f32))
            };
            let edge = |u: f32, sign: f32| {
                point(u) + (across * sign + UP * across.length() * 0.43) * (1. - u.powi(5))
            };
            for k in 0..8 {
                let t = k as f32 / 8.;
                for sign in [-1., 1.] {
                    m.quad(
                        point(t),
                        edge(t, sign),
                        edge(t + 0.125, sign),
                        point(t + 0.125),
                        shade(s.foliage, 1. + sign * 0.12 + t * 0.15),
                    );
                }
            }
        }
        if let Some(color) = bloom
            && age > 0.67
        {
            let size = (h * 0.265 * s.flower_scale).min(0.04) * age;
            let axis = (UP + d * 0.35).normalize();
            let top =
                root + UP * (h * age * (1. - i as f32 * 0.074) - size * axis.y) + d * length * 0.12;
            limb(m, root, top, size * 0.029, size * 0.018, 5, s.bark);
            trumpet(m, s, top, axis, size, color);
        }
    }
}

pub(in crate::models) fn trumpet(
    m: &mut Mesh,
    s: &Species,
    root: Vec3,
    axis: Vec3,
    len: f32,
    color: Color,
) {
    let x = axis.any_orthonormal_vector();
    let y = axis.cross(x);
    let at = |t: f32| root + axis * len * t;
    let ray = |a: f32| x * a.cos() + y * a.sin();
    let pale = s.flower_center.unwrap_or([246, 244, 232]);
    let n = s.petals.unwrap_or(6).clamp(3, 10);
    for j in 0..n {
        let turn = j as f32 * TAU / n as f32;
        let dir = ray(turn);
        let side = axis.cross(dir);
        let rim = |a: f32| at(0.47) + ray(a) * len * 0.088;
        let half = std::f32::consts::PI / n as f32;
        let a = rim(turn - half);
        let b = rim(turn + half);
        m.quad(
            root + ray(turn - half) * len * 0.045,
            root + ray(turn + half) * len * 0.045,
            b,
            a,
            mix(color, pale, 0.56),
        );
        let mid = at(0.59) + dir * len * 0.134;
        let fold = at(0.82) + dir * len * 0.29;
        let tip = at(0.97) + dir * len * 0.32;
        m.tri(a, b, mid, pale);
        for (start, sign) in [(a, -1.), (b, 1.)] {
            let w = side * len * sign;
            let outer = fold + w * 0.143 - dir * len * 0.038;
            let lip = mid + w * 0.096;
            let tint = shade(color, 1. + sign * 0.084);
            m.quad(start, lip, mid, rim(turn), pale);
            m.quad(mid, lip, outer, fold, tint);
            m.quad(fold, outer, tip + w * 0.085 - axis * len * 0.033, tip, tint);
            for k in 0..4 {
                let foot = mid + w * (0.018 * k as f32);
                m.tri(
                    foot,
                    foot + w * 0.007,
                    foot + axis * len * 0.073 - dir * len * 0.047,
                    pale,
                );
            }
        }
        let fertile = j % 2 == 0;
        let base = at(0.43) + dir * len * 0.04;
        let end = at(if fertile { 0.72 } else { 0.62 }) + dir * len * 0.068;
        limb(m, base, end, len * 0.009, len * 0.006, 4, pale);
        if fertile {
            bud(
                m,
                end,
                end + axis * len * 0.065,
                len * 0.022,
                s.anther.unwrap_or(POLLEN),
            );
        }
    }
}
