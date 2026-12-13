//! Diagnostic floral forms for the botanical plate. Coordinates face the viewer (+Z).
use super::shapes::{Color, Random, crown, limb, mix, shade};
use crate::{
    catalog::{FloralDetail as Detail, Species},
    mesh::Mesh,
};
use glam::{Vec3 as V, vec3};
use std::f32::consts::{PI, TAU};

fn fan(a: f32) -> V {
    vec3(a.cos(), a.sin(), 0.)
}

/// Curved petal or sepal. Length, cross-section and final curl are independent.
fn lobe(m: &mut Mesh, origin: V, length: V, width: V, curl: V, col: Color) {
    let pt = |t: f32, v: f32| {
        let wave = (PI * t).sin().max(0.).powf(0.64);
        origin
            + length * t
            + width * (wave * v * (0.62 + 0.65 * t))
            + curl * (t * t)
            + V::Z * (0.17 * wave * (v * v - 0.65) * width.length())
    };
    for i in 0..14 {
        let t = i as f32 / 14.;
        let u = t + 1. / 14.;
        for j in -5..5 {
            let v = j as f32 / 5.;
            let w = v + 0.2;
            let gain = 0.78 + 0.3 * t + 0.10 * v.abs();
            m.quad(pt(t, v), pt(u, v), pt(u, w), pt(t, w), shade(col, gain));
        }
    }
}

fn head(m: &mut Mesh, pompon: bool, c: Color, inside: Color) {
    let mut random = Random::new(943);
    let count = if pompon { 780 } else { 165 };
    crown::<16>(m, &mut random, V::ZERO, V::splat(0.76), shade(c, 0.82));
    for i in 0..count {
        let z = 1. - 2. * (i as f32 + 0.5) / count as f32;
        let d = fan(i as f32 * 2.399963) * (1. - z * z).sqrt() + V::Z * z;
        let p = d * random.range(0.9, 1.05);
        let tint = mix(c, inside, random.range(0., 0.46));
        if pompon {
            limb(m, d * 0.7, p, 0.019, 0.009, 4, tint);
            crown::<4>(m, &mut random, p, V::splat(0.029), shade(c, 1.11));
        } else {
            let u = d.cross(V::Y).normalize();
            let v = d.cross(u);
            limb(m, d * 0.63, p, 0.085, 0.107, 6, tint);
            for k in 0..4 {
                let (sin, cos) = (TAU * k as f32 / 4. + z).sin_cos();
                let petal = u * cos + v * sin;
                let mid = p + petal * 0.086;
                let across = d.cross(petal) * 0.07;
                m.tri(p, mid - across, mid + across, shade(inside, 0.81));
                m.tri(mid + across, mid - across, p + petal * 0.165 + d * 0.026, c);
            }
        }
    }
}

pub(super) fn draw(m: &mut Mesh, s: &Species) -> bool {
    use Detail::*;
    let c = s.flower_color().unwrap_or(s.accent);
    let core = s.flower_center.unwrap_or([232, 166, 43]);
    let mut rand = Random::new(501);
    let o = V::ZERO;
    let (x, y, z) = (V::X, V::Y, V::Z);
    match s.floral_detail {
        Standard => return false,
        Trumpet => super::ground::corm::trumpet(m, s, o, vec3(0.18, 0.28, 1.).normalize(), 1., c),
        LobedBell => lobed_bell(m, s, s.foliage, o, vec3(0.17, -0.87, 0.58), 1., true),
        Pompon | Globe => head(m, s.floral_detail == Pompon, c, core),
        Stellate => {
            // Narrow petals in the gaps between five broader green sepals.
            let n = s.petals.unwrap_or(5).max(3);
            for i in 0..n {
                let a = TAU * (i as f32 + 0.25) / n as f32;
                let e = fan(a);
                let d = fan(a + PI / n as f32);
                lobe(
                    m,
                    o,
                    e * 0.92,
                    z.cross(e) * 0.24,
                    -z * 0.21,
                    mix(s.foliage, c, 0.38),
                );
                lobe(m, z * 0.02, d, z.cross(d) * 0.125, z * 0.24, c);
                crown::<6>(
                    m,
                    &mut rand,
                    e * 0.22 + z * 0.12,
                    vec3(0.2, 0.18, 0.09),
                    core,
                );
            }
            let n = s.stamens.unwrap_or(10);
            for i in 0..n {
                let d = fan(i as f32 * TAU / n as f32);
                let p = d * (0.46 + 0.12 * (i % 2) as f32) + z * 0.45;
                limb(m, d * 0.24 + z * 0.16, p, 0.022, 0.014, 6, c);
                crown::<6>(m, &mut rand, p, vec3(0.047, 0.033, 0.052), [177, 109, 40]);
            }
            for i in 0..5 {
                let d = fan(i as f32 * TAU / 5.);
                limb(
                    m,
                    z * 0.21,
                    z * 0.53 + d * 0.135,
                    0.05,
                    0.018,
                    6,
                    [171, 151, 64],
                );
            }
        }
        Pea => {
            lobe(m, o, y * 0.78 - z * 0.24, x * 0.55, -x * 0.16, c);
            for k in [-1., 1.] {
                lobe(
                    m,
                    o + z * 0.06,
                    x * k * 0.73 + y * 0.17,
                    y * 0.32,
                    z * 0.45,
                    c,
                );
                lobe(
                    m,
                    o + z * 0.14,
                    x * k * 0.33 - y * 0.89,
                    x * 0.25,
                    z * 0.77 - x * k * 0.31,
                    mix(core, c, 0.62),
                );
            }
        }
        Urn => {
            let point = |i: f32, j: f32| {
                let a = TAU * j / 50.;
                let t = i / 24.;
                let radius = 0.24 + 0.32 * (PI * t).sin() + 0.12 * t.powi(15);
                vec3(
                    radius * a.cos(),
                    0.85 - t * 1.6 + t.powi(12) * 0.071 * (5. * a).cos(),
                    radius * a.sin(),
                )
            };
            for i in 0..24 {
                for j in 0..50 {
                    let (u, v) = (i as f32, j as f32);
                    m.quad(
                        point(u, v),
                        point(u + 1., v),
                        point(u + 1., v + 1.),
                        point(u, v + 1.),
                        mix(s.foliage, c, (0.6 + u * 0.1).min(1.)),
                    );
                }
            }
            limb(m, y * 0.78, y * 1.32, 0.085, 0.049, 7, s.foliage);
        }
        FreeTepals => {
            // Four free, narrow tepals with distal anthers around an arched style.
            let d = vec3(0.82, 0.51, 0.24).normalize();
            let u = z.cross(d).normalize();
            let root = -d * 1.1;
            for k in 0..4 {
                let (sn, cs) = (k as f32 * PI * 0.5 + 0.38).sin_cos();
                let side = u * sn + z * cs;
                let tip = root + d * (0.66 + 0.48 * cs) + side * 0.82;
                let length = d * 1.93 + side * 0.07;
                let width = d.cross(side) * 0.156;
                lobe(
                    m,
                    root,
                    length,
                    width,
                    tip - root - length,
                    mix(core, c, 0.56),
                );
                crown::<7>(
                    m,
                    &mut rand,
                    tip,
                    vec3(0.105, 0.082, 0.086),
                    mix(c, s.accent, 0.4),
                );
            }
            let point = |t: f32| root + d * t * 2.35 + u * (0.7 * t - 0.8 * t * t);
            for k in 0..18 {
                limb(
                    m,
                    point(k as f32 / 18.),
                    point((k + 1) as f32 / 18.),
                    0.039,
                    0.039,
                    7,
                    c,
                );
            }
            crown::<8>(m, &mut rand, point(1.), vec3(0.12, 0.09, 0.09), core);
        }
        Recurved | TwoLipped => {
            let d = vec3(0.75, 0.44, 0.49).normalize();
            let u = y.cross(d).normalize();
            let v = d.cross(u);
            let root = -d * 1.72;
            limb(m, root, o, 0.13, 0.24, 21, c);
            if s.floral_detail == Recurved {
                for i in 0..4 {
                    let (sin, cos) = (TAU * i as f32 / 4. + 0.26).sin_cos();
                    let a = u * sin + v * cos;
                    lobe(
                        m,
                        a * 0.16,
                        d * 1.22 + a * 0.21,
                        d.cross(a) * 0.142,
                        -d * 1.56 + a * 0.48,
                        c,
                    );
                }
                let tip = d * 1.4 - v * 0.36;
                limb(m, o, d * 0.7, 0.036, 0.029, 8, core);
                limb(m, d * 0.7, tip, 0.029, 0.035, 8, core);
                crown::<6>(m, &mut rand, tip, V::splat(0.087), core);
            } else {
                lobe(m, v * 0.16, d * 0.74, u * 0.35, v * 0.27, c);
                for i in -1..=1 {
                    lobe(
                        m,
                        -v * 0.14,
                        d * 0.64 + u * i as f32 * 0.34,
                        u * 0.23,
                        -v * 0.36,
                        mix(c, core, 0.4),
                    );
                }
            }
        }
    }
    true
}

/// Free petals form a bell. Each flared rim ends in three lobes.
/// https://clasificacionespecies.mma.gob.cl/wp-content/uploads/2023/01/Crinodendron_patagua_18RCE_FINAL.pdf
pub(super) fn lobed_bell(
    m: &mut Mesh,
    s: &Species,
    foliage: Color,
    base: V,
    direction: V,
    size: f32,
    study: bool,
) {
    let n = direction.normalize();
    let x = n.any_orthonormal_vector();
    let y = n.cross(x);
    let at = |a: f32| x * a.cos() + y * a.sin();
    let c = s.flower_color().unwrap_or(s.accent);
    let root = base + n * size * 0.58;
    limb(m, base, root, size * 0.052, size * 0.077, 5, foliage);
    let count = s.petals.unwrap_or(5).clamp(3, 10);
    let rows = if study { 10 } else { 3 };
    let cols = if study { 24 } else { 6 };
    for i in 0..count {
        let angle = i as f32 * TAU / count as f32;
        let d = at(angle);
        let side = n.cross(d);
        m.tri(
            root - side * size * 0.26,
            root + side * size * 0.26,
            root + (d * 0.61 + n * 0.39) * size,
            foliage,
        );
        let point = |i: usize, j: usize| {
            let t = i as f32 / rows as f32;
            let u = j as f32 / cols as f32;
            let ray = at(angle + (u - 0.5) * TAU / count as f32 * 1.03);
            let edge = (u * 3. * PI).sin().abs() * t.powi(6);
            let radius = 0.12 + 0.69 * t.sqrt() + t.powi(4) * 0.16 + edge * 0.055;
            root + (n * (t * 1.42 + edge * 0.28) + ray * radius) * size
        };
        for i in 0..rows {
            for j in 0..cols {
                let t = i as f32 / rows as f32;
                let tint = shade(c, 0.82 + t * 0.24);
                m.quad(
                    point(i, j),
                    point(i + 1, j),
                    point(i + 1, j + 1),
                    point(i, j + 1),
                    tint,
                );
            }
        }
    }
    if study || m.close {
        let count = s.stamens.unwrap_or(15).clamp(1, 24);
        for i in 0..count {
            let d = at(i as f32 * TAU / count as f32);
            let end = root + (d * 0.38 + n * (1.12 + (i % 3) as f32 * 0.093)) * size;
            if !study {
                let w = d.cross(n) * size * 0.047;
                m.tri(root, end - w * 0.34, end + w * 0.34, c);
                m.tri(
                    end - w,
                    end + w,
                    end + n * size * 0.17,
                    s.flower_center.unwrap_or([212, 144, 61]),
                );
                continue;
            }
            limb(m, root, end, size * 0.022, size * 0.015, 3, c);
            limb(
                m,
                end,
                end + n * size * 0.16,
                size * 0.057,
                size * 0.029,
                4,
                s.flower_center.unwrap_or([212, 144, 61]),
            );
        }
        limb(
            m,
            root,
            root + n * size * 1.42,
            size * 0.081,
            size * 0.039,
            6,
            [180, 185, 104],
        );
    }
}
