use super::{Color, Random, TAU, Tree, V, crown, limb, mix, radial, shade};
use crate::{
    catalog::{Inflorescence, LeafShape, Phyllotaxis},
    mesh::Mesh,
};

impl Tree<'_> {
    /// Opaque cores stand for interior foliage. Only exposed shoots get
    /// individual blades and flowers, keeping dense plantings affordable.
    pub(super) fn cluster(
        &self,
        m: &mut Mesh,
        source: &mut Random,
        center: V,
        radius: V,
        angle: f32,
        t: f32,
    ) {
        let mut rng = Random::new(source.range(1., 1e8) as u32);
        let fullness = self.leafiness;
        if fullness <= 0. && self.bloom.is_none() && self.s.fruit.is_none() {
            return;
        }
        let s = &self.s;
        let color = shade(
            mix(s.foliage, s.accent, rng.range(0., 0.38)),
            0.85 + t * 0.21,
        );
        let limited = radius
            .y
            .min((self.h * 0.978 - center.y).max(self.h * 0.012));
        let width = (self.r * 1.013 - center.with_y(0.).length()).max(self.r * 0.045);
        let twig_extent = radius.with_y(limited).min(V::new(width, limited, width));
        let size = twig_extent * fullness.sqrt();
        // Preserve the seeded leader and every scaffold branch in a walking
        // stand. Represent a spray with a folded outer fan and a leafy core.
        if m.woodland {
            if fullness > 0. {
                let material = m.material;
                m.material = crate::mesh::Material::Crown;
                crown::<4>(m, &mut rng, center, size * 0.70, color);
                m.material = material;
                for i in 0..6 {
                    let dir = radial(angle + i as f32 * super::GOLDEN_ANGLE);
                    let tip = center + (dir * 0.88 + V::Y * rng.range(-0.74, 0.82)) * size;
                    let side = V::Y.cross(dir) * size.x * 0.27;
                    let a = center.lerp(tip, 0.55);
                    let light = shade(color, rng.range(0.94, 1.26));
                    m.tri(a - side, tip, a + V::Y * size.y * 0.25, light);
                    m.tri(a + side, a + V::Y * size.y * 0.25, tip, color);
                    if i % 2 == 1 {
                        continue;
                    }
                    let edge = tip + dir * size.x * 0.14;
                    let blade = V::Y * size.y * 0.09;
                    m.tri(tip - blade, edge + side * 0.60, tip + blade, light);
                    m.tri(tip + blade, edge - side * 0.60, tip - blade, color);
                }
            }
            if let Some(petals) = self.bloom
                && rng.range(0., 1.) < 0.42
            {
                let edge = radial(angle);
                let pt = center + edge * radius.x * 0.83;
                let half = V::Y.cross(edge) * radius.x * 0.13;
                m.tri(pt - half, pt + half, pt + V::Y * radius.y * 0.16, petals);
            }
            return;
        }
        if fullness > 0. {
            let core = if s.leaf_shape == LeafShape::Compound {
                0.82
            } else {
                1.
            };
            let interior = if m.close && s.leaf_shape == LeafShape::Compound {
                0.34
            } else if m.close && (s.blade_ratio(0.32) < 0.12 || s.leaf_shape == LeafShape::Scale) {
                0.31
            } else if m.close {
                0.29
            } else if s.leaf_shape != LeafShape::Scale {
                0.81 - 0.25 * self.year.min(1.)
            } else {
                0.81
            };
            crown::<5>(
                m,
                &mut rng,
                center,
                size * core
                    * interior
                    * if m.close {
                        (self.year * 0.23).clamp(0.02, 0.85)
                    } else {
                        1.
                    },
                shade(color, if m.close { 0.79 } else { 0.96 }),
            );
            // Break the silhouette with folded pairs down the length of
            // each spray. Keep these out of the flower/fruit random stream.
            if s.leaf_shape != LeafShape::Scale && self.year > 0. {
                let mut inner = self.stream(angle.to_bits());
                let rays = if m.close { 24 } else { 9 };
                let half_width = if m.close {
                    0.16
                } else {
                    s.blade_ratio(0.32).clamp(0.14, 0.44) * 0.63
                };
                let nodes: &[f32] = if m.close {
                    &[1. / 7., 2. / 7., 3. / 7., 4. / 7., 5. / 7., 6. / 7.]
                } else if s.phyllotaxis == Phyllotaxis::Opposite {
                    &[0.5, 0.5, 0.75]
                } else {
                    &[0.25, 0.5, 0.75]
                };
                for i in 0..rays {
                    let d = radial(angle + i as f32 * super::GOLDEN_ANGLE);
                    let slope = inner.range(-0.88, 0.93);
                    let v = d * (1. - slope * slope).sqrt() + V::Y * slope;
                    let side = V::Y.cross(d);
                    let girth = if s.leaf_shape == LeafShape::Compound {
                        0.72
                    } else {
                        1.
                    };
                    // The park has fewer triangles. Keep them on the visible
                    // surface instead of burying the blades inside the core.
                    let reach = if m.close {
                        inner.range(0.51, 0.94)
                    } else {
                        inner.range(0.82, 1.04)
                    };
                    let axis = v * size * reach * self.year.min(1.) * girth;
                    let tint = shade(color, inner.range(0.76, 1.08) + slope * 0.12);
                    let edge = side.cross(v) * size * half_width;
                    let highlight = shade(tint, 1.18);
                    for (j, &amount) in nodes.iter().enumerate() {
                        let base = center + axis * amount * 0.74;
                        let turn = side * if j % 2 == 0 { 1. } else { -1. };
                        let point = base + axis * 0.35 + turn * size * 0.24;
                        let edge = if j % 2 == 0 { edge } else { -edge };
                        let mid = base.lerp(point, 0.48);
                        m.tri(base, mid + edge, point, tint);
                        m.tri(base, mid - edge, point, highlight);
                    }
                }
            }
            if m.close {
                let mut shoots = Random::new(rng.range(1., 1e8) as u32);
                self.sprays(m, &mut shoots, center, size, angle, color);
            }
        }
        let length = ((self.r * 0.119).min(self.h * 0.058) * s.leaf_scale.clamp(0.55, 1.31))
            .min(radius.max_element() * 0.77);
        // Sample an exposed twig, preserving the same reproductive
        // potential between the flower and fruit seasons.
        let fertile = s.growth.shoot.is_none_or(|profile| {
            let mut rng = self.stream(angle.to_bits() ^ 0xb2096);
            let len = radius.max_element() * rng.range(0.08, 0.84);
            rng.range(0., 1.) < profile.reproductive_probability[profile.class(len)]
        });
        if let Some(fruit) = s.fruit
            && fertile
            && t > 0.04
        {
            let d = radial(angle);
            // A fruiting twig keeps its length even when the leaves drop.
            // A heavy fruit hangs closer to the branch, keeping even the
            // large drupes of queule inside the measured crown envelope.
            let overhang = length * 0.64 / fruit.scale.max(1.).powi(2);
            let origin = center + twig_extent * (d - V::Y * 0.28) + d * overhang;
            let scale = self.r.min(self.h * 0.46).min(1.05)
                * 0.036
                * fruit.scale
                * (radius.x / (self.r * 0.14)).min(1.);
            limb(
                m,
                center,
                origin,
                self.trunk * 0.079,
                scale * 0.083,
                3,
                s.bark,
            );
            let dry = fruit.shape == crate::catalog::FruitShape::Follicles;
            let count = if dry { 1 } else { 2 };
            for j in 0..count {
                let direction = if dry {
                    d + V::Y * 0.23
                } else {
                    d * 0.64 - V::Y + V::Y.cross(d) * (j as f32 - 0.5) * 1.59
                };
                crate::models::fruit::draw(m, fruit, origin, direction, scale, false);
            }
        }
        let shoots =
            if s.phyllotaxis == Phyllotaxis::Opposite && s.leaf_shape == LeafShape::Compound {
                4
            } else if s.leaf_scale < 0.82 && s.phyllotaxis == Phyllotaxis::Opposite {
                7
            } else {
                3
            };
        for j in 0..shoots {
            let a = angle + (j as f32 - 1.) * 1.12 + rng.range(-0.49, 0.49);
            let dir = radial(a);
            let lift = if s.leaf_shape == LeafShape::Scale {
                rng.range(0.1, 1.9)
            } else {
                rng.range(-0.48, 1.36)
            };
            let axis = (dir + V::Y * lift).normalize();
            let tip = center + size * axis * 0.88;
            let u = V::Y.cross(dir);
            let v = axis.cross(u);
            let tint = mix(color, s.accent, rng.range(0.1, 0.76));
            if !m.close && fullness > 0. && s.leaf_shape == LeafShape::Compound {
                let base = tip.lerp(center, 0.28);
                let length = length * fullness.sqrt() * 1.52;
                let midrib = (axis * 0.86 - V::Y * 0.25) * length;
                // A short rachis with paired leaflets, in place of a single
                // solid diamond. Show the underside on the turned tips.
                let across = if j == 1 {
                    u
                } else {
                    (u + v * 0.76).normalize()
                };
                m.tri(
                    base - across * length * 0.045,
                    base + across * length * 0.045,
                    base + midrib,
                    tint,
                );
                for pair in 0..5 {
                    let t = pair as f32 * 0.17;
                    let p = base + midrib * t;
                    let q = base + midrib * (t + 0.21);
                    for side in [-1., 1.] {
                        let end = q + across * side * length * (0.39 - 0.18 * t) + midrib * 0.13;
                        let leaf = if pair == 3 && j == 0 {
                            s.leaf_underside.unwrap_or(tint)
                        } else {
                            shade(tint, 1. + side * 0.13)
                        };
                        m.tri(p, q, end, leaf);
                    }
                }
            } else if !m.close && fullness > 0. {
                let count = match s.phyllotaxis {
                    Phyllotaxis::Whorled | Phyllotaxis::Alternate => 3,
                    _ => 2,
                };
                for k in 0..count {
                    let phase = match s.phyllotaxis {
                        Phyllotaxis::Alternate => k as f32 * super::GOLDEN_ANGLE,
                        _ => k as f32 * TAU / count as f32,
                    };
                    let side = u * phase.cos() + v * phase.sin();
                    let inset = if s.phyllotaxis == Phyllotaxis::Opposite {
                        0.08
                    } else {
                        0.21 - 0.042 * k as f32
                    };
                    let base = tip.lerp(center, inset);
                    let span = (axis * 0.96 + side * 0.64) * length * fullness.sqrt();
                    let span = span.with_y(span.y.min(self.h * 1.025 - base.y));
                    let width = side.cross(axis) * span.length();
                    let mut light = shade(tint, rng.range(0.98, 1.29));
                    if j == 2 && k == 1 {
                        light = s.leaf_underside.unwrap_or(light);
                    }
                    self.blade(m, base, span, width, light);
                }
            }
            if (j == 1 || j == 5 || (m.close && j == 2))
                && fertile
                && t > 0.08
                && rng.range(0., 1.) < 0.52
                && let Some(petals) = self.bloom
            {
                let p = tip + axis * length * if m.close { 0.48 } else { 0.16 };
                let side = u * self.r * 0.005;
                if m.close {
                    // A triangular strip disappears when the camera turns
                    // along its plane. Give exposed flower stalks thickness.
                    let r = length * 0.055;
                    limb(m, center, p, r, r * 0.52, 3, s.foliage);
                } else {
                    m.tri(center - side, center + side, p, s.foliage);
                }
                self.flowers(m, p, axis, u, petals);
            }
        }
    }

    fn blade(&self, m: &mut Mesh, base: V, axis: V, width: V, color: Color) {
        use LeafShape::*;
        let (w, t) = match self.s.leaf_shape {
            Oval => (0.32, 0.48),
            Round => (0.47, 0.5),
            Heart => (0.43, 0.29),
            Lanceolate | Compound => (0.18, 0.37),
            Strap | Linear => (0.10, 0.54),
            Lobed | Spiny => (0.37, 0.54),
            Scale | Needle => (0.072, 0.26),
        };
        let middle = base + axis * t;
        let tip = base + axis * if self.s.apiculate { 1.12 } else { 1. };
        for side in [-1., 1.] {
            let lateral = width * self.s.blade_ratio(w) * side;
            let edge = middle + lateral;
            let tint = shade(color, 1. + side * 0.08);
            m.tri(base, tip, edge, tint);
            match self.s.leaf_shape {
                Lobed | Spiny | Heart => {
                    m.tri(base, edge, base + axis * 0.16 + lateral * 0.94, tint)
                }
                Round => m.tri(edge, tip, base + axis * 0.86 + lateral * 0.65, tint),
                Oval if self.s.leaf_teeth > 0 && side > 0. => {
                    m.tri(edge, base + axis * 0.72 + lateral * 0.86, tip, tint)
                }
                _ => {}
            }
        }
    }

    fn flowers(&self, m: &mut Mesh, tip: V, axis: V, u: V, color: Color) {
        let s = &self.s;
        let size = self.r.min(self.h * 0.42).min(1.4) * 0.037 * s.flower_scale.clamp(0.28, 1.65);
        if s.floral_detail == crate::catalog::FloralDetail::LobedBell {
            crate::models::details::lobed_bell(
                m,
                s,
                s.foliage,
                tip,
                axis * 0.18 - V::Y,
                size,
                false,
            );
            return;
        }
        let count = s
            .flowers_per_cluster
            .unwrap_or(2)
            .clamp(1, if m.close { 16 } else { 8 });
        let n = s.petals.unwrap_or(5).clamp(3, 10);
        let center = s.flower_center.unwrap_or([252, 182, 57]);
        let axis = match s.inflorescence {
            Inflorescence::Pendant => -V::Y,
            Inflorescence::Spike | Inflorescence::Raceme | Inflorescence::Corymb => V::Y,
            _ => axis,
        };
        let v = axis.cross(u);
        let ray = |a: f32| u * a.cos() + v * a.sin();
        if s.petals == Some(0) && s.inflorescence == Inflorescence::Pendant {
            // Male willow catkin. Dust the hanging axis with stamens, with
            // no petals between the stamens and their subtending bracts.
            let end = tip + axis * size * 4.6;
            limb(m, tip, end, size * 0.21, size * 0.13, 4, s.foliage);
            for i in 0..count {
                let at = tip.lerp(end, (i as f32 + 0.5) / count as f32);
                let angle = i as f32 * super::GOLDEN_ANGLE;
                let w = ray(angle + TAU * 0.25) * size * 0.21;
                let brush = at + (ray(angle) * 0.69 + axis * 0.31) * size;
                m.tri(at, brush - w, brush + w, color);
                if m.close {
                    m.tri(brush - w, brush + w, brush + axis * size * 0.36, center);
                }
            }
            return;
        }
        let start = tip - axis * size * 1.6;
        if matches!(
            s.inflorescence,
            Inflorescence::Raceme | Inflorescence::Spike | Inflorescence::Panicle
        ) {
            limb(
                m,
                start,
                tip + axis * size * 3.9,
                size * 0.13,
                size * 0.065,
                3,
                s.foliage,
            );
        }
        for i in 0..count {
            let theta = i as f32 * super::GOLDEN_ANGLE;
            let t = i as f32 / count as f32;
            if s.floral_detail == crate::catalog::FloralDetail::Pompon {
                let center = tip + (axis * 0.78 + ray(theta) * t.sqrt() * 1.7) * size;
                let lateral = ray(theta + TAU * 0.25) * size * 0.094;
                m.tri(tip - lateral, tip + lateral, center, s.bark);
                let mut rng = Random::new(i as u32 + 42);
                if m.close {
                    crown::<8>(m, &mut rng, center, V::splat(size * 0.82), color);
                    for k in 0..44 {
                        let y = (k as f32 + 0.5) / 22. - 1.;
                        let dir =
                            radial(k as f32 * super::GOLDEN_ANGLE) * (1. - y * y).sqrt() + V::Y * y;
                        let w = dir.cross(V::Y) * size * 0.113;
                        let p = center + dir * size * 0.65;
                        m.tri(p - w, p + w, center + dir * size, shade(color, 1.15));
                    }
                } else {
                    crown::<5>(m, &mut rng, center, V::splat(size * 0.93), color);
                }
                continue;
            }
            // Lower pedicels in a corymb reach the same plane as the terminal flower.
            let base = match s.inflorescence {
                Inflorescence::Corymb => {
                    let flower = tip + (axis * 2.4 + ray(theta) * (i as f32).sqrt() * 1.6) * size;
                    let node = tip + axis * size * if i == 0 { 0. } else { 1.8 * (1. - t) };
                    if m.close {
                        limb(m, node, flower, size * 0.085, size * 0.056, 3, s.foliage);
                    } else {
                        let side = ray(theta + TAU * 0.25) * size * 0.085;
                        m.tri(node - side, node + side, flower, s.foliage);
                    }
                    flower
                }
                Inflorescence::Tube => {
                    let p = tip + (axis * 1.67 + ray(theta) * 1.39) * size;
                    let side = ray(theta + TAU * 0.25) * size * 0.33;
                    m.tri(start, p - side, p + side, color);
                    m.tri(start, p - axis * size * 0.58, p + side, shade(color, 0.84));
                    if s.floral_detail == crate::catalog::FloralDetail::Recurved {
                        let style = p + axis * size * 0.96;
                        m.tri(p - side * 0.32, p + side * 0.32, style, center);
                        for k in 0..n {
                            let turn = theta + TAU * k as f32 / n as f32;
                            let curl = p + ray(turn) * size * 0.69 - axis * size * 0.62;
                            m.tri(
                                p + ray(turn) * size * 0.41,
                                p + ray(turn + TAU / n as f32) * size * 0.41,
                                curl,
                                shade(color, 1.23),
                            );
                        }
                        continue;
                    }
                    p
                }
                Inflorescence::Raceme | Inflorescence::Spike | Inflorescence::Panicle => {
                    tip + (axis * (3.9 * t) + ray(theta) * 0.46) * size
                }
                _ => tip + (axis * 0.28 + ray(theta) * (i as f32).sqrt() * 1.08) * size,
            };
            if m.close
                && !matches!(
                    s.inflorescence,
                    Inflorescence::Tube | Inflorescence::Spike | Inflorescence::Corymb
                )
            {
                let node = if matches!(
                    s.inflorescence,
                    Inflorescence::Raceme | Inflorescence::Panicle
                ) {
                    tip + axis * (3.9 * t) * size
                } else {
                    tip
                };
                limb(m, node, base, size * 0.085, size * 0.056, 3, s.foliage);
            }
            if matches!(
                s.floral_detail,
                crate::catalog::FloralDetail::Recurved | crate::catalog::FloralDetail::FreeTepals
            ) {
                let out = (ray(theta) + axis * 0.42).normalize();
                let cross = out.cross(axis);
                let end = base + out * size;
                m.tri(
                    base - cross * size * 0.14,
                    base + cross * size * 0.14,
                    end,
                    color,
                );
                for k in 0..4 {
                    let a = k as f32 * TAU * 0.25;
                    let curl = cross * a.sin() + out.cross(cross) * a.cos();
                    m.tri(
                        base,
                        end + curl * size * 0.17,
                        base + (out * 0.58 + curl * 0.46) * size,
                        color,
                    );
                }
                m.tri(
                    end - cross * size * 0.10,
                    end + cross * size * 0.10,
                    end + out * size * 0.75,
                    center,
                );
                continue;
            }
            let disk = base + axis * size * 0.32;
            if m.close
                && matches!(
                    s.inflorescence,
                    Inflorescence::Standard
                        | Inflorescence::Star
                        | Inflorescence::Corymb
                        | Inflorescence::Cyme
                        | Inflorescence::Umbel
                )
            {
                for j in 0..n {
                    let a = theta + j as f32 * TAU / n as f32;
                    let dir = ray(a) * size;
                    let w = ray(a + TAU * 0.25) * size * 0.46;
                    let mid = base + dir * 0.63 + axis * size * 0.17;
                    let tip = base + dir + axis * size * 0.34;
                    m.quad(base, mid - w, tip, mid + w, color);
                    m.tri(mid - w * 0.6, mid + w * 0.6, disk, center);
                }
                for j in 0..s.stamens.unwrap_or(n).min(24) {
                    let a = j as f32 * super::GOLDEN_ANGLE;
                    let w = ray(a + TAU * 0.25) * size * 0.055;
                    let end =
                        disk + (ray(a) * (0.48 + (a * 0.2).sin() * 0.22) + axis * 0.66) * size;
                    m.tri(disk - w, disk + w, end, color);
                    m.tri(end - w, end + w, end + axis * size * 0.13, center);
                }
                continue;
            }
            for k in 0..n {
                let a = theta + k as f32 * TAU / n as f32;
                if s.inflorescence == Inflorescence::Cup {
                    let r = ray(a) * size;
                    let w = ray(a + TAU * 0.25) * size * 0.56;
                    let lip = base + axis * size * 0.39 + r;
                    m.quad(base, lip - w, lip + r * 0.29, lip + w, color);
                    m.tri(
                        base + r * 0.27 - w * 0.35,
                        base + r * 0.27 + w * 0.35,
                        disk,
                        center,
                    );
                    continue;
                }
                let corner = |a| base + ray(a) * size * 0.59;
                let p = corner(a - TAU * 0.5 / n as f32);
                let q = corner(a + TAU * 0.5 / n as f32);
                m.tri(p, q, base + (ray(a) + axis * 0.28) * size, color);
                m.tri(p, q, disk, mix(color, center, 0.46));
            }
        }
    }

    pub(super) fn pendant(
        &self,
        m: &mut Mesh,
        source: &mut Random,
        bud: V,
        angle: f32,
        girth: f32,
        growth: f32,
    ) {
        let mut rng = Random::new(source.range(1., 1e8) as u32);
        let drop = V::Y * (self.h * rng.range(0.15, 0.34)).min(bud.y * 0.86) * growth;
        let dir = radial(angle);
        let elbow = bud + dir * self.r * 0.16 * growth - drop * 0.33;
        let end = bud + dir * self.r * 0.18 * growth - drop;
        limb(m, bud, elbow, girth * 0.5, girth * 0.36, 3, self.s.bark);
        limb(m, elbow, end, girth * 0.36, girth * 0.10, 3, self.s.bark);
        if self.leafiness > 0. {
            let across = V::Y.cross(dir);
            for i in 0..11 {
                let t = i as f32 / 11.;
                let p = if t < 0.33 {
                    bud.lerp(elbow, t / 0.33)
                } else {
                    elbow.lerp(end, (t - 0.33) / 0.67)
                };
                let sign = if i % 2 == 0 { 1. } else { -1. };
                let blade =
                    (across * sign * self.r * 0.084 * growth - drop * 0.25) * self.leafiness;
                let width = (dir + across * sign * 0.57) * self.r * 0.038 * growth * self.leafiness;
                let tint = mix(self.s.foliage, self.s.accent, rng.range(0.05, 0.78));
                for side in [-1., 1.] {
                    m.tri(
                        p,
                        p + blade * 0.4 + width * side,
                        p + blade,
                        shade(tint, 1. + side * 0.11),
                    );
                }
            }
        }
    }
}
