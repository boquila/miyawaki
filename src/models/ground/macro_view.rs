//! A close look at the diagnostic flower parts. Each
//! petal here is sampled across its length and width. Display units are
//! arbitrary, independent of plant size. Camera faces along -Z.
use super::*;

use glam::vec3;

#[derive(Clone, Copy)]
pub(super) struct Petal {
    pub(super) origin: Vec3,
    pub(super) outward: Vec3,
    pub(super) across: Vec3,
    pub(super) axis: Vec3,
    pub(super) width: f32,
    pub(super) roll: f32,
    pub(super) pointed: bool,
    pub(super) marked: bool,
    pub(super) color: Color,
    pub(super) throat: Color,
}

impl Petal {
    fn surface(&self, t: f32, v: f32) -> Vec3 {
        let arc = (TAU * t * 0.5).sin().max(0.);
        let margin = if self.pointed {
            arc.powf(0.85)
        } else {
            (1. - (t * 2. - 1.).powi(2)).max(0.).sqrt()
        };
        let spread = margin * (0.53 + 0.79 * t);
        let rim = (v * 12. + t * 3.).sin() * t * t * 0.021;
        let cup = v * v * 0.16 - (v * 6.).cos() * 0.017;
        let bend = self.roll * t * (1. - t * 0.67) + cup * spread + rim;
        self.origin + self.outward * t + self.across * (spread * v * self.width) + self.axis * bend
    }

    fn draw(&self, m: &mut Mesh) {
        self.sample::<13>(m);
    }

    /// Outer tepals alternate with the marked upper pair and the lower
    /// median tepal. Follow the curved surface in both portrait and macro.
    pub(super) fn tepal<const ROW: usize>(&self, m: &mut Mesh, s: &Species, index: u8) {
        self.sample::<ROW>(m);
        let surface = |t, v| self.surface(t, v) + self.axis * 0.021;
        if index == 3 {
            for i in 0..s.lower_tepal_marks.unwrap_or(0).min(12) {
                let t = 0.60 + 0.082 * (i / 3) as f32;
                let v = ((i % 3) as f32 - 1.) * 0.42 + 0.073 * (i as f32 * 2.95).sin();
                m.quad(
                    surface(t, v),
                    surface(t + 0.043, v - 0.057),
                    surface(t + 0.089, v + 0.04),
                    surface(t + 0.042, v + 0.075),
                    [122, 33, 54],
                );
            }
        } else if index.is_multiple_of(2)
            && let Some(color) = s.tepal_spot
        {
            // Obovate patch widest near its distal end.
            let n = ROW - 1;
            let section = |i: usize, v: f32| {
                let u = i as f32 / n as f32;
                let span = (u * TAU * 0.5).sin().max(0.).sqrt() * (0.32 + u * 0.39);
                surface(0.35 + u * 0.49, v * span)
            };
            for i in 0..n {
                for j in -2..2 {
                    let v = j as f32 * 0.5;
                    m.quad(
                        section(i, v),
                        section(i + 1, v),
                        section(i + 1, v + 0.5),
                        section(i, v + 0.5),
                        mix(color, self.color, 0.37 * v.abs()),
                    );
                }
            }
        }
    }

    /// Chloraea sepals have longitudinal veins joined by transverse veinlets.
    /// Tint just the existing surface so no parallel decals can flicker.
    pub(super) fn veined_sepal<const ROW: usize>(&self, m: &mut Mesh, ink: Color) {
        let n = ROW - 1;
        for i in 0..n {
            let t = i as f32 / n as f32;
            let end = (i + 1) as f32 / n as f32;
            for j in 0..n {
                let x = 2. * j as f32 / n as f32 - 1.;
                let y = 2. * (j + 1) as f32 / n as f32 - 1.;
                let a = self.surface(t, x);
                let b = self.surface(end, x);
                let c = self.surface(end, y);
                let d = self.surface(t, y);
                let vein = mix(ink, self.color, 0.18);
                let ground = mix(self.throat, self.color, (t * 3.).min(1.));
                let u = if j % 3 == 0 { 0.22 } else { 0. };
                let v = if i % 3 == j / 3 % 3 { 0.14 } else { 0. };
                let p = a.lerp(d, u);
                let q = b.lerp(c, u);
                let r = p.lerp(q, v);
                let s = d.lerp(c, v);
                if u > 0. {
                    m.quad(a, b, q, p, vein);
                }
                if v > 0. {
                    m.quad(p, r, s, d, vein);
                }
                m.quad(r, q, c, s, if i + 1 == n { ink } else { ground });
            }
        }
    }

    pub(super) fn sample<const ROW: usize>(&self, m: &mut Mesh) {
        let n = ROW - 1;
        let row = |t| {
            std::array::from_fn::<_, ROW, _>(|j| self.surface(t, 2. * j as f32 / n as f32 - 1.))
        };
        let mut last = row(0.);
        for i in 1..=n {
            let t = i as f32 / n as f32;
            let next = row(t);
            let fade = if self.marked {
                ((t - 0.51) / 0.32).clamp(0., 1.)
            } else {
                ((t - 0.09) / 0.32).clamp(0., 1.)
            };
            let c = mix(self.throat, self.color, fade);
            for j in 0..n {
                let vein = if j == n / 2 - 1 || j == n / 2 {
                    0.95
                } else if j % 2 == 0 {
                    1.02
                } else {
                    1.
                };
                let tint = if self.marked && (j == 0 || j + 1 == n) {
                    mix(c, self.color, 0.57)
                } else {
                    c
                };
                let tint = shade(tint, (0.8 + t * 0.22) * vein);
                m.quad(last[j], next[j], next[j + 1], last[j + 1], tint);
            }
            last = next;
        }
        if self.marked {
            for j in 0..11 {
                let u = 0.25 + 0.098 * (j / 3) as f32;
                let v = ((j % 3) as f32 - 1.) * 0.57 + 0.11 * (j as f32 * 3.1).cos();
                let dot = |a, b| self.surface(a, b) + self.axis * 0.017;
                m.quad(
                    dot(u, v),
                    dot(u + 0.044, v - 0.072),
                    dot(u + 0.097, v + 0.029),
                    dot(u + 0.043, v + 0.068),
                    [123, 40, 47],
                );
            }
        }
    }
}

/// Standalone flower study for the comparison panel. This model is never
/// generated per instance in a park.
pub fn blossom(m: &mut Mesh, s: &Species) {
    use Head::*;
    let kind = s.inflorescence;
    let color = s.flower_color().unwrap_or(s.accent);
    let center = s.flower_center.unwrap_or(POLLEN);
    let n = s.petals.unwrap_or(5).min(20);
    let axis = match kind {
        _ if n == 0 => vec3(0.06, 0.12, 0.99),
        Pendant if n == 5 => vec3(0.27, -0.83, 0.48),
        Pendant => vec3(0.19, -0.98, 0.22),
        Tube | Rosette => vec3(0.73, 0.38, 0.59),
        Cyme => vec3(0.21, 0.65, 0.79),
        Cup => vec3(0.16, 0.55, 0.82),
        Orchid | Lily => vec3(0.18, 0.21, 0.96),
        _ => vec3(0.23, 0.39, 0.89),
    }
    .normalize();
    let x = UP.cross(axis).normalize();
    let y = axis.cross(x);
    let ring = |a: f32| x * a.sin() + y * a.cos();
    let mut random = Random::new(73);
    let pendant = kind == Pendant;
    let tube = matches!(kind, Tube | Rosette);
    let origin = Vec3::ZERO;
    let small_sepals = kind == Star && n == 3;
    let petals = if kind == Orchid || small_sepals { 6 } else { n };
    let airy = matches!(kind, Star | Umbel | Rosette | Orchid);
    let (length, width, roll) = match kind {
        Star if small_sepals => (1.02, 0.78, 0.52),
        Star | Umbel => (1.02, 0.33, 0.36),
        Spike => (1., 0.39, 0.51),
        Cyme => (1., 0.56, 0.69),
        Cup => (1.0, 0.58, 1.45),
        Pendant => (0.54, 0.54, 2.4),
        Tube => (0.46, 0.31, 0.59),
        Orchid => (1.06, 0.36, 0.49),
        Lily => (1., 0.46, 0.79),
        Rosette => (0.51, 0.51, 1.42),
        Raceme if s.form == crate::catalog::Form::Flower => (1., 0.72, 0.61),
        Raceme => (0.93, 0.58, 1.09),
        _ => (1., 0.67, 0.58),
    };
    if kind == Pouch {
        pouch(
            m,
            Vec3::ZERO,
            vec3(0.35, 0., 0.94).normalize(),
            1.,
            color,
            center,
            true,
        );
        return;
    }
    if pendant || tube {
        let start = -axis
            * if tube {
                1.72
            } else if petals == 5 {
                0.6
            } else {
                1.2
            };
        let hub = -axis * 0.39;
        limb(m, start, hub, 0.114, 0.196, 16, color);
        limb(
            m,
            hub,
            origin,
            0.196,
            if tube { 0.267 } else { 0.224 },
            16,
            shade(color, 1.1),
        );
        bud(
            m,
            start - axis * 0.26,
            start + axis * 0.13,
            0.12,
            s.scape.unwrap_or(s.foliage),
        );
    }
    for j in 0..petals {
        let phase = if matches!(kind, Orchid | Raceme | Lily) {
            0.
        } else {
            0.5
        };
        let a = TAU * (j as f32 + phase) / petals as f32;
        let dir = ring(a);
        let side = ring(a + TAU * 0.25);
        let marked = kind == Lily && matches!(j, 1 | 5);
        let lip = kind == Orchid && j == 3;
        let radius = if pendant || tube { 0.14 } else { 0. };
        let face = if pendant || (tube && n == 5) || lip {
            center
        } else {
            color
        };
        let mut petal = Petal {
            origin: dir * radius,
            outward: dir * length * random.range(0.91, 1.02),
            across: side,
            axis,
            width: width
                * if kind == Lily {
                    tepal_width(s, j)
                } else if lip {
                    1.53
                } else {
                    1.
                },
            roll: roll * random.range(0.94, 1.09),
            pointed: airy && !lip && !small_sepals,
            marked,
            color: face,
            throat: if marked || (kind == Star && s.flowers_per_cluster == Some(1)) {
                center
            } else {
                mix(face, center, 0.5)
            },
        };
        if small_sepals && j % 2 == 1 {
            petal.outward *= 0.56;
            petal.width *= 0.48;
            petal.roll *= 0.42;
        }
        if pendant && petals == 5 {
            // A rounded five-lobed bell with the stamens held inside.
            petal.outward = axis * 1.11 + dir * 0.064;
            petal.axis = dir;
            petal.roll = 0.95;
            petal.width = 0.48;
            petal.origin = dir * 0.17 - axis * 0.19;
            petal.color = mix(color, center, 0.62);
            Petal {
                origin: dir * 0.09 - axis * 0.24,
                outward: dir * 0.64 + axis * 0.48,
                roll: 0.21,
                width: 0.135,
                pointed: true,
                color: shade(s.foliage, 1.28),
                throat: s.foliage,
                ..petal
            }
            .draw(m);
        }
        if lip {
            // Chloraea's labellum has two rounded lateral lobes and a
            // central lobe bearing five raised longitudinal ridges.
            petal.width = 0.36;
            for sign in [-1., 1.] {
                Petal {
                    origin: dir * 0.17,
                    outward: dir * 0.36 + side * sign * 0.39,
                    across: dir * 0.68 - side * sign * 0.63,
                    width: 0.31,
                    roll: 1.04,
                    color,
                    ..petal
                }
                .draw(m);
            }
            for stripe in -2..=2 {
                let centerline = |u| petal.surface(u, stripe as f32 * 0.21) + axis * 0.022;
                let edge = side * 0.016;
                for j in 0..7 {
                    let start = centerline(0.13 + 0.078 * j as f32);
                    let end = centerline(0.13 + 0.078 * (j + 1) as f32);
                    m.quad(
                        start - edge,
                        start + edge,
                        end + edge,
                        end - edge,
                        shade(center, 0.59),
                    );
                }
            }
        }
        if pendant && petals == 4 {
            // Exserted stamens beneath a skirt of four petals and red sepals.
            // https://fundacionphilippi.cl/catalogo/fuchsia-magellanica/
            let sep = Petal {
                origin: dir * 0.13,
                outward: dir * 1.03 - axis * 0.16,
                width: 0.22,
                roll: 1.55,
                pointed: true,
                color,
                throat: shade(color, 0.88),
                ..petal
            };
            sep.draw(m);
            petal.outward = dir * 0.27 + axis * 0.49;
            petal.width = 0.39;
        }
        if kind == Lily {
            // Lift the inner whorl clear of the outer three segments.
            if j % 2 == 1 {
                petal.roll *= 1.23;
            }
            petal.tepal::<13>(m, s, j);
        } else if kind == Orchid
            && j % 2 == 0
            && let Some(ink) = s.tepal_spot
        {
            petal.veined_sepal::<13>(m, ink);
        } else {
            petal.draw(m);
        }
        if kind == Spike && n == 6 {
            for v in [-0.32, 0., 0.32] {
                let p = |t, b| petal.surface(t, b) + axis * 0.018;
                let ink = mix(color, [115, 67, 23], 0.57);
                for k in 0..6 {
                    let t = 0.17 + k as f32 * 0.111;
                    m.quad(
                        p(t, v - 0.017),
                        p(t, v + 0.017),
                        p(t + 0.111, v + 0.017),
                        p(t + 0.111, v - 0.017),
                        ink,
                    );
                }
            }
        }
    }
    let stamens = s.stamens.unwrap_or(n).min(100);
    if kind == Orchid {
        // A fused column above the lower lip.
        let tip = axis * 0.48 + y * 0.25;
        limb(m, origin, tip, 0.113, 0.092, 8, center);
        bud(m, tip - axis * 0.1, tip + axis * 0.15, 0.117, color);
        return;
    }
    if kind == Umbel && stamens == 3 {
        // Three protruding sterile staminodes alternate with the fertile set.
        for j in 0..3 {
            let d = ring(TAU * (j as f32 + 0.5) / 3.);
            let tip = d * 0.23 + axis * 0.55;
            limb(m, d * 0.12, tip, 0.049, 0.021, 6, color);
            bud(
                m,
                tip - axis * 0.038,
                tip + axis * 0.038,
                0.026,
                shade(center, 0.53),
            );
        }
    }
    let length = if kind == Cyme {
        1.19
    } else if kind == Umbel {
        0.23
    } else if pendant && n == 4 {
        1.77
    } else if tube {
        0.5
    } else {
        0.65
    };
    let filament = if pendant || n == 0 {
        color
    } else {
        mix(center, [255, 243, 213], 0.7)
    };
    let anther = s.anther.unwrap_or_else(|| {
        if kind == Lily {
            [118, 50, 39]
        } else {
            mix(center, [181, 102, 19], 0.54)
        }
    });
    for j in 0..stamens {
        let d = if kind == Umbel {
            ring(TAU * j as f32 / stamens as f32)
        } else {
            ring(j as f32 * GOLDEN_ANGLE)
        };
        let b = d * 0.076;
        let spread = if kind == Umbel {
            0.105
        } else if pendant && n == 5 {
            random.range(0.09, 0.24)
        } else if stamens > 20 {
            random.range(0.24, 0.69)
        } else {
            random.range(0.19, 0.38)
        };
        let end = axis * length * random.range(0.76, 1.02) + d * spread;
        let middle = end * 0.47 + axis * 0.075;
        let w = if stamens > 20 { 0.010 } else { 0.017 };
        limb(m, b, middle, w * 1.17, w, 5, filament);
        limb(m, middle, end, w, w * 0.69, 5, filament);
        let lateral = axis.cross(d) * w * 3.4;
        bud(m, end - lateral, end + lateral, w * 2.7, anther);
    }
    let end = axis * length * 1.18;
    limb(m, origin, end, 0.047, 0.022, 8, filament);
    bud(m, end - axis * 0.062, end + axis * 0.062, 0.061, center);
}

/// Same two lips in the park and the macro view, sampled at different resolutions.
/// https://fundacionphilippi.cl/artculo/calceolariaceae-en-la-flora-de-chile/
pub(super) fn pouch(
    m: &mut Mesh,
    root: Vec3,
    d: Vec3,
    r: f32,
    c: Color,
    inside: Color,
    detail: bool,
) {
    let side = UP.cross(d);
    let at = |x, y, z| root + (d * z + side * x + UP * y) * r;
    let yellow = mix(c, [255, 211, 37], 0.48);
    let (rows, segments) = if detail && m.close {
        (13, 19)
    } else if detail {
        (28, 44)
    } else {
        (7, 11)
    };
    // Draw the inflated lip with a deep central hollow, a smaller sheltering
    // hood, then the projecting band of white tissue.
    for part in 0..3 {
        let surface = |u: f32, a: f32| {
            let b = (1. - (u * 2. - 1.).powi(2)).max(0.).sqrt();
            let x = a.sin() * b;
            let z = a.cos() * b;
            match part {
                0 => {
                    let cheek = (x * 2.7).sin().abs();
                    let depth = z * 0.52 - z.max(0.) * 0.31 * (1. - cheek) * (1. - u);
                    at(
                        x * (0.39 + 0.38 * u) + 0.24 * u * u,
                        0.12 - 1.68 * u + 0.084 * x,
                        0.12 + depth + 0.52 * u,
                    )
                }
                1 => at(
                    x * 0.42 - 0.045,
                    0.39 - u * 0.56 - 0.074 * x,
                    0.13 + z * 0.44 + u * 0.25,
                ),
                _ => at(
                    x * 0.51 + 0.076,
                    -0.52 - 0.23 * u + 0.107 * x * x + 0.061 * x,
                    0.79 + z * 0.269 - 0.05 * x * x,
                ),
            }
        };
        let row_count = if part == 0 { rows } else { rows / 2 + 1 };
        for i in 0..row_count {
            let u = i as f32 / row_count as f32;
            let v = (i + 1) as f32 / row_count as f32;
            for j in 0..segments {
                let a = TAU * j as f32 / segments as f32;
                let b = TAU * (j + 1) as f32 / segments as f32;
                let front = ((a + b) * 0.5).cos();
                let color = match part {
                    0 => {
                        let red =
                            ((front - 0.51) * 7.).clamp(0., 1.) * ((0.81 - u) * 9.).clamp(0., 1.);
                        mix(mix(yellow, c, u), inside, red)
                    }
                    1 => shade(yellow, 1.08 - u * 0.26),
                    _ => [255, 249, 221],
                };
                m.quad(
                    surface(u, a),
                    surface(u, b),
                    surface(v, b),
                    surface(v, a),
                    color,
                );
            }
        }
        if detail && part == 0 {
            for j in 0..15 {
                let t = 0.16 + (j / 5) as f32 * 0.091;
                let a = (j % 5) as f32 * 0.31 - 0.64 + (j as f32 * 3.1).cos() * 0.06;
                let center = surface(t, a) + d * r * 0.019;
                bud(
                    m,
                    center - UP * r * 0.041,
                    center + UP * r * 0.041,
                    r * 0.025,
                    yellow,
                );
            }
        }
    }
    for i in [-1., 1.] {
        let end = at(0.49 * i, 0.36, -0.08);
        blade(
            m,
            root,
            at(0.33 * i, 0.18, -0.15),
            end,
            d * r * 0.183,
            [89, 124, 39],
        );
    }
}
