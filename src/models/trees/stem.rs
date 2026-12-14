use super::{Architecture, Color, Random, TAU, Tree, V, limb, mix, radial, shade};
use crate::{catalog::Bark, mesh::Mesh};

// The root collar and nursery leader precede the ten annual extensions.
// Years between samples grow only the unfinished terminal segment.
const N: usize = crate::catalog::LAST_YEAR + 2;
pub(super) struct Stem {
    points: [V; N],
    curved: bool,
    pub(super) emergence: f32,
}

impl Stem {
    pub(super) fn at(&self, year: f32) -> V {
        let u = (year + 1.).clamp(0., (N - 1) as f32);
        let i = (u as usize).min(N - 2);
        let t = u - i as f32;
        let a = self.points[i];
        let b = self.points[i + 1];
        let p = a.lerp(b, t);
        if self.curved && i > (self.emergence + 1.) as usize {
            // A bend eases out of the preceding year's direction. Use only
            // the two known segments, never a future bud. Keep height linear.
            let bend = ((a - self.points[i - 1]) - (b - a)).with_y(0.);
            p + bend * (0.63 * t * (1. - t))
        } else {
            p
        }
    }
}

impl Tree<'_> {
    pub(super) fn leader(&self, index: usize) -> Stem {
        use Architecture::*;
        let mut rng = self.stream(10 + index as u32);
        let angle = self.phase + index as f32 * TAU / 3.;
        let dir = radial(angle);
        let side = V::Y.cross(dir);
        let (reach, wave) = match self.s.architecture {
            MultiStem => (if index == 0 { 0.13 } else { 0.37 }, 0.083),
            Layered => (0.023, 0.015),
            Open if self.s.leaf_shape == crate::catalog::LeafShape::Round => (0.24, 0.12),
            Open => (0.17, 0.07),
            Standard => (0.095, 0.041),
            Umbrella => (0.13, 0.051),
        };
        let wave = self.s.growth.leader_wave.unwrap_or(wave);
        let sweep = if self.s.growth.leader_wave.is_some() {
            self.stream(47 + index as u32).range(0.82, 1.14)
        } else {
            1.
        };
        let emergence = match index {
            0 => -1.,
            1 => 0.,
            _ => 1.,
        };
        let vigor = if index == 0 {
            1.
        } else {
            rng.range(0.83, 0.96)
        };
        let origin = if index == 0 {
            V::ZERO
        } else {
            // The extra stems are basal shoots, not copies of the leader.
            dir * self.s.height_m[0] * 0.009
        };
        let points = std::array::from_fn(|i| {
            let age = i as f32 - 1.;
            if age <= emergence {
                return origin;
            }
            let height = self.s.height_m[i - 1];
            let spread = self.s.spread_m[i - 1] * 0.5;
            let extension = if index == 0 {
                height
            } else {
                (height - self.s.size(emergence).0) * vigor
            };
            // Bend away from the stool early, then straighten. Use the
            // growth unit's own length so an old fork never slides upwards.
            let splay = self.s.growth.basal_splay.unwrap_or(0.);
            let foot =
                dir * (extension * splay).min(spread * 0.39) * (1. - age.max(0.) / 18.).max(0.);
            let bend = angle + age * (1.12 + 0.07 * index as f32) * sweep;
            let lateral = dir * (reach + wave * bend.sin())
                + side * wave * (bend.cos() + rng.range(-0.4, 0.4));
            let delta = foot + lateral * spread.min(extension * 0.68);
            origin + V::Y * extension + delta.clamp_length_max(spread * 0.68)
        });
        Stem {
            points,
            emergence,
            curved: wave > 0.14,
        }
    }

    pub(super) fn wood(&self, m: &mut Mesh, stem: &Stem, index: usize) {
        let mut random = self.stream(20 + index as u32);
        let angle = self.phase + index as f32 * TAU / 3.;
        let root = stem.at(stem.emergence);
        let top = stem.at(self.year);
        let thickness = self.trunk
            * if index != 0 && self.s.architecture == Architecture::MultiStem {
                0.76
            } else {
                1.
            }
            * (top.y / self.h).sqrt();
        let ring = |p: V, rng: &mut Random| {
            let taper = (1. - p.y / top.y).max(0.).powf(0.76) * 0.94 + 0.06;
            std::array::from_fn::<_, 8, _>(|j| {
                p + radial(angle + j as f32 * TAU / 8.) * thickness * taper * rng.range(0.94, 1.06)
            })
        };
        let mut prev = ring(root, &mut random);
        let steps = if stem.curved && !m.woodland { 2. } else { 1. };
        for i in ((stem.emergence * steps) as i32 + 1)..=(self.year * steps).ceil() as i32 {
            let age = self.year.min(i as f32 / steps);
            let p = stem.at(age);
            let next = ring(p, &mut random);
            for j in 0..8 {
                let k = (j + 1) % 8;
                let face = [prev[j], prev[k], next[k], next[j]];
                let color = shade(self.s.bark, random.range(0.91, 1.06));
                m.quad(face[0], face[1], face[2], face[3], color);
                // Hold each patch on its own growth unit as the bark ages.
                let mut pattern = self.stream(
                    1000 + index as u32 * 200
                        + ((i + i32::from(stem.curved)) * 8 + j as i32) as u32,
                );
                if self.year - age >= 1. && (!m.woodland || p.y < self.h * 0.68) {
                    self.pattern(m, &mut pattern, face, color);
                }
            }
            prev = next;
        }
        let collar = stem.at((stem.emergence + 0.135).min(self.year));
        for j in 0..5 {
            let foot =
                root + radial(angle + j as f32 * TAU / 5.) * thickness * random.range(1.7, 2.4);
            limb(
                m,
                foot,
                collar,
                thickness * 0.42,
                thickness * 0.67,
                4,
                shade(self.s.bark, 0.9),
            );
        }
    }

    /// Paint the exfoliating patches or tapered cracks directly onto each
    /// trunk facet. Sample the same diagonal used when triangulating the quad.
    fn pattern(&self, m: &mut Mesh, rng: &mut Random, [a, b, c, d]: [V; 4], bark: Color) {
        let offset = (b - a).cross(c - a).normalize_or_zero() * self.trunk * 0.014;
        let p = |u: f32, v: f32| {
            offset
                + if u > v {
                    a + (b - a) * u + (c - b) * v
                } else {
                    a + (d - a) * v + (c - d) * u
                }
        };
        let x = rng.range(0.27, 0.73);
        let y = rng.range(0.28, 0.67);
        match self.s.bark_pattern {
            Bark::Exfoliating => {
                let accent = self.s.bark_accent.unwrap_or([244, 194, 139]);
                // Peeling bark exposes broad, irregular patches of fresh
                // periderm. Vary their size independently of face length.
                let probability = rng.range(0., 1.);
                if probability < 0.18 {
                    return;
                }
                let w = rng.range(0.33, 0.84);
                let h = rng.range(0.13, 0.48);
                let point =
                    |u: f32, v: f32| p((x + u * w).clamp(0., 1.), (y + v * h).clamp(0., 1.));
                let tone = mix(bark, accent, rng.range(0.52, 0.99));
                if m.woodland {
                    let top = point(-0.2, -0.95);
                    let edge = point(0.94, 0.19);
                    let base = point(-0.9, 0.62);
                    m.tri(top, point(0.65, -0.77), edge, tone);
                    m.tri(top, edge, base, tone);
                    m.tri(edge, point(0.48, 0.97), base, tone);
                    m.tri(top, base, point(-0.96, -0.28), tone);
                    return;
                }
                let center = point(0., 0.);
                let rim = [
                    point(-0.96, -0.28),
                    point(-0.22, -0.95),
                    point(0.65, -0.77),
                    point(0.94, 0.19),
                    point(0.37, 0.34),
                    point(0.48, 0.97),
                    point(-0.9, 0.62),
                ];
                for j in 0..rim.len() {
                    m.tri(center, rim[j], rim[(j + 1) % rim.len()], tone);
                }
                if m.close && probability > 0.52 {
                    m.tri(rim[2], rim[3], point(0.96, -0.61), shade(bark, 0.74));
                    m.tri(rim[0], rim[1], point(-0.95, -0.72), mix(bark, accent, 0.31));
                }
            }
            Bark::Mottled if rng.range(0., 1.) < 0.70 => {
                let accent = self.s.bark_accent.unwrap_or([249, 194, 132]);
                let tone = mix(bark, accent, rng.range(0.55, 1.));
                let w = rng.range(0.32, 0.57);
                let h = rng.range(0.15, 0.28);
                let outline = [
                    (-0.77, -0.41),
                    (-0.2, -1.),
                    (0.6, -0.48),
                    (0.85, 0.69),
                    (-0.06, 1.),
                    (-0.82, 0.43),
                ]
                .map(|(u, v)| p((x + u * w).clamp(0., 1.), y + v * h));
                m.quad(outline[0], outline[1], outline[2], outline[5], tone);
                m.quad(outline[5], outline[2], outline[3], outline[4], tone);
            }
            Bark::Fissured => {
                let dark = self.s.bark_accent.unwrap_or_else(|| shade(bark, 0.56));
                let left = p(x - 0.09, y);
                let right = p(x + 0.086, y + 0.05);
                m.tri(p(x + 0.17, 0.), right, left, dark);
                m.tri(p(x - 0.19, 1.), left, right, dark);
                m.tri(
                    left,
                    p(x - 0.26, y - 0.13),
                    p(x + 0.09, 0.15),
                    shade(bark, 1.29),
                );
            }
            _ => {}
        }
    }
}
