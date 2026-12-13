use super::{Architecture, Color, Random, TAU, Tree, V, limb, mix, radial, shade};
use crate::{catalog::Bark, mesh::Mesh};

const N: usize = 10;

pub(super) struct Stem([V; N + 1]);

impl Stem {
    /// Keep every branch base on the actual polyline, even on contorted leaders.
    pub fn at(&self, t: f32) -> V {
        let u = t * N as f32;
        let i = (u as usize).min(N - 1);
        self.0[i].lerp(self.0[i + 1], u - i as f32)
    }
}

impl Tree<'_> {
    pub(super) fn stem(&self, m: &mut Mesh, index: usize, rng: &mut Random) -> Stem {
        use Architecture::*;
        let angle = self.phase + index as f32 * TAU / 3.;
        let dir = radial(angle);
        let side = V::Y.cross(dir);
        let multi = self.s.architecture == MultiStem;
        let thickness = self.trunk * if multi { 0.73 } else { 1. };
        let (reach, wave) = match self.s.architecture {
            MultiStem => (if index == 0 { 0.09 } else { 0.39 }, 0.087),
            Layered => (0.023, 0.015),
            Open if self.s.leaf_shape == crate::catalog::LeafShape::Round => (0.24, 0.128),
            Open => (0.17, 0.066),
            Standard => (0.095, 0.041),
            Umbrella => (0.15, 0.031),
        };
        let height = self.h
            * if index == 0 {
                0.993
            } else {
                rng.range(0.73, 0.91)
            };
        let stem = Stem(std::array::from_fn(|i| {
            let t = i as f32 / N as f32;
            let bend = t * TAU * (1.18 + 0.19 * index as f32);
            let root = if multi {
                dir * thickness * 0.93
            } else {
                V::ZERO
            };
            // Begin nearly upright, then let each co-leader turn at a different
            // height. Shared bends make an artificial loop around the base.
            let sway = (t * 3.2).min(1.) * wave;
            let offset = dir * (reach * (t * 1.72).min(1.) + sway * (bend * 1.37).sin())
                + side * sway * ((bend + angle).sin() + rng.range(-0.36, 0.36) * t);
            root + V::Y * height * t + offset * self.r
        }));
        let mut previous = [V::ZERO; 8];
        for (i, p) in stem.0.iter().enumerate() {
            let t = i as f32 / N as f32;
            let width = if i == 0 {
                1.64
            } else {
                (1. - t).powf(0.84) + 0.055
            };
            let ring: [V; 8] = std::array::from_fn(|j| {
                let spoke = radial(angle + j as f32 * TAU / 8.);
                *p + spoke * thickness * width * rng.range(0.96, 1.04)
            });
            if i > 0 {
                for j in 0..8 {
                    let k = (j + 1) % 8;
                    let face = [previous[j], previous[k], ring[k], ring[j]];
                    let bark = shade(self.s.bark, rng.range(0.88, 1.07));
                    m.quad(face[0], face[1], face[2], face[3], bark);
                    if i <= 7 {
                        self.pattern(m, rng, face, bark);
                    }
                }
            }
            previous = ring;
        }
        for i in 0..4 {
            let foot =
                stem.0[0] + radial(angle + i as f32 * TAU / 4.) * thickness * rng.range(1.9, 2.7);
            limb(
                m,
                foot,
                stem.at(0.033),
                thickness * 0.17,
                thickness * 0.66,
                4,
                shade(self.s.bark, 0.91),
            );
        }
        stem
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
            Bark::Mottled if rng.range(0., 1.) < 0.70 => {
                let accent = self.s.bark_accent.unwrap_or([249, 194, 132]);
                let tone = mix(bark, accent, rng.range(0.32, 0.95));
                let w = rng.range(0.22, 0.41);
                let h = rng.range(0.11, 0.28);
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
