//! Shared geometry for drawing, locating visitors and excluding planting points.
use super::{Mesh, Random, Site, Vec3, path_profile, vec3};
use serde::{Deserialize, Serialize};
use std::f32::consts::TAU;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Garden {
    #[default]
    Meadow,
    Lagoon,
    Plaza,
    Boardwalk,
}

pub fn deck(z: f32) -> f32 {
    2.8 * (z * 0.39).sin()
}
fn shore(a: f32) -> f32 {
    4.05 + 0.38 * (a * 3.).sin() + 0.16 * (a * 5.).cos()
}

impl Garden {
    pub fn excludes(self, path: bool, site: Site, x: f32, z: f32) -> bool {
        match self {
            Self::Meadow => {
                let (mid, w) = path_profile(z, site);
                path && (x - mid).abs() < w * 1.09 + 0.16
            }
            Self::Lagoon => {
                let u = x / 1.36;
                let r = u.hypot(z);
                (r < 4.9 && r < shore(z.atan2(u)) + 0.26)
                    || path && ((r - 7.15).abs() < 1.13 || (z > 7. && x.abs() < 1.31))
            }
            Self::Plaza => {
                let r = x.hypot(z);
                path && ((2.20..6.52).contains(&r) || r >= 6. && x.abs().min(z.abs()) < 1.3)
            }
            Self::Boardwalk => path && (x - deck(z)).abs() < 1.65,
        }
    }

    pub fn surface(self, m: &mut Mesh, site: Site, path: bool) {
        let stone = [192, 166, 124];
        let pale = [231, 209, 173];
        let edge = [153, 125, 86];
        match self {
            Self::Meadow => {}
            Self::Boardwalk if path => {
                let n = (site.depth / 0.18).ceil() as usize;
                let point = |i: usize, x: f32, y: f32| {
                    let z = site.depth * i as f32 / n as f32 - site.z();
                    vec3(deck(z) + x, y, z)
                };
                for i in 0..n {
                    let wood = [
                        [188, 134, 85],
                        [202, 151, 98],
                        [197, 144, 89],
                        [207, 157, 107],
                        [188, 138, 88],
                    ][i % 5];
                    for (l, r, y, c) in [
                        (-1.39, 1.39, 0.014, [112, 83, 60]),
                        (-1.3, 1.3, 0.025, wood),
                        (-1.4, -1.31, 0.033, edge),
                        (1.31, 1.4, 0.033, edge),
                    ] {
                        let a = point(i, l, y);
                        let b = point(i, r, y);
                        let gap = if y == 0.025 { 0.95 } else { 1. };
                        m.quad(
                            a,
                            b,
                            b.lerp(point(i + 1, r, y), gap),
                            a.lerp(point(i + 1, l, y), gap),
                            c,
                        );
                    }
                }
            }
            Self::Lagoon => {
                let mut rng = Random(4719);
                for i in 0..144 {
                    let a = i as f32 * TAU / 144.;
                    let b = (i + 1) as f32 * TAU / 144.;
                    let p = |v: f32, r: f32, h: f32| vec3(1.36 * r * v.cos(), h, r * v.sin());
                    let lake = |v: f32, t: f32| p(v, shore(v) * t, 0.016);
                    m.tri(lake(a, 0.), lake(a, 0.66), lake(b, 0.66), [64, 143, 143]);
                    for (s, t, c) in [
                        (0.66, 0.9, [78, 157, 153]),
                        (0.9, 1., [102, 174, 157]),
                        (1., 1.04, [167, 155, 122]),
                    ] {
                        m.quad(lake(a, s), lake(b, s), lake(b, t), lake(a, t), c);
                    }
                    if path {
                        for (s, t, c) in
                            [(6.17, 6.26, edge), (6.26, 8.04, pale), (8.04, 8.13, edge)]
                        {
                            m.quad(
                                p(a, s, 0.013),
                                p(b, s, 0.013),
                                p(b, t, 0.013),
                                p(a, t, 0.013),
                                c,
                            );
                        }
                    }
                    let q = lake(a, rng.range(0.18, 0.98)) + Vec3::Y * 0.003;
                    let axis = vec3(0.9, 0., -0.42) * rng.range(0.03, 0.33);
                    m.tri(q - axis, q + axis, q + Vec3::Z * 0.025, [151, 203, 183]);
                }
                if path {
                    strip(m, 7.13, site.z(), false, pale);
                }
            }
            Self::Plaza if path => {
                for i in 0..112 {
                    let a = i as f32 * TAU / 112.;
                    let b = (i + 1) as f32 * TAU / 112.;
                    let p = |v: f32, r: f32| vec3(r * v.cos(), 0.016, r * v.sin());
                    for (s, t, base) in [
                        (2.28, 2.44, edge),
                        (2.44, 4.35, pale),
                        (4.35, 4.54, stone),
                        (4.54, 6.05, pale),
                        (6.05, 6.32, edge),
                    ] {
                        let c = if i % 14 == 0 {
                            stone
                        } else if i % 2 == 0 {
                            base.map(|v| v - 4)
                        } else {
                            base
                        };
                        m.quad(p(a, s), p(b, s), p(b, t), p(a, t), c);
                    }
                }
                for sign in [-1., 1.] {
                    strip(m, 6. * sign, site.x() * sign, true, pale);
                    strip(m, 6. * sign, site.z() * sign, false, pale);
                }
            }
            _ => {}
        }
    }
}

fn strip(m: &mut Mesh, start: f32, end: f32, across: bool, color: [u8; 3]) {
    let at = |x, z| {
        if across {
            vec3(z, 0.011, x)
        } else {
            vec3(x, 0.011, z)
        }
    };
    for (a, b, c) in [
        (-1.16, -1.08, [155, 127, 94]),
        (-1.08, 1.08, color),
        (1.08, 1.16, [155, 127, 94]),
    ] {
        m.quad(at(a, start), at(b, start), at(b, end), at(a, end), c);
    }
}
