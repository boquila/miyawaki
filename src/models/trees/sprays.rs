//! Outer foliage on nearby trees and in the rotating specimen views.
use super::*;
use crate::{catalog::Phyllotaxis, models::leaves};

impl Tree<'_> {
    /// Expanded blades reach characteristic lengths before the tree reaches
    /// its final height. The crown model uses a small group to stand for
    /// many overlapping blades, while exposed juvenile shoots use metres.
    pub(super) fn blade_length(&self) -> f32 {
        self.s
            .growth
            .leaf_length_cm
            .map_or(0.063 * self.s.leaf_scale, |v| v * 0.01)
            .min(self.r * 0.24)
            .min(self.h * 0.10)
    }

    pub(super) fn flush(&self, m: &mut Mesh, start: V, tip: V, phase: f32) {
        if self.leafiness <= 0. {
            return;
        }
        let Some(axis) = (tip - start).try_normalize() else {
            return;
        };
        let shoot_length = start.distance(tip);
        let rows = self
            .s
            .growth
            .node_curve
            .map(|curve| curve.leaves(shoot_length));
        // Two-ranked lateral shoots spread their blades to either side.
        // Upright leaders take their azimuth from the specimen seed.
        let reference = if rows.is_some() && axis.y.abs() < 0.8 {
            V::Y
        } else {
            radial(phase + 1.3)
        };
        let u = axis.cross(reference).normalize_or_zero();
        let v = axis.cross(u);
        // Expanded Nothofagus leaves can exceed the length of a short spur.
        let limit = shoot_length * if rows.is_some() { 1.6 } else { 0.45 };
        let length = self.blade_length().min(limit) * self.leafiness.sqrt();
        if let Some(profile) = self.s.growth.shoot {
            // Annual growth units can bear dozens of leaf pairs. Use a
            // folded, low-cost blade in the interior, full outlines outside.
            for (rank, t, maturity) in profile.nodes_along(shoot_length) {
                let base = start.lerp(tip, t);
                let angle = rank as f32 * TAU * 0.25;
                for sign in [-1., 1.] {
                    let out = (u * angle.cos() + v * angle.sin()) * sign;
                    let blade = (out * 0.86 + axis * (0.24 + t * 0.5)) * length * maturity;
                    let edge = axis.cross(out) * blade.length() * self.s.blade_ratio(0.31);
                    let tint = mix(self.s.foliage, self.s.accent, t.powi(3) * 0.84);
                    let end = base + blade.with_y(blade.y.min(self.h * 1.013 - base.y));
                    if m.close && (self.year < 2. || rank % 4 == 0) {
                        leaves::blade(m, &self.s, base, end, edge, tint);
                    } else {
                        m.quad(
                            base,
                            base + blade * 0.47 + edge,
                            end,
                            base + blade * 0.47 - edge,
                            tint,
                        );
                    }
                }
            }
            return;
        }
        let count = if let Some((leaves, _)) = rows {
            leaves
        } else if self.s.leaf_shape == LeafShape::Compound {
            4
        } else {
            12
        };
        for i in 0..count {
            let (rank, angle, steps) = if let Some((_, ranks)) = rows {
                (i, (i % ranks) as f32 * TAU / ranks as f32, count)
            } else {
                let (rank, angle) = crate::models::ground::node(i, self.s.phyllotaxis);
                let steps = crate::models::ground::node(count - 1, self.s.phyllotaxis).0 + 1;
                (rank, angle, steps)
            };
            let t = (rank as f32 + 0.65) / steps as f32;
            let base = start.lerp(tip, t);
            let out = u * angle.cos() + v * angle.sin();
            let span = (out * 0.85 + axis * (0.23 + 0.49 * t)) * length;
            let span = span.with_y(span.y.min(self.h * 1.013 - base.y));
            // Keep the paired rows on a horizontal side shoot facing the
            // light. Using the stem normal there would turn blades edge-on.
            let tangent = if rows.is_some() {
                V::Y.cross(span)
                    .try_normalize()
                    .unwrap_or_else(|| axis.cross(out))
            } else {
                axis.cross(out)
            };
            let tint = mix(self.s.foliage, self.s.accent, t * 0.83);
            if self.s.leaf_shape == LeafShape::Compound {
                self.compound(
                    m,
                    base,
                    span,
                    tangent * length * self.s.blade_ratio(0.39),
                    tint,
                );
                continue;
            }
            let width = span.length()
                * tangent
                * self.s.blade_ratio(match self.s.leaf_shape {
                    LeafShape::Lanceolate => 0.17,
                    LeafShape::Scale | LeafShape::Needle => 0.093,
                    LeafShape::Round | LeafShape::Heart => 0.45,
                    _ => 0.31,
                });
            // Retain every node. Limit the cost of serrated margins to the
            // tip and a sample along each long shoot in the close model.
            if m.close && (rows.is_none() || count <= 12 || i + 4 >= count || i % 5 == 0) {
                leaves::blade(m, &self.s, base, base + span, width, tint);
            } else {
                m.quad(
                    base,
                    base + span * 0.46 + width,
                    base + span,
                    base + span * 0.46 - width,
                    tint,
                );
            }
        }
    }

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
        let s = &self.s;
        let compound = s.leaf_shape == Compound;
        let sprays = if s.leaf_shape == Scale {
            12
        } else if self.year < 1. {
            4
        } else if self.year < 2. {
            6
        } else if compound {
            8
        } else if s.leaf_scale < 0.82 && s.leaf_teeth == 0 {
            17
        } else {
            13
        };
        let reference = self.blade_length();
        let length = (self.r.min(self.h * 0.44) * 0.135 * s.leaf_scale.clamp(0.57, 1.48))
            .max(reference)
            .min(reference * (1.15 + self.year * 0.72).min(7.5))
            .min(size.max_element() * 0.79)
            * self.leafiness.sqrt();
        for j in 0..sprays {
            // Distribute tips around the whole ellipsoid, including the underside.
            let turn = angle + j as f32 * GOLDEN_ANGLE + rng.range(-0.25, 0.25);
            let dir = radial(turn);
            let y = if self.year < 2. {
                0.1 + j as f32 * 0.82 / sprays as f32
            } else {
                (j as f32 + 0.5) * 1.9 / sprays as f32 - 0.91
            };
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
            if s.leaf_shape == Scale {
                // Three appressed scales per node. Side sprays share the
                // supporting twig, leaving the youngest ends turned up.
                for k in 0..5 {
                    let start = center.lerp(tip, k as f32 * 0.17);
                    let end = start
                        + (tip - center) * 0.41
                        + (u * if k % 2 == 0 { 1. } else { -1. } - V::Y * 0.82) * size * 0.23;
                    let len = (end - start).length();
                    let axis = (end - start).normalize_or_zero();
                    let green = mix(tint, s.accent, k as f32 * 0.09);
                    limb(m, start, end, len * 0.058, len * 0.022, 3, green);
                    let width = (len * 0.09).max(reference * 0.35).min(len * 0.24);
                    for i in 0..6 {
                        let base = start.lerp(end, i as f32 * 0.15);
                        for j in 0..3 {
                            let a = phase + j as f32 * 2.094 + i as f32 * 1.047;
                            let out = (u * a.cos() + v * a.sin()) * width;
                            m.tri(
                                base - out,
                                base + out,
                                base + axis * len * 0.32 + axis.cross(out) * 1.6,
                                green,
                            );
                        }
                    }
                }
                continue;
            }
            let count = if compound { 2 } else { 6 };
            for i in 0..count {
                let (rank, rotation) = crate::models::ground::node(i, s.phyllotaxis);
                let step = match s.phyllotaxis {
                    Phyllotaxis::Opposite => 0.15,
                    Phyllotaxis::Whorled => 0.21,
                    _ => 0.074,
                };
                let base = tip.lerp(
                    center,
                    rank as f32 * step * if self.year < 2. { 2.1 } else { 1. },
                );

                let ranked = s.growth.node_curve.is_some();
                let lateral = if ranked {
                    // Two ranks on the lateral branchlets of these beeches.
                    (u * phase.cos() + v * phase.sin()) * if i % 2 == 0 { 1. } else { -1. }
                } else {
                    let (sin, cos) = (phase + rotation).sin_cos();
                    u * cos + v * sin
                };
                let forward = rng.range(0.32, 0.89);
                let fall = s.growth.secondary_drop.unwrap_or(0.) * 2.;
                let span =
                    (axis * forward + lateral * 0.85 + V::Y * (rng.range(-0.34, 0.22) - fall))
                        .normalize_or_zero();
                let edge = if ranked {
                    V::Y.cross(span).normalize_or_zero()
                } else {
                    axis.cross(lateral)
                };
                let scale = length * rng.range(0.79, 1.12);
                let tint = if edge.y > 0.67 {
                    let underside = s.leaf_underside.unwrap_or(tint);
                    if s.leaf_margin != crate::catalog::LeafMargin::Standard {
                        mix(tint, underside, 0.54)
                    } else {
                        underside
                    }
                } else {
                    tint
                };
                let light = shade(tint, rng.range(0.86, 1.18));
                let tip = base + span * scale;
                if compound {
                    self.compound(
                        m,
                        base,
                        span * scale,
                        edge * scale * s.blade_ratio(0.45),
                        light,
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
                    leaves::blade(m, s, start, tip, edge * scale * s.blade_ratio(width), light);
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::Catalog;

    #[test]
    fn young_leader_draws_one_quad_per_green_node_in_the_park() {
        let catalog = Catalog::embedded();
        let s = catalog.get("coigue").unwrap();
        let (h, diameter) = s.size(1.);
        let mut tree = Tree {
            s: Seasonal::new(s, crate::catalog::Season::Spring, 1.),
            h,
            r: diameter * 0.5,
            trunk: s.collar_radius(1.),
            seed: 87,
            year: 1.,
            phase: 0.3,
            leafiness: 1.,
            bloom: None,
        };
        let leader = tree.leader(0);
        let mut mesh = Mesh::default();
        let (a, b) = (leader.at(0.), leader.at(1.));
        tree.flush(&mut mesh, a, b, tree.phase);
        // A 47 cm leader has about 32 nodes, of which two bear scales.
        assert_eq!(mesh.vertices.len(), 30 * 6);
        let bases: Vec<_> = mesh
            .vertices
            .as_chunks::<6>()
            .0
            .iter()
            .map(|blade| blade[0][1])
            .collect();
        assert!(bases.windows(2).all(|pair| pair[0] < pair[1]));
        assert!(bases.last().copied().unwrap() > b.y - 0.01);

        mesh.vertices.clear();
        tree.leafiness = 0.;
        tree.flush(&mut mesh, a, b, tree.phase);
        assert!(mesh.vertices.is_empty());
    }
}
