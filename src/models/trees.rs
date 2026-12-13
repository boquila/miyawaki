use std::f32::consts::TAU;

use super::shapes::{Color, Random, crown, limb, mix, radial, shade};
use crate::catalog::{Architecture, Form, LeafShape, Species};
use crate::mesh::Mesh;
use glam::{Vec3 as V, vec3};

const GOLDEN_ANGLE: f32 = 2.399963;

mod canopy;
mod sprays;
mod stem;

use stem::Stem;

/// Dimensions are always the full crown envelope. Dropping leaves never
/// shrinks the wood or reseeds it, even when flowers are also present.
struct Tree<'a> {
    s: &'a Species,
    h: f32,
    r: f32,
    trunk: f32,
    phase: f32,
    leafiness: f32,
    bloom: Option<Color>,
}

#[allow(clippy::too_many_arguments)]
pub(super) fn broadleaf(
    m: &mut Mesh,
    s: &Species,
    h: f32,
    r: f32,
    age: f32,
    rng: &mut Random,
    leafiness: f32,
    bloom: Option<Color>,
) {
    // Keep thumbnails and placed plants deterministic without giving species
    // with the same habit an identical branching pattern in the library.
    let id_hash =
        s.id.bytes()
            .fold(0u32, |v, b| v.wrapping_mul(16777619) ^ b as u32);
    let mut skeleton = Random::new(id_hash ^ rng.range(1., 1e8) as u32);
    let tree = Tree {
        s,
        h,
        r,
        phase: skeleton.range(0., TAU),
        leafiness: leafiness.clamp(0., 1.),
        bloom,
        trunk: (0.018 + age * 0.008) * h.min(r * 2.8),
    };
    tree.grow(m, &mut skeleton);
}

impl Tree<'_> {
    fn grow(&self, m: &mut Mesh, rng: &mut Random) {
        use Architecture::*;
        let architecture = self.s.architecture;
        let n = if architecture == MultiStem { 3 } else { 1 };
        let stems: Vec<_> = (0..n).map(|i| self.stem(m, i, rng)).collect();
        let count = match architecture {
            MultiStem | Layered => 15,
            Umbrella | Open => 12,
            Standard => 13,
        };
        // Isolate foliage and flower streams from the winter skeleton.
        let mut leaves = Random::new(rng.range(1., 1e8) as u32);
        for i in 0..count {
            let t = i as f32 / (count - 1) as f32;
            let turn = match architecture {
                Layered => (i % 3) as f32 * TAU / 3. + (i / 3) as f32 * GOLDEN_ANGLE,
                MultiStem => {
                    (i % 3) as f32 * TAU / 3. + ((i / 3) as f32 * GOLDEN_ANGLE).sin() * 0.82
                }
                _ => i as f32 * GOLDEN_ANGLE,
            };
            let angle = self.phase + turn + rng.range(-0.15, 0.15);
            let stem = &stems[i % n];
            self.bough(m, stem, angle, t, rng, &mut leaves);
        }
        // A terminal leader on every stem, including the shorter co-dominants.
        for stem in &stems {
            let p = stem.at(1.);
            let height = self.h * 0.094;
            let spread = if self.s.form == Form::Conifer {
                0.21
            } else {
                0.35
            };
            let radius = vec3(self.r * spread, height, self.r * spread);
            let center = p - V::Y * height;
            self.cluster(m, &mut leaves, center, radius, self.phase, 1.);
            for j in 0..4 {
                let t = j as f32 / 3.;
                let d = radial(self.phase + j as f32 * GOLDEN_ANGLE);
                let a = stem.at(0.71 + t * 0.21);
                let b = center + d * radius.x * (0.95 - 0.64 * t) + V::Y * height * (t * 1.1 - 0.3);
                let c = a.lerp(b, 0.54) + d * radius.x * 0.17;
                let side = V::Y.cross(d) * self.r;
                let girth = self.trunk * (0.14 - 0.055 * t);
                limb(m, a, c, girth, girth * 0.66, 4, self.s.bark);
                self.fork(m, c, b, side, girth * 0.71);
                self.fork(
                    m,
                    c,
                    b - side * 0.14 - V::Y * height * 0.26,
                    -side,
                    girth * 0.5,
                );
            }
        }
    }

    /// The form defines the silhouette. Architecture controls how the
    /// branches reach that silhouette, independent of the leaf palette.
    fn profile(&self, t: f32) -> (f32, f32, f32) {
        match self.s.form {
            Form::Conifer if self.s.leaf_shape == LeafShape::Scale => (0.10, 1. - 0.76 * t, 0.12),
            // Conical broadleaf trees carry flat, spreading fans. Keep the
            // gaps between their tiers distinct from a scale-leaved leader.
            Form::Conifer => (0.19, 1. - 0.52 * t.powi(2), 0.076),
            Form::Column => (0.19, 1. - 0.45 * t.powi(3), 0.17),
            Form::Spreading => (0.38, 1. - 0.46 * t.powi(2), 0.105),
            Form::Weeping => (0.34, 1. - 0.43 * t.powi(3), 0.135),
            _ if self.s.architecture == Architecture::MultiStem => {
                (0.315, 1. - 0.21 * (2. * t - 0.62).powi(2), 0.124)
            }
            _ if self.s.phyllotaxis == crate::catalog::Phyllotaxis::Opposite => {
                (0.18, 1. - 0.38 * (1.72 * t - 0.65).powi(2), 0.158)
            }
            _ => (0.26, 1. - 0.24 * (2. * t - 0.64).powi(2), 0.148),
        }
    }

    fn bough(
        &self,
        m: &mut Mesh,
        stem: &Stem,
        angle: f32,
        t: f32,
        rng: &mut Random,
        leaves: &mut Random,
    ) {
        use Architecture::*;
        let (skirt, width, depth) = self.profile(t);
        let (level, start, lift) = match self.s.architecture {
            MultiStem => (t, 0.15 + 0.6 * t, 0.025),
            Umbrella => ((t * 0.88 + 0.12).sqrt(), 0.235 + t * t * 0.39, 0.04),
            Open if self.s.leaf_shape == LeafShape::Round => (t, 0.105 + 0.61 * t * t, -0.015),
            Open => (t, 0.155 + 0.50 * t * t, 0.014),
            Layered if self.s.leaf_shape == LeafShape::Scale => (t, 0.10 + 0.66 * t, 0.017),
            Layered => {
                let level = (t * 4.).round() * 0.16 + t * 0.36;
                (level, skirt + (0.81 - skirt) * level, -0.015)
            }
            Standard => (t, skirt * 0.56 + t * 0.58, 0.),
        };
        let direction = radial(angle);
        let side = V::Y.cross(direction);
        let reach = self.r * width * rng.range(0.94, 1.02);
        let y = self.h * V::Y;
        let extent = direction * reach;
        let lateral = side * reach;
        let center_h = skirt + depth + (0.955 - skirt - 2. * depth) * level;
        let center = y * (center_h + rng.range(-0.22, 0.22) * depth) + extent * 0.52;
        let a = stem.at(start);
        let b = a.lerp(center, 0.44) + lateral * rng.range(-0.17, 0.17) + y * lift;
        let c = b.lerp(center, 0.59) + lateral * rng.range(-0.10, 0.10) - y * depth * 0.26;
        let bark = self.s.bark;
        let girth = self.trunk * (0.54 - t * 0.29);
        limb(m, a, b, girth, girth * 0.78, 5, bark);
        limb(m, b.lerp(a, 0.06), c, girth * 0.8, girth * 0.52, 4, bark);
        limb(
            m,
            c.lerp(b, 0.07),
            center,
            girth * 0.51,
            girth * 0.26,
            4,
            bark,
        );
        let density = self.s.crown_density.clamp(0.56, 1.4);
        let radius = vec3(reach * 0.39, self.h * depth, reach * 0.39);
        self.cluster(m, leaves, center, radius * density, angle, t);
        for (j, sign) in [0., 1., -1.].into_iter().enumerate() {
            let joint = [c, b, b.lerp(c, 0.65)][j];
            let spread = if j == 0 { 0.74 } else { rng.range(0.39, 0.62) };
            let outward = direction * spread + side * sign * rng.range(0.26, 0.38);
            let offset = rng.range(-0.84, 0.61) * depth;
            let bud = y * (center_h + offset) + outward * reach;
            let elbow = joint.lerp(bud, 0.56) + lateral * rng.range(-0.078, 0.078) - y * 0.025;
            let twig = girth * 0.46;
            for k in 0..self.s.thorn_count.min(4) {
                let d = radial(angle + 1.23 + k as f32 * TAU / self.s.thorn_count as f32);
                let base = joint.lerp(elbow, 0.56);
                let tip = base + d * self.r * 0.072 + y * 0.019;
                let side = (elbow - joint).normalize() * twig;
                m.tri(base - side, base + side, tip, shade(bark, 1.35));
                m.tri(base - side, base + V::Y * twig, tip, bark);
            }
            limb(m, joint, elbow, twig, twig * 0.65, 3, bark);
            limb(
                m,
                elbow.lerp(joint, 0.05),
                bud,
                twig * 0.66,
                twig * 0.37,
                3,
                bark,
            );
            let tip = bud + outward.normalize() * reach * 0.18 + y * depth * rng.range(0.20, 0.66);
            self.fork(m, bud, tip, lateral, twig * 0.53);
            self.fork(
                m,
                elbow,
                bud - extent * 0.14 + y * depth * 0.59,
                -lateral,
                twig * 0.44,
            );
            let size = radius * vec3(0.66, 0.74, 0.66) * density.min(1.13);
            self.cluster(m, leaves, bud, size, angle + sign * 0.84, t);
            if self.s.form == Form::Weeping {
                self.pendant(m, leaves, bud, angle + sign * 0.84, twig);
            }
        }
    }

    /// Triangular taper plus a split fine tip, visible against the winter sky.
    fn fork(&self, m: &mut Mesh, a: V, b: V, side: V, girth: f32) {
        let color = self.s.bark;
        limb(m, a, b, girth, girth * 0.34, 3, color);
        for sign in [-1., 1.] {
            let fork = a.lerp(b, 0.47 + sign * 0.14);
            let end = b + side * 0.097 * sign - (b - a) * 0.16 + V::Y * self.h * 0.018;
            let u = (b - a).cross(side).normalize_or_zero() * girth * 0.67;
            let v = (end - fork).cross(u).normalize_or_zero() * girth * 0.67;
            m.tri(fork + u, fork - u, end, color);
            m.tri(fork + v, fork - v, end, color);
        }
    }
}

/// Araucaria-like spokes terminating in upturned, scale-leaved branchlets.
pub(super) fn whorled(m: &mut Mesh, s: &Species, h: f32, r: f32, rng: &mut Random) {
    let y = V::Y * h;
    let trunk = h * 0.04;
    let mut phase = rng.range(0., TAU);
    limb(m, V::ZERO, y * 0.94, trunk, trunk * 0.3, 8, s.bark);
    for tier in 0..5 {
        let t = tier as f32 * 0.25;
        let origin = y * (0.23 + t * 0.55);
        let tone = mix(s.foliage, s.accent, t * 0.52);
        phase += GOLDEN_ANGLE;
        for i in 0..6 {
            let a = phase + i as f32 * TAU / 6. + rng.range(-0.08, 0.08);
            let spoke = radial(a) * r * (0.96 - 0.68 * t * t) * rng.range(0.94, 1.04);
            let knee = origin + spoke * 0.32 + y * 0.03;
            let elbow = origin + spoke * 0.72 + y * (t * 0.08 + 0.01);
            let tip = origin + spoke + y * (t * 0.07 + rng.range(0.09, 0.14));
            let thickness = (0.09 - t * 0.031) * r;
            limb(m, origin, knee, trunk * 0.46, trunk * 0.26, 4, s.bark);
            limb(m, knee, elbow, thickness * 0.58, thickness, 5, tone);
            let end = elbow.lerp(tip, 0.68);
            limb(m, elbow, end, thickness, thickness * 0.94, 5, tone);
            limb(
                m,
                end,
                tip,
                thickness * 0.94,
                thickness * 0.06,
                5,
                mix(tone, s.accent, 0.53),
            );
            // Stiff overlapping triangular scales spiral around the branch.
            for (p, q) in [(knee, elbow), (elbow, tip)] {
                let axis = (q - p).normalize();
                let tangent = axis.cross(V::Y).normalize();
                let normal = tangent.cross(axis);
                let steps = if m.close { 70 } else { 21 };
                for j in 0..steps {
                    let u = j as f32 / steps as f32;
                    let (sn, cs) = (j as f32 * GOLDEN_ANGLE).sin_cos();
                    let d = tangent * cs + normal * sn;
                    let side = axis.cross(d) * thickness * 0.59;
                    let base = p.lerp(q, u * 0.88) + d * thickness * 0.57;
                    let point = base
                        + axis * thickness * 0.96
                        + d * thickness * 0.91 * s.leaf_scale.clamp(0.65, 1.3);
                    let leaf = mix(tone, s.accent, 0.22 + u * 0.36);
                    m.tri(base - side, base + side, point, leaf);
                    m.tri(
                        base + side,
                        base + axis * thickness * 0.7,
                        point,
                        shade(leaf, 0.87),
                    );
                }
            }
        }
    }
    crown::<7>(
        m,
        rng,
        y * 0.89,
        vec3(r * 0.14, h * 0.11, r * 0.14),
        s.accent,
    );
}

/// Feather-shaped palm fronds. Each leaf has a curved ridge with paired pinnae.
pub(super) fn palm(m: &mut Mesh, s: &Species, h: f32, r: f32, age: f32, rng: &mut Random) {
    let y = V::Y * h;
    // The modeled decade is predominantly a rosette of pinnate leaves.
    // Only the swollen leaf bases should stand above the soil at this age.
    let base = y * (0.085 + 0.06 * age);
    let trunk = (h * 0.10).min(r * 0.23);
    limb(m, V::ZERO, base, trunk, trunk * 0.83, 10, s.bark);
    crown::<7>(
        m,
        rng,
        base,
        vec3(trunk * 1.26, h * 0.084, trunk * 1.26),
        s.bark,
    );
    let phase = rng.range(0., TAU);
    for i in 0..26 {
        let t = i as f32 / 25.;
        let forward = radial(phase + i as f32 * GOLDEN_ANGLE);
        let across = V::Y.cross(forward);
        let reach = r * (0.97 - t.powi(3) * 0.68);
        let color = mix(s.foliage, s.accent, t * 0.58 + rng.range(0., 0.16));
        let point = |u: f32| {
            let arch = (1. - t) * u * (1. - u) * 1.48;
            base + forward * reach * u + V::Y * (arch * h + (h - base.y) * u * (0.9 * t + 0.1))
        };
        limb(m, base, point(0.27), r * 0.024, r * 0.012, 3, color);
        const STEP: f32 = 0.83 / 18.;
        for j in 0..18 {
            let u = 0.17 + STEP * j as f32;
            let width = r * (0.072 + 0.10 * (u * TAU * 0.5).sin());
            for side in [-1., 1.] {
                let a = point(u);
                let b = point(u + STEP);
                let c = b + across * side * width + forward * width * 0.39 - y * 0.048;
                let d = a + across * side * width * 0.77 + forward * width * 0.29 - y * 0.019;
                m.tri(a, b, c, shade(color, rng.range(0.95, 1.12)));
                m.tri(a, c, d, shade(color, rng.range(0.91, 1.02)));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::{Catalog, Group};

    #[test]
    fn bare_wood_is_preserved_when_the_tree_blooms() {
        for s in &Catalog::bundled().unwrap().plants {
            if s.group != Group::Tree || matches!(s.form, Form::Whorled | Form::Palm) {
                continue;
            }
            let (h, d) = s.size(6.);
            let mesh = |leaves, flowers| {
                let mut m = Mesh::default();
                broadleaf(
                    &mut m,
                    s,
                    h,
                    d * 0.5,
                    0.6,
                    &mut Random::new(192),
                    leaves,
                    flowers,
                );
                m.vertices
            };
            let bare = mesh(0., None);
            let full = mesh(1., s.flower);
            assert!(full.len() > bare.len());
            assert!(bare.iter().any(|p| p[1] >= 0.97 * h));
            let mut summer = full.iter();
            for vertex in bare {
                assert!(summer.any(|v| *v == vertex), "{} changed structure", s.id);
            }
        }
    }
}
