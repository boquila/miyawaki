//! Outer foliage on nearby trees and in the rotating specimen views.
use super::*;
use crate::{catalog::Phyllotaxis, models::leaves};

impl Tree<'_> {
    pub(super) fn sprays(
        &self,
        m: &mut Mesh,
        rng: &mut Random,
        center: V,
        size: V,
        angle: f32,
        color: Color,
    ) {
        use LeafShape::*;
        let s = self.s;
        let compound = s.leaf_shape == Compound;
        let sprays = if compound {
            8
        } else if s.leaf_scale < 0.82 && s.leaf_teeth == 0 {
            17
        } else {
            13
        };
        let length = self.r.min(self.h * 0.44)
            * 0.163
            * s.leaf_scale.clamp(0.57, 1.48)
            * self.leafiness.sqrt();
        for j in 0..sprays {
            // Distribute tips around the whole ellipsoid, including the underside.
            let turn = angle + j as f32 * GOLDEN_ANGLE + rng.range(-0.25, 0.25);
            let dir = radial(turn);
            let y = (j as f32 + 0.5) * 1.9 / sprays as f32 - 0.91;
            let axis = dir * (1. - y * y).sqrt() + V::Y * y;
            let tip = center + size * axis * rng.range(0.83, 1.04);
            let u = V::Y.cross(dir);
            let v = axis.cross(u);
            let girth = self.trunk * 0.078;
            limb(
                m,
                center,
                tip,
                girth,
                girth * 0.31,
                3,
                mix(s.bark, s.foliage, 0.36),
            );
            let tint = shade(mix(color, s.accent, rng.range(0.11, 0.77)), 0.96 + y * 0.13);
            let phase = rng.range(-0.51, 0.51);
            let count = if compound { 2 } else { 6 };
            for i in 0..count {
                let (rank, rotation) = crate::models::ground::node(i, s.phyllotaxis);
                let step = match s.phyllotaxis {
                    Phyllotaxis::Opposite => 0.15,
                    Phyllotaxis::Whorled => 0.21,
                    _ => 0.074,
                };
                let base = tip.lerp(center, rank as f32 * step);
                let (sin, cos) = (phase + rotation).sin_cos();
                let lateral = u * cos + v * sin;
                let forward = if s.leaf_shape == Scale {
                    1.65
                } else {
                    rng.range(0.32, 0.89)
                };
                let span =
                    (axis * forward + lateral * 0.85 + V::Y * rng.range(-0.34, 0.22)).normalize();
                let edge = axis.cross(lateral);
                let scale = length * rng.range(0.79, 1.12);
                let tint = if edge.y > 0.67 {
                    s.leaf_underside.unwrap_or(tint)
                } else {
                    tint
                };
                let light = shade(tint, rng.range(0.86, 1.18));
                let tip = base + span * scale;
                if compound {
                    self.compound(m, base, span * scale * 1.35, edge * scale * 0.45, light);
                } else if s.leaf_shape == Scale {
                    let w = edge * scale * 0.23;
                    m.tri(base - w, base + w, tip, light);
                    m.tri(
                        base - w,
                        base + axis * scale * 0.64,
                        tip,
                        shade(light, 0.78),
                    );
                } else {
                    let width = match s.leaf_shape {
                        Round | Heart => 0.46,
                        Lanceolate => 0.17,
                        Strap | Linear | Needle => 0.09,
                        _ => 0.32,
                    };
                    let start = if let Some(c) = s.petiole {
                        let junction = base.lerp(tip, 0.25);
                        let w = edge * scale * 0.022;
                        m.quad(
                            base - w,
                            base + w,
                            junction + w * 0.76,
                            junction - w * 0.76,
                            c,
                        );
                        junction
                    } else {
                        base
                    };
                    leaves::blade(m, s, start, tip, edge * scale * width, light);
                }
            }
        }
    }

    fn compound(&self, m: &mut Mesh, base: V, axis: V, side: V, tint: Color) {
        m.tri(base - side * 0.065, base + side * 0.065, base + axis, tint);
        for j in 0..5 {
            let t = 0.11 + j as f32 * 0.17;
            let node = base + axis * t;
            for sign in [-1., 1.] {
                let pinna = side * sign * (1. - 0.51 * t) + axis * 0.21;
                let light = shade(tint, 0.95 + sign * 0.1 + t * 0.15);
                if self.s.bipinnate {
                    m.tri(
                        node - axis * 0.018,
                        node + axis * 0.018,
                        node + pinna,
                        light,
                    );
                    for i in 0..4 {
                        let p = node + pinna * (0.13 + i as f32 * 0.22);
                        for face in [-1., 1.] {
                            m.tri(
                                p,
                                p + pinna * 0.22,
                                p + pinna * 0.22 + axis * face * 0.087,
                                light,
                            );
                        }
                    }
                } else {
                    let mid = node + pinna * 0.54;
                    for face in [-1., 1.] {
                        let tooth = mid + axis * face * 0.106;
                        m.tri(node, tooth, node + pinna, light);
                        if self.s.leaf_teeth > 0 {
                            m.tri(
                                tooth,
                                node + pinna,
                                mid + pinna * 0.29 + axis * face * 0.08,
                                light,
                            );
                        }
                    }
                }
            }
        }
    }
}
