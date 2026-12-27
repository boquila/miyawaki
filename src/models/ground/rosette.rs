//! Bromeliads form a widening rosette, smaller offsets and either a branched
//! flowering stalk (Puya) or a compact head among the leaves.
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
    let count = (s.crown_density * 23.).clamp(7., 48.) as usize;
    let compact = s.inflorescence == Head::Capitulum;
    for i in 0..count {
        let born = cohorts.born(i, count / 3, count, 8.4);
        let extension = cohorts.extension(born, 1.8);
        if extension < 0.01 {
            continue;
        }
        let mut rng = cohorts.random(i);
        // New leaves start upright and arch outwards as the rosette expands.
        let rank = i as f32 / count as f32;
        let t = if compact && i == 1 {
            1.
        } else if i == 0 {
            0.
        } else {
            1. - (1. - rank) * cohorts.extension(born, 4.8)
        };
        let d = radial(phase + GOLDEN_ANGLE * i as f32);
        let width = UP.cross(d) * r * extension * s.leaf_scale;
        let c = shade(s.foliage, rng.range(0.77, 1.22));
        let reach = d * r * extension * (1. - t * 0.71);
        let rise = UP * h * extension;
        let (mid, tip) = if compact {
            let peak = if i == 1 { 1. } else { rng.range(0.72, 0.93) };
            (
                reach * 0.54 + rise * (0.49 + 0.28 * t),
                reach + rise * (peak * (0.12 + 0.88 * t)),
            )
        } else {
            (
                reach * 0.57 + rise * (0.14 + t * 0.22),
                reach + rise * (rng.range(0.04, 0.12) + t * 0.43),
            )
        };
        strap(m, Vec3::ZERO, mid, tip, width, c, false);
    }
    offsets(m, s, h, r, phase, cohorts);
    if let Some(color) = bloom {
        if compact {
            head(m, s, h, r, phase, color);
        } else {
            stalk(m, s, h, r, phase, color, cohorts);
        }
    }
}

fn head(m: &mut Mesh, s: &Species, h: f32, r: f32, phase: f32, color: Color) {
    let lateral = s.architecture == crate::catalog::Architecture::Open;
    let bract = s.scape.unwrap_or(s.foliage);
    let axis = radial(phase);
    let at = if lateral {
        axis * r * 0.46 + UP * h * 0.47
    } else {
        UP * h * 0.63
    };
    let size = (r * 0.17 * s.flower_scale).min(h * 0.18);
    limb(m, Vec3::ZERO, at, size * 0.19, size * 0.43, 6, bract);
    for k in 0..15 {
        let dir = radial(phase + k as f32 * GOLDEN_ANGLE);
        let side = UP.cross(dir) * size * 0.49;
        let mid = at + dir * size * 0.94;
        let tip = mid + (dir * 1.27 + UP * (0.36 + 0.22 * (k % 3) as f32)) * size;
        blade(
            m,
            at - UP * size,
            mid,
            tip,
            side,
            shade(bract, 0.82 + 0.08 * (k % 5) as f32),
        );
    }
    let count = s.flowers_per_cluster.unwrap_or(16).clamp(1, 40);
    for i in 0..count {
        let t = (i as f32 / count as f32).sqrt();
        let dir = radial(phase + GOLDEN_ANGLE * i as f32);
        let tip = at + (dir * t + UP * (1.21 - t * t * 0.61)) * size;
        let base = at.lerp(tip, 0.39);
        let width = size * 0.17;
        limb(
            m,
            base,
            tip,
            width * 0.48,
            width,
            if m.close { 6 } else { 3 },
            color,
        );
        for j in 0..3 {
            let ray = radial(i as f32 + TAU * j as f32 / 3.);
            let w = UP.cross(ray) * width * 0.86;
            let p = tip + ray * width * 1.27;
            m.tri(p - w, p + w, tip + UP * width * 1.24, shade(color, 1.14));
        }
        bud(
            m,
            tip,
            tip + UP * width * 1.83,
            width * 0.48,
            s.flower_center.unwrap_or(POLLEN),
        );
    }
}

fn strap(m: &mut Mesh, anchor: Vec3, mid: Vec3, tip: Vec3, width: Vec3, c: Color, offset: bool) {
    if m.close {
        let mut last = [anchor; 3];
        for j in 1..=16 {
            let u = j as f32 / 16.;
            let center = anchor * (1. - u) * (1. - u) + tip * u * u + mid * 2. * u * (1. - u);
            let edge = width * 0.114 * (1. - u).powf(0.65);
            let next = [
                center - edge,
                center - UP * edge.length() * 0.44,
                center + edge,
            ];
            for k in 0..2 {
                m.quad(
                    last[k],
                    next[k],
                    next[k + 1],
                    last[k + 1],
                    shade(c, 0.85 + k as f32 * 0.24),
                );
            }
            if j > 3 && j < 16 {
                for k in [0, 2] {
                    let side = k as f32 - 1.;
                    let tooth = last[k] + width * side * 0.027 - (next[k] - last[k]) * 0.34;
                    m.tri(last[k], last[k].lerp(next[k], 0.51), tooth, shade(c, 0.68));
                }
            }
            last = next;
        }
        return;
    }
    blade(m, anchor, mid, tip, width * 0.13, c);
    if offset {
        return;
    }
    for sign in [-1., 1.] {
        for j in 0..4 {
            let u = (j as f32 + 0.2) * 0.23;
            let tooth = mid.lerp(tip, u) + width * (0.13 * sign * (1. - u));
            m.tri(
                tooth,
                tooth + (tip - mid) * 0.1,
                tooth + width * sign * 0.043,
                shade(c, 1.18),
            );
        }
    }
}

/// A branching Puya clump produces small basal rosettes at different
/// times. Only the leading rosette carries a flowering stalk in this model.
fn offsets(m: &mut Mesh, s: &Seasonal<'_>, h: f32, r: f32, phase: f32, cohorts: &Cohorts) {
    let count = if s.architecture == crate::catalog::Architecture::Open {
        2
    } else {
        3
    };
    for i in 0..count {
        let mut rng = cohorts.random(i + 128);
        let born = 2.4 + i as f32 * 2.6 + rng.range(-0.49, 0.49);
        let extension = cohorts.extension(born, 3.5);
        if extension < 0.01 {
            continue;
        }
        let angle = phase + 1.65 + GOLDEN_ANGLE * i as f32 + rng.range(-0.31, 0.31);
        let anchor = radial(angle) * r * rng.range(0.45, 0.59);
        let leaves = 13;
        for j in 0..leaves {
            let age = cohorts.extension(born + 0.18 * j as f32, 1.16);
            if age < 0.01 {
                continue;
            }
            let t = j as f32 / leaves as f32;
            let dir = radial(angle + j as f32 * GOLDEN_ANGLE);
            let span = r * 0.41 * extension * age;
            let rise = UP * h * 0.22 * extension * age;
            let reach = span * dir * (1. - t * 0.74);
            let mid = anchor + reach * 0.59 + rise * (0.34 + t * 0.31);
            let tip = anchor + reach + rise * (rng.range(0.13, 0.28) + t * 0.81);
            let width = UP.cross(dir) * span * s.leaf_scale;
            let color = shade(s.foliage, rng.range(0.80, 1.25));
            strap(m, anchor, mid, tip, width, color, true);
        }
    }
}

fn stalk(
    m: &mut Mesh,
    s: &Seasonal<'_>,
    h: f32,
    r: f32,
    phase: f32,
    color: Color,
    cohorts: &Cohorts,
) {
    let open = s.architecture == crate::catalog::Architecture::Open;
    let radius = (0.12 * r * s.flower_scale).min(h * 0.24).min(r * 0.36);
    let c = s.scape.unwrap_or_else(|| shade(s.foliage, 1.14));
    let core_color = s.flower_center.unwrap_or(POLLEN);
    let apex_h = h - radius * if open { 2.25 } else { 1.92 };
    let mut rng = cohorts.random(64);
    let end = UP * apex_h + radial(phase + rng.range(-0.15, 0.15)) * r * 0.042;
    let base = end * (1. - 0.32 * h / apex_h);
    let stalk = 0.046 * r;
    limb(m, Vec3::ZERO, end, stalk, stalk * 0.72, 4, c);
    let n = s.flowers_per_cluster.unwrap_or(11).clamp(1, 15);
    for j in 0..n {
        let t = j as f32 / n as f32;
        let turn = phase + j as f32 * GOLDEN_ANGLE;
        let dir = radial(turn);
        let foot = end.lerp(base, t);
        let root = foot + dir * r * 0.062;
        limb(m, foot, root, stalk * 0.69, stalk * 0.42, 3, c);
        let tip = root
            + (UP * if open { 1.32 } else { 1.92 }
                + dir * (0.76 + 0.9 * t) * if open { 1.6 } else { 1. })
                * radius;
        limb(m, root, tip, radius * 0.25, radius * 0.028, 3, c);
        // Open Puya branches bear spaced flowers right up to the
        // apex. Dense forms leave a projecting sterile perch.
        let flowers = if open { 5 } else { 8 };
        for k in 0..flowers {
            let d = radial(turn + k as f32 * GOLDEN_ANGLE);
            let p = root.lerp(tip, k as f32 * if open { 0.25 } else { 0.071 });
            let mouth = p + radius * (d * 0.98 + UP * 0.66);
            let width = UP.cross(d) * radius * 0.49;
            let rim = UP * radius * 0.29;
            if m.close {
                let tube = mouth - p;
                let face = tube.normalize();
                let side = width.normalize();
                let up = face.cross(side);
                limb(m, p, mouth, radius * 0.15, radius * 0.27, 8, color);
                for k in 0..3 {
                    let (sin, cos) = (TAU * k as f32 / 3.).sin_cos();
                    let out = up * cos + side * sin;
                    super::macro_view::Petal {
                        origin: mouth + out * radius * 0.16 - tube * 0.23,
                        outward: (out * 0.28 + face * 0.51) * radius,
                        across: (side * cos - up * sin) * radius * 0.32,
                        axis: -out * radius,
                        width: 1.,
                        roll: 0.32,
                        pointed: true,
                        marked: false,
                        color,
                        throat: shade(color, 0.77),
                    }
                    .sample::<4>(m);
                }
                bud(
                    m,
                    mouth - tube * 0.076,
                    mouth + tube * 0.24,
                    radius * 0.14,
                    core_color,
                );
                continue;
            }
            // Three flaring tepals and the open throat of a Puya tube.
            let a = mouth + rim;
            let b = mouth - width - rim;
            let e = mouth + width - rim;
            m.tri(p, a, b, color);
            m.tri(p, b, e, shade(color, 0.8));
            m.tri(p, e, a, shade(color, 1.18));
            m.tri(a, b, e, shade(core_color, 0.85));
        }
    }
}
