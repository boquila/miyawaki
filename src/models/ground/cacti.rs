//! Ribbed succulent stems. Use one branching pattern at all viewing distances
//! so that walking up to a plant reveals its spines without moving the arms.
use super::*;
use crate::{catalog::Architecture, mesh::Material};
use glam::Quat;

#[derive(Clone, Copy, PartialEq)]
pub(in crate::models) enum Detail {
    Full,
    Middle,
    Far,
}

struct Stem {
    foot: Vec3,
    reach: Vec3,
    height: f32,
    radius: f32,
    globose: bool,
    spineless: bool,
}

impl Stem {
    fn at(&self, t: f32) -> Vec3 {
        // The elbow turns up into a parallel stem.
        self.foot + self.reach * (1. - (1. - t).powi(5)) + UP * self.height * t
    }

    fn frame(&self, t: f32) -> Quat {
        // Sweep circular cross sections perpendicular to the local tangent.
        // Horizontal rings would squash the stem at each upturned elbow.
        let tangent = self.reach * (5. * (1. - t).powi(4)) + UP * self.height;
        Quat::from_rotation_arc(UP, tangent.normalize_or(UP))
    }

    fn width(&self, t: f32) -> f32 {
        let z = if self.globose {
            t * 1.84 - 0.84
        } else {
            // Round off the apical meristem independently of stem height.
            (1. - (1. - t) * (self.height / self.radius).max(3.)).max(0.)
        };
        (1. - z * z).max(0.).sqrt() * self.radius
    }

    fn surface(&self, m: &mut Mesh, s: &Species, phase: f32, detail: Detail) {
        let ribs = s.ribs.unwrap_or(12) as usize;
        if detail == Detail::Far {
            // Cross two strips for the main stem. The first three arms
            // each get a folded strip, retaining a 16-triangle limit.
            for i in [0., TAU * 0.25] {
                let edge = radial(phase + i) * self.radius;
                let top = self.at(1.);
                if self.reach == Vec3::ZERO && !self.globose {
                    m.quad(
                        self.foot - edge,
                        self.foot + edge,
                        top + edge,
                        top - edge,
                        s.foliage,
                    );
                    continue;
                }
                let mid = self.at(if self.globose { 0.45 } else { 0.24 });
                let w = edge * if self.globose { 0.46 } else { 0.83 };
                let shoulder = self.frame(0.24) * edge;
                let start = self.frame(0.) * w;
                m.quad(
                    self.foot - start,
                    self.foot + start,
                    mid + shoulder,
                    mid - shoulder,
                    s.foliage,
                );
                m.quad(mid - shoulder, mid + shoulder, top + w, top - w, s.foliage);
                if !self.globose {
                    break;
                }
            }
            return;
        }
        let middle = detail == Detail::Middle;
        let sides = if middle { 6 } else { ribs * 2 };
        let mut rows = [0., 0.06, 0.15, 0.28, 0.47, 0.7, 0.83, 0.91, 0.96, 0.99, 1.];
        if middle {
            rows[..5].copy_from_slice(&[0., 0.24, 0.6, 0.89, 1.]);
        }
        let frames = rows.map(|t| (self.at(t), self.width(t), self.frame(t)));
        let end = if middle { 4 } else { rows.len() - 1 };
        for i in 0..sides {
            let ray = |j| {
                let angle = phase + TAU * j as f32 / sides as f32;
                radial(angle) * if middle || j % 2 == 0 { 1. } else { 0.88 }
            };
            let a = ray(i);
            let b = ray((i + 1) % sides);
            let ring = |i: usize| {
                let (p, width, rotation) = frames[i];
                (p + rotation * a * width, p + rotation * b * width)
            };
            let mut last = ring(0);
            for j in 1..=end {
                let t = rows[j];
                let shade_rib = if i % 2 == 0 { 0.96 } else { 1.09 };
                let color = shade(s.foliage, shade_rib * (0.77 + 0.29 * t));
                if t == 1. {
                    m.tri(last.0, last.1, frames[j].0, color);
                } else {
                    let next = ring(j);
                    m.quad(last.0, last.1, next.1, next.0, color);
                    last = next;
                }
            }
            if !middle && !self.spineless && i % 2 == 0 {
                self.areoles(m, s, a, i / 2);
            }
        }
    }

    fn areoles(&self, m: &mut Mesh, s: &Species, radial: Vec3, rib: usize) {
        let rows = (self.height / self.radius * 1.25).clamp(5., 19.) as usize;
        let n = s.thorn_count.min(if m.close { 24 } else { 3 });
        for j in 0..rows {
            let t = (j as f32 + 0.45 + 0.36 * (rib % 2) as f32) / rows as f32;
            let frame = self.frame(t);
            let up = frame * UP;
            let out = frame * radial;
            let side = up.cross(out);
            let base = self.at(t) + out * self.width(t);
            let size = self.radius * if self.globose { 0.15 } else { 0.22 };
            let w = side * size * 0.26;
            let tip = base + out * size * 0.16;
            m.tri(base - w, base + w, tip + up * size * 0.46, s.accent);
            for k in 0..n {
                let angle = TAU * k as f32 / n as f32 + t * 0.91;
                let (sin, cos) = angle.sin_cos();
                let ray = up * sin + side * cos;
                let spine = if k == 0 { out } else { out * 0.36 + ray * 0.83 };
                let width = (up * cos - side * sin) * size * if m.close { 0.057 } else { 0.16 };
                m.tri(base - width, base + width, base + spine * size, s.bark);
            }
        }
    }

    fn display(&self, m: &mut Mesh, s: &Seasonal<'_>, angle: f32, year: f32, detail: Detail) {
        let direction = radial(angle);
        let t = if self.globose { 0.91 } else { 0.81 };
        let base = self.at(t) + direction * self.width(t);
        let axis = (direction + UP * if self.globose { 1.4 } else { 0.52 }).normalize();
        let size = self.radius.min(self.height * 0.47) * if self.globose { 0.175 } else { 0.67 };
        if let Some(f) = s.fruit {
            let half = size * 0.53 * f.scale;
            if detail == Detail::Full {
                crate::models::fruit::draw(m, f, base - axis * half * 0.78, axis, half, false);
            } else {
                let edge = UP.cross(direction) * half;
                m.tri(base + edge, base - edge, base + axis * half * 2., f.color);
            }
        }
        if !s.blooms(m.season, year) {
            return;
        }
        let size = size * s.flower_scale;
        let color = s.flower.unwrap_or(s.accent);
        let center = s.flower_center.unwrap_or(POLLEN);
        let u = UP.cross(direction);
        let v = axis.cross(u);
        let ray = |t: f32| (u * t.cos() + v * t.sin()) * size;
        let throat = base + axis * size * 0.67;
        if detail == Detail::Middle {
            m.tri(base, throat + u * size, throat - u * size, color);
            m.tri(base, throat + v * size, throat - v * size, color);
            return;
        }
        limb(
            m,
            base,
            throat,
            size * 0.13,
            size * 0.31,
            6,
            mix(color, s.foliage, 0.4),
        );
        let count = s.petals.unwrap_or(16).min(if m.close { 24 } else { 10 });
        for i in 0..count {
            let turn = GOLDEN_ANGLE * i as f32;
            let length = 1. - 0.44 * i as f32 / count as f32;
            let mid = throat + ray(turn) * length * 0.55 + axis * size * 0.31;
            let w = ray(turn + TAU * 0.25) * 0.25;
            let tip = throat + ray(turn) * length + axis * size * (1.24 - length);
            m.quad(
                throat,
                mid - w,
                tip,
                mid + w,
                shade(color, length * 0.49 + 0.62),
            );
            m.tri(
                throat - w * 0.19,
                throat + w * 0.19,
                mid + axis * size * 0.2,
                center,
            );
        }
    }
}

pub(in crate::models) fn draw(
    m: &mut Mesh,
    s: &Seasonal<'_>,
    base: Vec3,
    year: f32,
    seed: u32,
    detail: Detail,
) {
    let old = std::mem::replace(&mut m.material, Material::Rigid);
    let (h, diameter) = s.size(year);
    let r = diameter * 0.5;
    let globose = s.stem_diameter_cm.is_none();
    let width = s.stem_diameter_cm.map_or(r, |cm| r.min(cm * 0.005));
    let high = s.architecture == Architecture::Umbrella;
    // A candelabro stops extending its central trunk after the first fork.
    // The branching year is where the crown first outgrows one stem.
    let fork = if high {
        let i = s
            .spread_m
            .iter()
            .position(|&w| w > width * 2.)
            .unwrap_or(s.spread_m.len());
        h.min(s.height_m[i.saturating_sub(1)])
    } else {
        h * if s.architecture == Architecture::MultiStem {
            0.04
        } else {
            0.27
        }
    };
    let mut random = Random::new(seed);
    let phase = random.range(0., TAU);
    let body = Stem {
        foot: base,
        reach: Vec3::ZERO,
        height: if high { fork } else { h },
        radius: width * if globose { 0.94 } else { 0.89 },
        globose,
        spineless: false,
    };
    body.surface(m, s, phase, detail);
    if detail != Detail::Far && !high {
        body.display(m, s, phase + 1.2, year, detail);
    }
    if width < r {
        let max = if detail == Detail::Far { 3 } else { 6 };
        let arms = (s.crown_density * 4.).round().clamp(1., max as f32) as usize;
        for i in 0..arms {
            let extension = ((r / width - 1.) * 1.6 - i as f32 * 0.88).clamp(0., 1.);
            if extension < 0.001 {
                break;
            }
            let angle = phase + GOLDEN_ANGLE * i as f32;
            let vigor = if i == 0 { 1. } else { random.range(0.58, 0.95) };
            let height = (h - fork)
                * if i == 0 && high {
                    1.
                } else {
                    vigor * extension * 0.86
                };
            let radius = body.radius * if high { 0.56 } else { 0.93 } * extension.sqrt();
            // Sink a high fork into the rounded tip of its supporting stem.
            let anchor = if high { body.radius * 0.67 } else { 0. };
            let arm = Stem {
                foot: base + UP * (fork - anchor),
                reach: radial(angle) * ((r * 0.96 - radius) * vigor * (extension * 4.).min(1.)),
                height: height + anchor,
                radius,
                globose: false,
                spineless: high,
            };
            arm.surface(m, s, angle, detail);
            if detail != Detail::Far && extension > 0.84 && i % 2 == 0 {
                arm.display(m, s, angle + 1.6, year, detail);
            }
        }
    }
    m.material = old;
}
