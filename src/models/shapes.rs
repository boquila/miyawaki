use crate::mesh::Mesh;
use glam::{Vec3, vec3};
use std::f32::consts::TAU;

pub(super) type Color = [u8; 3];

pub(super) fn mix(a: Color, b: Color, t: f32) -> Color {
    std::array::from_fn(|i| (a[i] as f32 * (1. - t) + b[i] as f32 * t) as u8)
}

pub(super) fn shade(a: Color, gain: f32) -> Color {
    a.map(|x| (x as f32 * gain) as u8)
}

pub(super) struct Random(u32);

impl Random {
    pub fn new(seed: u32) -> Self {
        let mut rng = Self((seed ^ 0x9E3779B9).max(1));
        for _ in 0..3 {
            rng.range(0., 1.);
        }
        rng
    }

    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        a + (b - a) * (self.0 as f32 / u32::MAX as f32)
    }
}

/// Increasing angles turn around +Y.
pub(super) fn radial(theta: f32) -> Vec3 {
    let (s, c) = theta.sin_cos();
    vec3(c, 0., -s)
}

/// Open tapered limb. Bury ends inside adjacent geometry.
pub(super) fn limb(m: &mut Mesh, a: Vec3, b: Vec3, ra: f32, rb: f32, n: usize, color: Color) {
    let Some(axis) = (b - a).try_normalize() else {
        return;
    };
    let reference = if axis.y.abs() > 0.9 { Vec3::Z } else { Vec3::Y };
    let u = axis.cross(reference).normalize();
    let v = axis.cross(u);
    let mut prev = u;
    for i in 1..=n {
        let (s, c) = (TAU * i as f32 / n as f32).sin_cos();
        let next = u * c + v * s;
        m.quad(
            a + prev * ra,
            a + next * ra,
            b + next * rb,
            b + prev * rb,
            color,
        );
        prev = next;
    }
}

/// Faceted crown. Stagger the rings so edges break up instead of forming bands.
pub(super) fn crown<const N: usize>(
    m: &mut Mesh,
    rng: &mut Random,
    center: Vec3,
    radius: Vec3,
    color: Color,
) {
    let phase = rng.range(0., TAU);
    let step = TAU / N as f32;
    let mut previous = [Vec3::ZERO; N];
    let bottom = center - Vec3::Y * radius.y;
    let top = center + Vec3::Y * radius.y;
    let rings = if N < 6 { 2 } else { 3 };
    for band in 0..rings {
        let y = if rings == 2 {
            [-0.39, 0.47][band]
        } else {
            [-0.64, 0., 0.68][band]
        };
        let width = if rings == 2 {
            0.90
        } else {
            [0.76, 1., 0.71][band]
        };
        let current: [Vec3; N] = std::array::from_fn(|i| {
            let angle = phase + (i as f32 + 0.5 * band as f32 + rng.range(-0.15, 0.15)) * step;
            center
                + radius
                    * (radial(angle) * width * rng.range(0.87, 1.09)
                        + Vec3::Y * (y + rng.range(-0.16, 0.16)))
        });
        for i in 0..N {
            let j = (i + 1) % N;
            if band == 0 {
                m.tri(bottom, current[j], current[i], shade(color, 0.84));
            } else {
                let gain = 0.89 + 0.07 * band as f32;
                m.tri(
                    previous[i],
                    previous[j],
                    current[i],
                    shade(color, gain * rng.range(0.94, 1.04)),
                );
                m.tri(
                    current[i],
                    previous[j],
                    current[j],
                    shade(color, gain * rng.range(0.96, 1.07)),
                );
            }
            if band + 1 == rings {
                m.tri(
                    current[i],
                    current[j],
                    top,
                    shade(color, rng.range(1.02, 1.12)),
                );
            }
        }
        previous = current;
    }
}
