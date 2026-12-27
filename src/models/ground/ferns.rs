//! A frond arches from the rhizome. Pinnae grow along its midrib, with
//! secondary divisions or small fans on the more finely divided forms.
use super::*;
use crate::catalog::{Frond, Season};

struct Axis {
    root: Vec3,
    reach: Vec3,
    height: Vec3,
    upright: f32,
}

impl Axis {
    fn at(&self, t: f32) -> Vec3 {
        // A short, nearly vertical stalk bends outwards. The older,
        // spreading fronds turn down at their tips.
        let arch = 1. - self.upright;
        self.root * (1. - t)
            + self.reach * (t * (0.46 + t * 0.54) * (1. - self.upright * 0.77))
            + self.height * t * (1. + arch * (0.92 - 1.69 * t))
    }
}

pub(in crate::models) fn draw(
    m: &mut Mesh,
    s: &Seasonal<'_>,
    h: f32,
    r: f32,
    year: f32,
    rng: &mut Random,
    retention: f32,
) {
    let phase = rng.range(0., TAU);
    let cohorts = Cohorts::new(year, rng);
    let count = (s.crown_density * 14.).round().clamp(7., 26.) as usize;
    let stem = s.petiole.unwrap_or(s.bark);
    let height = UP * (h * retention.sqrt());
    let pairs = s.division_pairs.unwrap_or(12) as usize;
    let pairs = if m.close { pairs } else { pairs.min(9) };
    let (start, width) = match s.frond {
        Frond::Pinnate => (0.21, 0.2),
        Frond::Divided => (0.34, 0.39),
        Frond::Maidenhair => (0.48, 0.32),
    };
    for i in 0..count {
        let mut rng = cohorts.random(i);
        let born = cohorts.born(i, count / 2, count, 5.);
        let extension = cohorts.extension(born, 1.1);
        if extension < 0.01 || (i > 1 && rng.range(0., 1.) > retention) {
            continue;
        }
        let spread = radial(phase + GOLDEN_ANGLE * i as f32 + rng.range(-0.15, 0.15));
        let creeping = s.frond == Frond::Maidenhair;
        // Separate fronds as a short rhizome extends over the soil. In a
        // maidenhair the longer creeping axis creates a wider colony.
        let base = if creeping {
            radial(phase) * rng.range(-0.31, 0.31)
        } else {
            spread * rng.range(0.02, 0.09)
        };
        let axis = Axis {
            root: base * r,
            reach: spread * r * extension,
            height: height * extension,
            upright: match i {
                0 => 1.,
                1 => 0.,
                _ => rng.range(0.06, 0.86) + 0.12 * (1. - extension),
            },
        };
        let tint = shade(
            mix(s.foliage, s.accent, 1. - extension),
            rng.range(0.82, 1.17),
        );
        let side = UP.cross(spread);
        let size = r * extension;
        let girth = size * if creeping { 0.005 } else { 0.011 };
        let segments = if m.close { 14 } else { 6 };
        for j in 0..segments {
            let t = j as f32 / segments as f32;
            let end = (j + 1) as f32 / segments as f32;
            let a = axis.at(t);
            let b = axis.at(end);
            let w = girth * (1. - t * 0.8);
            if m.close {
                limb(m, a, b, w, girth * (1. - end * 0.8), 4, stem);
            } else {
                m.quad(a - side * w, a + side * w, b + side * w, b - side * w, stem);
            }
        }
        let spacing = (1. - start) / pairs as f32;
        for j in 0..pairs {
            let u = (j as f32 + 0.25) / pairs as f32;
            let taper = if s.frond == Frond::Pinnate {
                (u * TAU * 0.44 + 0.38).sin().max(0.03).sqrt()
            } else {
                (1. - u).powf(0.71)
            };
            for sign in [-1., 1.] {
                let t = start + spacing * (j as f32 + sign * 0.17);
                let base = axis.at(t);
                let run = axis.at((t + spacing).min(1.)) - base;
                let span = size * width * taper * s.leaf_scale;
                let tip = base
                    + (side * sign - UP * 0.14) * span
                    + run.normalize_or_zero() * (span * 0.33);
                let color = shade(tint, rng.range(0.92, 1.09));
                if s.frond == Frond::Pinnate {
                    let mid = base.lerp(tip, 0.53) + UP * span * 0.13;
                    blade(m, base, mid, tip, run * 0.46, color);
                } else {
                    divided(m, s, base, tip, run, color);
                }
            }
        }
    }
    if m.season == Season::Spring {
        // The circinate tip of an unfurling spring frond.
        let d = radial(phase + rng.range(1.7, 3.2));
        let center = height * rng.range(0.54, 0.86) + d * r * 0.19;
        let width = r.min(h)
            * if s.frond == Frond::Maidenhair {
                0.031
            } else {
                0.057
            };
        let mut last = center - d * width;
        limb(m, Vec3::ZERO, last, width * 0.21, width * 0.16, 5, stem);
        let steps = if m.close { 26 } else { 13 };
        for i in 1..=steps {
            let t = i as f32 / steps as f32;
            let (sin, cos) = (t * TAU * 1.44).sin_cos();
            let next = center + (UP * sin - d * cos) * width * (1. - t * 0.87);
            limb(m, last, next, width * 0.16, width * 0.16, 4, s.accent);
            last = next;
        }
    }
}

fn divided(m: &mut Mesh, s: &Species, base: Vec3, tip: Vec3, run: Vec3, color: Color) {
    let stem = s.petiole.unwrap_or(s.bark);
    let maidenhair = s.frond == Frond::Maidenhair;
    let n = match (maidenhair, m.close) {
        (true, true) => 4,
        (true, false) => 2,
        (false, true) => 10,
        (false, false) => 4,
    };
    let edge = (tip - base) / n as f32;
    let w = run * if maidenhair { 0.019 } else { 0.055 };
    m.tri(
        base - w,
        base + w,
        tip,
        if maidenhair { stem } else { color },
    );
    for j in 0..n {
        let t = (j as f32 + 0.18) / n as f32;
        let at = base.lerp(tip, t);
        for sign in [-1., 1.] {
            let extent = run * sign * (0.51 - t * 0.29);
            let end = at + extent + edge * 0.51;
            if maidenhair {
                // Dark stalks terminate in a fan with a scalloped edge.
                let foot = at.lerp(end, 0.25);
                m.tri(at, foot - edge * 0.043, foot + edge * 0.043, stem);
                let mut last = end - edge * 0.53 - extent * 0.27;
                let lobes = if m.close { 5 } else { 2 };
                for k in 1..=lobes {
                    let v = 2. * k as f32 / lobes as f32 - 1.;
                    let point = end + edge * (0.53 * v) - extent * (0.27 * v * v);
                    let lobe = last.lerp(point, 0.5) + extent * 0.09;
                    m.tri(foot, last, lobe, color);
                    m.tri(foot, lobe, point, shade(color, 1.11));
                    last = point;
                }
            } else {
                let lower = s.leaf_underside.unwrap_or(color);
                let tint = mix(color, lower, 0.19);
                m.tri(at, end, at + edge * 0.87, color);
                if m.close {
                    // Coarsen the third and fourth divisions to a few teeth.
                    for k in 0..3 {
                        let u = k as f32 / 3.;
                        let p = (at + edge * 0.8).lerp(end, u);
                        m.tri(p, p + edge * 0.28 + extent * 0.18, p + extent * 0.3, tint);
                    }
                }
            }
        }
    }
}

pub(in crate::models) fn proxy(
    m: &mut Mesh,
    base: Vec3,
    height: Vec3,
    radius: f32,
    phase: f32,
    s: &Seasonal<'_>,
    middle: bool,
) {
    let count = if middle { 10 } else { 6 };
    let height = height * s.retention(m.season).max(0.07).sqrt();
    for i in 0..count {
        // Keep six of the original ten directions and inclinations so the
        // surviving fronds stay put across the transition.
        let i = if middle { i } else { [0, 1, 2, 4, 7, 9][i] };
        let dir = radial(phase + i as f32 * GOLDEN_ANGLE);
        let axis = Axis {
            root: Vec3::ZERO,
            reach: dir * radius,
            height,
            upright: (i * 7 % 10) as f32 / 9.,
        };
        let width = UP.cross(dir)
            * radius
            * if s.frond == Frond::Pinnate {
                0.17
            } else {
                0.27
            };
        if middle {
            let mut last = base;
            for j in 1..=6 {
                let t = j as f32 / 6.;
                let p = base + axis.at(t);
                m.tri(last - width * 0.05, last + width * 0.05, p, s.bark);
                if j > 1 {
                    let w = width * (1.25 - t);
                    let fold = last.lerp(p, 0.62);
                    m.tri(last, fold - w, p, s.foliage);
                    m.tri(last, fold + w, p, shade(s.foliage, 1.13));
                }
                last = p;
            }
        } else {
            let mid = base + axis.at(0.61);
            let tip = base + axis.at(1.);
            let width = width * if m.woodland { 0.57 } else { 0.81 };
            m.tri(base, mid + width, mid - width, s.foliage);
            m.tri(mid + width, mid - width, tip, shade(s.foliage, 1.13));
        }
    }
}
