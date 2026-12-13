//! Botanical geometry shared by non-tree strata. Nodes, leaf arrangements and
//! pedicels are independent controls, following PlantStudio's organ model.
//! https://kurtz-fernhout.com/PlantStudio/help/plantstudioInflorescence_parameters.html
mod herbs;
mod macro_view;
pub use macro_view::blossom;
mod shrubs;

use super::shapes::{Color, Random, limb, mix, radial, shade};
use crate::catalog::{Inflorescence as Head, LeafShape, Phyllotaxis, Species};
use crate::mesh::Mesh;
use glam::Vec3;
pub(super) use herbs::flower;
pub(super) use shrubs::shrub;
use std::f32::consts::TAU;

const UP: Vec3 = Vec3::Y;
const GOLDEN_ANGLE: f32 = 2.399963;
const POLLEN: Color = [255, 190, 43];

/// Keep opposite pairs at the same node, rotating each pair a quarter turn.
pub(super) fn node(i: usize, order: Phyllotaxis) -> (usize, f32) {
    match order {
        Phyllotaxis::Opposite => (i / 2, (i / 2 + 2 * (i % 2)) as f32 * TAU / 4.),
        Phyllotaxis::Whorled => (i / 3, (i / 3 + 2 * (i % 3)) as f32 * TAU / 6.),
        _ => (i, i as f32 * GOLDEN_ANGLE),
    }
}

/// Folded midrib with independently drooping tip.
fn blade(m: &mut Mesh, foot: Vec3, ridge: Vec3, tip: Vec3, width: Vec3, c: Color) {
    let fold = ridge + UP * width.length() * 0.41;
    for side in [-1., 1.] {
        let edge = ridge + width * side;
        m.tri(foot, fold, edge, shade(c, 0.86 + side * 0.07));
        m.tri(fold, tip, edge, shade(c, 1.04 + side * 0.07));
    }
}

fn leaf(m: &mut Mesh, shape: LeafShape, foot: Vec3, tip: Vec3, width: Vec3, c: Color) {
    use LeafShape::*;
    let d = tip - foot;
    let rise = UP * (width.length() * 0.55);
    match shape {
        Compound => {
            // Terminal leaflet and three opposite pairs along the rachis.
            m.tri(foot - width * 0.08, foot + width * 0.08, tip, c);
            for j in 0..3 {
                let b = foot + d * (0.13 + j as f32 * 0.21);
                for sign in [-1., 1.] {
                    let end = b + width * sign + d * 0.19;
                    let mid = b.lerp(end, 0.58) + rise * 0.35;
                    m.tri(b, mid - d * 0.11, end, c);
                    m.tri(b, mid + d * 0.11, end, shade(c, 1.14));
                }
            }
            blade(m, foot + d * 0.69, foot + d * 0.86, tip, width * 0.39, c);
        }
        Spiny | Lobed | Round | Heart => {
            let heart = matches!(shape, Heart);
            for side in [-1., 1.] {
                let w = width * side;
                let origin = foot + d * 0.38 + rise;
                let mut last = foot;
                for (j, (t, b)) in [
                    (if heart { -0.07 } else { 0.23 }, 0.78),
                    (0.49, 1.),
                    (0.79, 0.73),
                    (1., 0.),
                ]
                .into_iter()
                .enumerate()
                {
                    let p = foot + d * t + w * b;
                    let tint = shade(c, 0.87 + j as f32 * 0.067 + side * 0.06);
                    if matches!(shape, Spiny | Lobed) && j > 0 {
                        let tooth = last.lerp(p, 0.45) + w * 0.4 + d * 0.11;
                        m.tri(origin, last, tooth, tint);
                        m.tri(origin, tooth, p, shade(tint, 1.1));
                    } else {
                        m.tri(origin, last, p, tint);
                    }
                    last = p;
                }
            }
        }
        _ => {
            let (t, w) = match shape {
                Linear | Needle => (0.40, 0.26),
                Strap => (0.49, 0.45),
                Lanceolate => (0.43, 0.63),
                _ => (0.56, 1.),
            };
            blade(m, foot, foot + d * t + rise * w, tip, width * w, c);
        }
    }
}

/// Small pointed bud, grain or berry with a contrasting exposed end.
fn bud(m: &mut Mesh, base: Vec3, tip: Vec3, width: f32, c: Color) {
    let axis = (tip - base).normalize_or_zero();
    let side = if axis.y.abs() > 0.9 { Vec3::X } else { UP };
    let u = axis.cross(side).normalize_or_zero() * width;
    let v = axis.cross(u);
    let mid = base.lerp(tip, 0.54);
    for (a, b) in [(u, v), (v, -u), (-u, -v), (-v, u)] {
        m.tri(base, mid + a, mid + b, shade(c, 0.82));
        m.tri(tip, mid + a, mid + b, shade(c, 1.08));
    }
}

pub(super) fn grass(
    m: &mut Mesh,
    s: &Species,
    h: f32,
    r: f32,
    rng: &mut Random,
    leafiness: f32,
    bloom: Option<Color>,
) {
    let phase = rng.range(0., TAU);
    let rush = s.inflorescence == Head::Rush;
    let plume = s.inflorescence == Head::Plume;
    let awned = s.inflorescence == Head::Awned;
    let y = UP * h * (0.35 + leafiness * 0.65);
    let count = (64. * s.crown_density * leafiness).clamp(12., 114.) as usize;
    for i in 0..count {
        let dir = radial(phase + i as f32 * GOLDEN_ANGLE);
        let t = i as f32 / count as f32;
        let reach = dir * (r * (1. - 0.92 * t));
        let color = shade(s.foliage, rng.range(0.75, 1.2));
        if rush {
            let tip = reach + y * (rng.range(0.46, 0.7) + t * 0.26);
            let foot = reach * 0.52;
            let w = r * 0.021 * s.leaf_scale;
            limb(m, foot, tip, w, w * 0.25, 3, color);
        } else {
            let foot = reach * 0.12;
            let crest = reach * 0.48 + y * (rng.range(0.27, 0.46) + t * 0.15);
            let drop = if plume {
                0.06
            } else if awned {
                0.12
            } else {
                0.24
            };
            let tip = reach + y * (rng.range(drop, drop + 0.15) + t * 0.46);
            let width = UP.cross(dir) * r * s.leaf_scale * if plume { 0.066 } else { 0.044 };
            if plume || awned {
                // Arching blades with a gradually tapering, pendulous end.
                let control = crest * 2. - (foot + tip) * 0.5;
                let mut a = foot - width * 0.52;
                let mut b = foot + width * 0.52;
                for j in 1..=4 {
                    let u = j as f32 * 0.25;
                    let p = foot.lerp(control, u).lerp(control.lerp(tip, u), u);
                    let w = width * (1. - u);
                    m.quad(a, b, p + w, p - w, shade(color, 0.82 + 0.35 * u));
                    (a, b) = (p - w, p + w);
                }
            } else {
                blade(m, foot, crest, tip, width, color);
            }
        }
    }
    let heads = if plume { 6 } else { 9 };
    for i in 0..heads {
        let t = i as f32 / heads as f32;
        let dir = radial(phase + GOLDEN_ANGLE * i as f32);
        let tip = y * (1. - 0.24 * t) + dir * r * (0.16 + 0.64 * t);
        let length = if plume {
            0.31
        } else if awned {
            0.25
        } else {
            0.16
        };
        let base = if rush {
            (dir * r * 0.12).lerp(tip, 0.85)
        } else {
            tip - y * length - dir * r * 0.12
        };
        let stem = if rush { tip } else { base };
        limb(m, dir * r * 0.12, stem, r * 0.015, r * 0.008, 3, s.foliage);
        let Some(c) = bloom else { continue };
        let w = r * s.flower_scale;
        if rush {
            // A lateral cluster on the upright, uninterrupted rush culm.
            for j in 0..s.flowers_per_cluster.unwrap_or(3).clamp(2, 5) {
                let d = radial(phase + j as f32 * 1.2);
                let end = base + d * w * 0.1 + y * (0.059 + j as f32 * 0.01);
                bud(m, base, end, w * 0.041, c);
            }
        } else if awned {
            // An open panicle with fine, bent awns diverging beyond the grain.
            limb(m, base, tip, w * 0.008, w * 0.002, 3, c);
            let n = s.flowers_per_cluster.unwrap_or(6).clamp(2, 10);
            for j in 0..n {
                let u = j as f32 / n as f32;
                let d = radial(phase + j as f32 * GOLDEN_ANGLE);
                let a = base.lerp(tip, 0.62 * u);
                let b = base.lerp(tip, 0.62 * u + 0.15) + d * w * 0.063;
                let kink = b + d * w * 0.021 + y * 0.026;
                let awn = kink + d * w * 0.126 + y * 0.045;
                let edge = UP.cross(d) * w * 0.024;
                m.tri(a, b - edge, b + edge, c);
                m.tri(b - edge, b + edge, kink, shade(c, 0.78));
                m.tri(kink - edge * 0.45, kink + edge * 0.45, awn, c);
            }
        } else {
            let width = if plume { 0.068 } else { 0.027 };
            bud(m, base, tip, w * width, c);
            let n = s
                .flowers_per_cluster
                .unwrap_or(if plume { 24 } else { 7 })
                .clamp(3, 30);
            for j in 0..n {
                let u = j as f32 / n as f32;
                let d = radial(phase + j as f32 * GOLDEN_ANGLE);
                let root = base.lerp(tip, u * 0.77);
                let end = base.lerp(tip, u * 0.77 + 0.22)
                    + d * w * width * (1.32 - u) * if plume { 1.8 } else { 1. };
                let mid = root.lerp(end, 0.5);
                let edge = UP.cross(d) * w * width * 0.46;
                m.tri(root, mid - edge, end, shade(c, 0.85));
                m.tri(root, mid + edge, end, shade(c, 1.12));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::Catalog;

    #[test]
    fn opposite_leaves_share_nodes_and_change_plane() {
        let (a, first) = node(0, Phyllotaxis::Opposite);
        let (b, paired) = node(1, Phyllotaxis::Opposite);
        let (c, next) = node(2, Phyllotaxis::Opposite);
        assert_eq!((a, b, c), (0, 0, 1));
        assert!(radial(first).dot(radial(paired)) < -0.999);
        assert!(radial(first).dot(radial(next)).abs() < 0.001);
    }

    #[test]
    fn flower_head_controls_are_independent_of_species_id_and_dormant_foliage() {
        let catalog = Catalog::embedded();
        let mut s = catalog.plants[0].clone();
        s.inflorescence = Head::Awned;
        s.flowers_per_cluster = Some(6);
        let vertices = |s: &Species, bloom| {
            let mut mesh = Mesh::default();
            grass(&mut mesh, s, 1., 0.4, &mut Random::new(17), 1., bloom);
            mesh.vertices
        };
        let bloom = Some(POLLEN);
        let panicle = vertices(&s, bloom);
        let foliage = vertices(&s, None);
        s.id = "another-grass".into();
        assert!(panicle == vertices(&s, bloom));
        s.inflorescence = Head::Spike;
        // A separate shape can change both blade posture and spikelet structure.
        assert!(panicle != vertices(&s, bloom));
        s.inflorescence = Head::Awned;
        s.flowers_per_cluster = Some(2);
        assert!(panicle != vertices(&s, bloom));
        assert!(foliage == vertices(&s, None));
    }

    #[test]
    fn macro_flowers_make_finite_meshes() {
        let mut mesh = Mesh::default();
        for plant in Catalog::embedded()
            .plants
            .iter()
            .filter(|s| s.petals.is_some())
        {
            mesh.vertices.clear();
            crate::models::blossom(&mut mesh, plant);
            assert!(!mesh.vertices.is_empty(), "{}", plant.id);
            assert!(
                mesh.vertices.iter().flatten().all(|n| n.is_finite()),
                "{}",
                plant.id
            );
        }
    }
}
