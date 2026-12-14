use std::f32::consts::TAU;

use super::Seasonal;
use super::shapes::{Color, Random, crown, limb, mix, radial, shade};
use crate::catalog::{Architecture, Form, LeafShape};
use crate::mesh::Mesh;
use glam::{Vec3 as V, vec3};

const GOLDEN_ANGLE: f32 = 2.399963;

mod canopy;
mod shoots;
mod sprays;
mod stem;

use stem::Stem;

/// Dimensions are always the full crown envelope. Dropping leaves never
/// shrinks the wood or reseeds it, even when flowers are also present.
struct Tree<'a> {
    s: Seasonal<'a>,
    h: f32,
    r: f32,
    trunk: f32,
    seed: u32,
    year: f32,
    phase: f32,
    leafiness: f32,
    bloom: Option<Color>,
}

#[allow(clippy::too_many_arguments)]
pub(super) fn broadleaf(
    m: &mut Mesh,
    s: &Seasonal<'_>,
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
    let seed = id_hash ^ rng.range(1., 1e8) as u32;
    let mut skeleton = Random::new(seed);
    let tree = Tree {
        s: *s,
        h,
        r,
        seed,
        year: age * crate::catalog::LAST_YEAR as f32,
        phase: skeleton.range(0., TAU),
        leafiness: leafiness.clamp(0., 1.),
        bloom,
        trunk: s.collar_radius(age * crate::catalog::LAST_YEAR as f32),
    };
    tree.grow(m);
}

impl Tree<'_> {
    /// Triangular taper plus a split fine tip, visible against the winter sky.
    fn fork(&self, m: &mut Mesh, a: V, b: V, side: V, girth: f32) {
        let color = self.s.bark;
        limb(m, a, b, girth, girth * 0.34, 3, color);
        if m.woodland {
            return;
        }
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
pub(super) fn whorled(m: &mut Mesh, s: &Seasonal<'_>, h: f32, r: f32, year: f32, rng: &mut Random) {
    let y = V::Y * h;
    let trunk = h * 0.019;
    let mut phase = rng.range(0., TAU);
    limb(m, V::ZERO, y * 0.97, trunk, trunk * 0.28, 8, s.bark);
    let interval = s.tier_interval();
    for tier in 0..s.tier_count(year) {
        let birth = tier as f32 * interval - interval * 0.62;
        let age = year - birth;
        if age <= 0. {
            continue;
        }
        // Fixed insertion height. Only the leader above an existing tier extends.
        let level = s.tier_height(tier);
        let origin = V::Y * level;
        let tone = mix(s.foliage, s.accent, 0.46 * level / h);
        let extension = if tier == 0 {
            1.
        } else {
            1. - (-age / 1.82).exp()
        };
        phase += GOLDEN_ANGLE;
        let spokes = if tier % 3 == 0 { 5 } else { 6 };
        for i in 0..spokes {
            let a = phase + i as f32 * TAU / spokes as f32 + rng.range(-0.09, 0.09);
            let spoke = radial(a) * r * extension * 0.95 * rng.range(0.94, 1.04);
            let lift = V::Y * ((h - level) * 0.82).min(0.15 * h) * extension;
            let knee = origin + spoke * 0.29 + lift * 0.17;
            let elbow = origin + spoke * 0.73 + lift * (0.14 + 0.21 * level / h);
            let tip = origin + spoke + lift * rng.range(0.81, 1.08);
            let thickness = (0.077 * r).min(0.046) * extension.sqrt();
            limb(
                m,
                origin,
                knee,
                thickness * 0.62,
                thickness * 0.54,
                4,
                s.bark,
            );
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
                let axis = (q - p).normalize_or_zero();
                let tangent = axis.cross(V::Y).normalize_or_zero();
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
    // Juvenile Araucaria retain imbricate leaves along their leader.
    // Successive ages expose the oldest bark below the living crown.
    let low = s.size((year - 6.).max(0.)).0 * (year / 6.).min(1.) * 0.81;
    let length = s.growth.leaf_length_cm.unwrap_or(3.8) * 0.01;
    let spacing = if m.close { 0.0032 } else { 0.011 };
    let apex = V::Y * (h - length * 0.54);
    limb(m, y * 0.85, apex, trunk * 0.42, trunk * 0.28, 5, s.foliage);
    for j in (0..=((apex.y - low) / spacing) as usize).rev() {
        let level = low + j as f32 * spacing;
        let dir = radial((level / spacing).round() * GOLDEN_ANGLE);
        let rise = ((h - level) / length).min(1.);
        let width = V::Y.cross(dir) * length * s.blade_ratio(0.24);
        let base = V::Y * level + dir * trunk * (1. - level / h * 0.73);
        let tip = base + (dir * rise * 0.89 + V::Y * (1. - rise * 0.49)) * length;
        let ridge = base.lerp(tip, 0.43) + dir * length * 0.18;
        let color = mix(s.foliage, s.accent, (level / h).powi(3));
        for sign in [-1., 1.] {
            m.tri(
                base + sign * width,
                tip,
                ridge,
                shade(color, 1. + sign * 0.08),
            );
            m.tri(base, base + sign * width, ridge, color);
        }
    }
}

/// Feather-shaped palm fronds. Each leaf has a curved ridge with paired pinnae.
pub(super) fn palm(m: &mut Mesh, s: &Seasonal<'_>, h: f32, r: f32, year: f32, rng: &mut Random) {
    let stem = V::Y * h * (0.038 + year * 0.004);
    let trunk = (h * 0.038).min(r * 0.10);
    limb(m, V::ZERO, stem, trunk, trunk * 0.83, 10, s.bark);
    crown::<7>(
        m,
        rng,
        stem,
        vec3(trunk * 1.35, h * 0.045, trunk * 1.35),
        s.bark,
    );
    let phase = rng.range(0., TAU);
    let rate = s.frond_rate();
    let first_divided = s.growth.pinnate_year.unwrap_or(1) as f32;
    // At planting, six leaves of different ages. Older leaves rotate
    // outwards as a new upright spear unfolds at the centre.
    for i in -6..=(year * rate).floor() as i32 {
        let born = i as f32 / rate;
        let age = year - born;
        let life = s.growth.leaf_life_years.unwrap_or(5.8);
        if age <= 0. || age >= life {
            continue;
        }
        let forward = radial(phase + i as f32 * 139.5_f32.to_radians());
        let side = V::Y.cross(forward);
        let t = (age / life).min(1.);
        let opening = (t * 1.19).min(1.);
        let vigor = (age * rate).min(1.) * ((life - age) * rate).min(1.).sqrt();
        let reach = r * opening.sqrt() * vigor;
        let color = mix(
            mix(s.accent, s.foliage, t),
            [155, 112, 62],
            ((t - 0.8) * 4.).max(0.),
        );
        let height = (h - stem.y) * (1. - opening.powi(2) * 0.86) * vigor;
        let point = |u: f32| {
            let arch = opening * u * (1. - u) * 1.12;
            stem + forward * reach * u + V::Y * (arch * h * vigor + height * u)
        };
        let divided = born >= first_divided;
        let count = if divided {
            11 + ((born - first_divided) * 1.65) as usize
        } else {
            12
        };
        let width = if divided {
            0.245 * r * vigor
        } else {
            s.growth.leaf_width_cm.map_or(0.124 * r, |w| w * 0.005) * vigor
        };
        // Persistent overlapping bases sheathe the juvenile bud.
        let sheath = side * trunk * 0.71 * vigor;
        for sign in [-1., 1.] {
            m.quad(
                stem * 0.12,
                stem + sheath * sign,
                point(0.135),
                stem + forward * trunk * 1.48 * vigor,
                mix(s.bark, color, 0.34),
            );
        }
        let petiole = if divided {
            0.21
        } else {
            let ideal = s.growth.leaf_length_cm.map_or(h * 0.66, |l| l * 0.01);
            (1. - ideal / height.hypot(reach).max(0.01) * vigor).clamp(0.10, 0.44)
        };
        limb(
            m,
            stem,
            point(petiole),
            r * 0.014 * vigor,
            r * 0.009 * vigor,
            4,
            color,
        );
        for j in 0..count {
            let segment = (1. - petiole) / count as f32;
            let u = petiole + j as f32 * segment;
            let a = point(u);
            let b = point(u + segment);
            if divided {
                limb(
                    m,
                    a,
                    b,
                    r * 0.012 * vigor * (1. - u * 0.68),
                    r * 0.012 * vigor * (1. - (u + segment) * 0.68),
                    3,
                    shade(color, 1.22),
                );
            }
            let envelope = |v: f32| {
                (std::f32::consts::PI * (v - petiole) / (1. - petiole))
                    .sin()
                    .max(0.)
                    .sqrt()
            };
            for sign in [-1., 1.] {
                let edge = side * sign;
                if !divided {
                    // A continuous folded blade. The basal juvenile leaves
                    // retain this form as later, pinnate leaves appear.
                    let section = |v: f32, k: usize| {
                        let t = k as f32 / 4.;
                        point(v) + (edge * t + V::Y * (k % 2) as f32 * 0.08) * width * envelope(v)
                    };
                    for k in 0..4 {
                        m.quad(
                            section(u, k),
                            section(u + segment, k),
                            section(u + segment, k + 1),
                            section(u, k + 1),
                            shade(color, 0.91 + (k % 2) as f32 * 0.16),
                        );
                    }
                } else {
                    let span = width * (envelope(u) * 0.92 + 0.08);
                    let d = (edge + forward * 0.57 + V::Y * (0.31 - t * 0.54)) * span;
                    let root = a.lerp(b, 0.44);
                    let tip = root + d + (b - a) * 0.63;
                    let ridge = root.lerp(tip, 0.48) + V::Y * span * 0.086;
                    let w = (b - a) * 0.34;
                    for face in [-1., 1.] {
                        let edge = ridge + w * face - V::Y * span * 0.053;
                        let tint = shade(color, 1. + face * 0.12);
                        m.quad(root + w * face * 0.48, root, ridge, edge, tint);
                        m.tri(edge, ridge, tip, tint);
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::{Catalog, Group, Season, Species};

    fn tree(s: &Species, year: f32) -> Tree<'_> {
        let (h, d) = s.size(year);
        Tree {
            s: Seasonal::new(s, Season::Spring, year),
            year,
            seed: 87,
            h,
            r: d * 0.5,
            phase: 0.11,
            trunk: h * 0.016,
            leafiness: 0.,
            bloom: None,
        }
    }

    #[test]
    fn growth_retains_the_existing_nodes_and_adds_new_axes() {
        let catalog = Catalog::embedded();
        for s in &catalog.plants {
            if s.group != Group::Tree || matches!(s.form, Form::Whorled | Form::Palm) {
                continue;
            }
            let mut young = tree(s, 2.);
            let mut old = tree(s, 4.);
            let leaders = |t: &Tree| [t.leader(0), t.leader(1), t.leader(2)];
            let branches = |t: &Tree| t.branches(&leaders(t)).collect::<Vec<_>>();
            let early = branches(&young);
            let late = branches(&old);
            assert!(late.iter().any(|b| b.born > 2.), "{}", s.id);
            for b in early {
                if 4. - b.born >= b.life {
                    continue;
                }
                let same = late.iter().find(|c| c.seed == b.seed).unwrap();
                assert_eq!(b.base, same.base);
                assert_eq!(b.born, same.born);
                assert_eq!(
                    young.extension(b, b.born + 1.),
                    old.extension(*same, b.born + 1.)
                );
                assert_eq!(young.leader(0).at(2.), old.leader(0).at(2.));
            }
            young.year = 0.;
            old.year = 10.;
            assert!(branches(&young).iter().all(|b| b.born < 0.));
            assert!(branches(&old).iter().all(|b| b.born >= 0.));
        }
    }

    #[test]
    fn species_traits_change_silhouettes_without_editing_size_or_identity() {
        let c = Catalog::embedded();
        let draw = |s: &Species, wood| {
            let mut m = Mesh::default();
            m.close = true;
            crate::models::display(&mut m, s, 8., 87, wood);
            m.vertices
        };
        for id in ["peumo", "boldo", "lenga", "roble"] {
            let s = c.get(id).unwrap();
            let mut edited = s.clone();
            edited.leaf_margin = crate::catalog::LeafMargin::Standard;
            assert!(
                draw(s, false) != draw(&edited, false),
                "{id} needs a distinctive margin"
            );
            assert!(
                draw(s, true) == draw(&edited, true),
                "{id} leaf setting changed wood"
            );
        }
        let s = c.get("arrayan").unwrap();
        let mut edited = s.clone();
        edited.growth.basal_splay = None;
        edited.growth.leader_wave = None;
        assert_ne!(
            tree(s, 8.).leader(1).at(2.5),
            tree(&edited, 8.).leader(1).at(2.5)
        );
        assert_eq!(s.size(8.), edited.size(8.));
        assert!(draw(s, true) != draw(&edited, true));
    }

    #[test]
    fn species_parameters_control_branching_independently_of_size() {
        let catalog = Catalog::embedded();
        let mut s = catalog.get("boldo").unwrap().clone();
        let count = |s: &Species| {
            let t = tree(s, 3.);
            t.branches(&[t.leader(0)]).count()
        };
        assert_eq!(count(&s), 8);
        let size = s.size(3.);
        s.growth.branches_per_year = Some(3.);
        assert!(count(&s) > 8);
        s.growth.bud_delay_years = Some(2.);
        assert!(count(&s) < 8);
        assert_eq!(size, s.size(3.));
    }

    #[test]
    fn araucaria_adds_separate_tiers_at_historical_heights() {
        let catalog = Catalog::embedded();
        let mut s = catalog.get("araucaria").unwrap().clone();
        assert_eq!(s.tier_count(0.), 1);
        assert_eq!(s.tier_count(10.), 6);
        for i in 1..6 {
            let gap = s.tier_height(i) - s.tier_height(i - 1);
            assert!((gap - 0.351).abs() < 0.02);
        }
        s.growth.whorl_interval_years = Some(2.6);
        assert_eq!(s.tier_count(10.), 5);
    }

    #[test]
    fn palm_keeps_simple_leaves_until_new_divided_fronds_emerge() {
        let catalog = Catalog::embedded();
        let mut s = catalog.get("palma-chilena").unwrap().clone();
        let vertices = |s: &Species, year| {
            let mut m = Mesh::default();
            let (h, d) = s.size(year);
            palm(
                &mut m,
                &Seasonal::new(s, Season::Spring, year),
                h,
                d * 0.5,
                year,
                &mut Random::new(87),
            );
            m.vertices
        };
        let early = vertices(&s, 1.);
        let late = vertices(&s, 5.);
        s.growth.pinnate_year = Some(11);
        assert!(early == vertices(&s, 1.));
        assert!(late != vertices(&s, 5.));
    }

    #[test]
    fn laterals_and_leaf_lifespans_are_independent_controls() {
        let catalog = Catalog::embedded();
        let mut s = catalog.get("arrayan").unwrap().clone();
        let count = |s: &Species, bare: bool| {
            let mut m = Mesh::default();
            m.close = true;
            crate::models::display(&mut m, s, 6., 87, bare);
            m.vertices.len()
        };
        s.growth.shoot.as_mut().unwrap().branch_probability = [0.; 3];
        let without = count(&s, true);
        s.growth.shoot.as_mut().unwrap().branch_probability = [1.; 3];
        let with = count(&s, true);
        assert!(with > without);
        let foliage = count(&s, false);
        s.growth.leaf_life_years = Some(0.9);
        assert_eq!(count(&s, true), with);
        assert!(count(&s, false) < foliage);
    }

    #[test]
    fn long_laterals_follow_the_annual_distal_zone() {
        let catalog = Catalog::embedded();
        let s = catalog.get("coigue").unwrap();
        let tree = tree(s, 5.);
        let leader = tree.leader(0);
        let mut count = [0; 3];
        for b in tree.branches(&[tree.leader(0)]).filter(|b| b.born >= 0.) {
            for (i, total) in count.iter_mut().enumerate() {
                let t = i as f32;
                if b.base.y >= leader.at(t).y && b.base.y < leader.at(t + 1.).y {
                    assert!(b.base.y >= leader.at(t + 0.68).y - 1e-5);
                    *total += 1;
                }
            }
        }
        assert!(count.into_iter().all(|n| (1..=3).contains(&n)));
    }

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
                    &Seasonal::new(s, Season::Spring, 6.),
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
