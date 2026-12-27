//! Botanical geometry shared by non-tree strata. Nodes, leaf arrangements and
//! pedicels are independent controls, following PlantStudio's organ model.
//! https://kurtz-fernhout.com/PlantStudio/help/plantstudioInflorescence_parameters.html
pub(super) mod cacti;
pub(super) mod corm;
pub(super) mod ferns;
mod herbs;
mod macro_view;
mod rosette;
pub use macro_view::blossom;
mod shrubs;

use super::Seasonal;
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

/// Every potential shoot has a permanent position in this sequence. A young
/// plant and an older one receive identical random values for shared shoots,
/// even if one of them has no leaves or flowers.
struct Cohorts {
    year: f32,
    seed: u32,
}

impl Cohorts {
    fn new(year: f32, random: &mut Random) -> Self {
        Self {
            year,
            seed: random.range(1., u32::MAX as f32) as u32,
        }
    }

    fn random(&self, slot: usize) -> Random {
        Random::new(self.seed ^ (slot as u32).wrapping_mul(0x9E37_79B9))
    }

    /// Nursery stock already carries its first few shoots. Subsequent
    /// cohorts occupy staggered windows, with jitter fixed at planting.
    fn born(&self, slot: usize, initial: usize, total: usize, span: f32) -> f32 {
        let mut random = self.random(slot + 256);
        if slot < initial {
            random.range(-3.5, -2.5)
        } else {
            let t = (slot - initial) as f32 + random.range(0.13, 0.63);
            span * t / (total - initial) as f32
        }
    }

    fn extension(&self, birth: f32, duration: f32) -> f32 {
        let t = ((self.year - birth) / duration).clamp(0., 1.);
        t * t * (3. - 2. * t)
    }
}

fn tepal_width(s: &Species, index: u8) -> f32 {
    if index % 2 == 1 {
        0.69
    } else if s.tepal_spot.is_some() {
        1.27
    } else {
        1.
    }
}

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

#[allow(clippy::too_many_arguments)]
pub(super) fn grass(
    m: &mut Mesh,
    s: &Seasonal<'_>,
    h: f32,
    r: f32,
    year: f32,
    rng: &mut Random,
    leafiness: f32,
    bloom: Option<Color>,
) {
    let phase = rng.range(0., TAU);
    let cohorts = Cohorts::new(year, rng);
    let rush = s.inflorescence == Head::Rush;
    let plume = s.inflorescence == Head::Plume;
    let awned = s.inflorescence == Head::Awned;
    let panicle = s.inflorescence == Head::Panicle;
    let y = UP * h * (0.35 + leafiness * 0.65);
    let count = (64. * s.crown_density).clamp(12., 114.) as usize;
    for i in 0..count {
        let birth = cohorts.born(i, count / 3, count, 8.6);
        let extension = cohorts.extension(birth, 1.25);
        let mut rng = cohorts.random(i);
        if extension < 0.01 || (i > 3 && rng.range(0., 1.) > leafiness) {
            continue;
        }
        let dir = radial(phase + i as f32 * GOLDEN_ANGLE + rng.range(-0.15, 0.15));
        let t = if i == 0 { 0. } else { rng.range(0.02, 1.) };
        let reach = dir * (r * (1. - 0.92 * t));
        let y = y * extension;
        let color = shade(s.foliage, rng.range(0.75, 1.2));
        if rush {
            let foot = reach * 0.52;
            let tip =
                foot.lerp(reach, extension * extension) + y * (rng.range(0.46, 0.7) + t * 0.26);
            let w = r * 0.021 * s.leaf_scale * extension.sqrt();
            limb(m, foot, tip, w, w * 0.25, 3, color);
        } else {
            let foot = reach * 0.12;
            let reach = foot.lerp(reach, extension * extension);
            let crest = foot.lerp(reach, 0.41) + y * (rng.range(0.27, 0.46) + t * 0.15);
            let drop = if plume {
                0.06
            } else if awned {
                0.12
            } else {
                0.24
            };
            let tip = reach + y * (rng.range(drop, drop + 0.15) + t * 0.46);
            let width = UP.cross(dir)
                * r
                * s.leaf_scale
                * extension.sqrt()
                * if plume { 0.066 } else { 0.044 };
            if plume || awned || m.close {
                // Arching blades with a gradually tapering, pendulous end.
                let control = crest * 2. - (foot + tip) * 0.5 + width * rng.range(-0.88, 0.88);
                let mut a = foot - width * 0.52;
                let mut b = foot + width * 0.52;
                let steps = if m.close { 10 } else { 4 };
                for j in 1..=steps {
                    let u = j as f32 / steps as f32;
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
        let birth = cohorts.born(i, 2, heads, 8.7);
        let extension = cohorts.extension(birth, 1.7);
        if extension < 0.01 {
            continue;
        }
        let mut rng = cohorts.random(i + 128);
        let y = y * extension;
        let t = i as f32 / heads as f32;
        let dir = radial(phase + GOLDEN_ANGLE * i as f32 + rng.range(-0.18, 0.18));
        let foot = dir * r * 0.12;
        let r = r * extension;
        let tip =
            foot + y * (1. - rng.range(0.20, 0.33) * t) + dir * r * (0.04 + 0.64 * t * extension);
        let length = if plume {
            0.31
        } else if awned {
            0.25
        } else if panicle {
            0.21
        } else {
            0.16
        };
        let base = if rush {
            foot.lerp(tip, 0.85)
        } else {
            tip - y * length - dir * r * 0.12
        };
        let stem = if rush { tip } else { base };
        limb(m, foot, stem, r * 0.015, r * 0.008, 3, s.foliage);
        let Some(c) = bloom.filter(|_| extension > 0.7) else {
            continue;
        };
        let w = r * s.flower_scale;
        if rush {
            // A lateral cluster on the upright, uninterrupted rush culm.
            for j in 0..s.flowers_per_cluster.unwrap_or(3).clamp(2, 5) {
                let d = radial(phase + j as f32 * 1.2);
                let end = base + d * w * 0.1 + y * (0.059 + j as f32 * 0.01);
                bud(m, base, end, w * 0.041, c);
            }
        } else if panicle {
            // Open, lance-shaped panicle with solitary, stalked spikelets.
            limb(m, base, tip, w * 0.008, w * 0.002, 3, c);
            let n = s.flowers_per_cluster.unwrap_or(7).clamp(2, 14);
            for j in 0..n {
                let u = j as f32 / (n - 1) as f32;
                let d = radial(phase + j as f32 * GOLDEN_ANGLE);
                let spread = d * w * (0.12 + 0.26 * u) * (1. - u);
                let root = base.lerp(tip, u * 0.64);
                let joint = base.lerp(tip, 0.22 + u * 0.66) + spread;
                let end = base.lerp(tip, 0.34 + u * 0.66) + spread * 1.12;
                let edge = UP.cross(d) * w * 0.005;
                m.quad(
                    root - edge,
                    root + edge,
                    joint + edge,
                    joint - edge,
                    s.foliage,
                );
                bud(m, joint, end, w * 0.016, c);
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
    fn fern_fiddleheads_and_divisions_are_independent_of_flowering() {
        use crate::catalog::{Frond, Season};
        let catalog = Catalog::embedded();
        let mut s = catalog.get("ampe").unwrap().clone();
        let render = |s: &Species, season| {
            let mut m = Mesh::new(season);
            m.close = true;
            crate::models::plant(&mut m, s, 5., 35);
            m.vertices
        };
        let spring = render(&s, Season::Spring);
        let summer = render(&s, Season::Summer);
        assert!(spring.len() > summer.len());
        // The extra spring curl leaves all mature fronds in place.
        assert!(spring.iter().zip(&summer).all(|(a, b)| a[..3] == b[..3]));
        s.frond = Frond::Pinnate;
        assert!(render(&s, Season::Spring).len() < spring.len());
        s.frond = Frond::Maidenhair;
        let fans = render(&s, Season::Spring);
        s.division_pairs = Some(6);
        assert!(render(&s, Season::Spring).len() < fans.len());
    }

    #[test]
    fn cactus_ribs_and_spines_are_rigid_at_each_distance() {
        use crate::{catalog::Season, mesh::Material};
        let catalog = Catalog::embedded();
        let mut s = catalog.get("quisco").unwrap().clone();
        let render = |s: &Species, detail| {
            let mut m = Mesh::new(Season::Spring);
            m.material = Material::Plant;
            m.close = true;
            let plant = Seasonal::new(s, m.season, 10.);
            cacti::draw(&mut m, &plant, Vec3::ZERO, 10., 35, detail);
            assert!(matches!(m.material, Material::Plant));
            assert!(m.vertices.iter().all(|v| v[3].is_sign_positive()));
            m.vertices.len()
        };
        use cacti::Detail::*;
        let normal = render(&s, Full);
        let middle = render(&s, Middle);
        let far = render(&s, Far);
        assert!(normal > middle && middle > far);
        s.thorn_count = 0;
        let bare = render(&s, Full);
        assert!(bare < normal);
        s.ribs = Some(8);
        assert!(render(&s, Full) < bare);
        assert_eq!(render(&s, Middle), middle);
        assert_eq!(render(&s, Far), far);
    }

    #[test]
    fn shoots_develop_with_fixed_sizes_and_without_flowers() {
        use crate::catalog::Form;
        let catalog = Catalog::embedded();
        for s in &catalog.plants {
            let draw = match s.form {
                Form::Shrub => shrub,
                Form::Grass => grass,
                Form::Flower => flower,
                _ => continue,
            };
            let mut s = s.clone();
            s.fruit = None;
            let mut previous = 0;
            let mut changes = 0;
            let mut m = Mesh::default();
            for step in 0..=20 {
                m.vertices.clear();
                draw(
                    &mut m,
                    &Seasonal::new(&s, crate::catalog::Season::Spring, step as f32 * 0.5),
                    1.,
                    0.4,
                    step as f32 * 0.5,
                    &mut Random::new(73),
                    1.,
                    None,
                );
                let count = m.vertices.len();
                assert!(count >= previous, "{} at step {step}", s.id);
                if count > previous {
                    changes += 1;
                }
                previous = count;
            }
            assert!(changes >= 4, "{} changed size only {changes} times", s.id);
        }
    }

    #[test]
    fn shrub_blade_width_affects_close_geometry() {
        let catalog = Catalog::embedded();
        let mut s = catalog.get("murtilla").unwrap().clone();
        let render = |s: &crate::catalog::Species| {
            let mut mesh = Mesh::new(crate::catalog::Season::Summer);
            mesh.close = true;
            crate::models::plant(&mut mesh, s, 5., 87);
            mesh.vertices
        };
        s.growth.leaf_length_cm = Some(3.);
        s.growth.leaf_width_cm = Some(1.);
        let narrow = render(&s);
        s.growth.leaf_width_cm = Some(2.);
        let broad = render(&s);
        assert_eq!(narrow.len(), broad.len());
        assert!(narrow != broad);
    }

    #[test]
    fn shrub_shoots_keep_their_wood_in_every_season() {
        use crate::catalog::Season;
        let catalog = Catalog::embedded();
        let s = catalog.get("zarzaparrilla").unwrap();
        let render = |season, seed| {
            let mut mesh = Mesh::new(season);
            crate::models::plant(&mut mesh, s, 5.75, seed);
            mesh.vertices
                .into_iter()
                .map(|[x, y, z, _]| [x, y, z])
                .collect::<Vec<_>>()
        };
        let bare = render(Season::Winter, 87);
        assert!(bare != render(Season::Winter, 99));
        for season in Season::ALL {
            let specimen = render(season, 87);
            // Leaf and flower triangles can be interleaved with wood. All
            // the bare branch coordinates must still occur in the same order.
            let mut points = specimen.iter();
            assert!(bare.iter().all(|p| points.any(|q| q == p)), "{season:?}");
        }
    }

    #[test]
    fn earlier_shoots_survive_the_arrival_of_later_cohorts() {
        let catalog = Catalog::embedded();
        for id in ["coiron", "amancay", "chagual", "murtilla"] {
            let s = catalog.get(id).unwrap();
            let draw = match s.form {
                crate::catalog::Form::Shrub => shrub,
                crate::catalog::Form::Grass => grass,
                _ => flower,
            };
            let render = |year| {
                let mut m = Mesh::default();
                draw(
                    &mut m,
                    &Seasonal::new(s, crate::catalog::Season::Spring, year),
                    1.,
                    0.4,
                    year,
                    &mut Random::new(73),
                    1.,
                    None,
                );
                m.vertices
            };
            let middle = render(4.);
            let late = render(10.);
            assert!(middle.len() < late.len(), "{id}");
            assert!(middle[..12] == late[..12], "{id} first shoot moved");
            assert!(middle == render(4.), "{id} changed after scrubbing");
        }
    }

    #[test]
    fn shrub_berries_respect_age_and_season() {
        use crate::catalog::Season;
        let catalog = Catalog::embedded();
        let shrub = catalog.get("michay").unwrap();
        let mut bare = shrub.clone();
        bare.fruit = None;
        let vertices = |s: &Species, year, season| {
            let mut mesh = Mesh::new(season);
            crate::models::plant(&mut mesh, s, year, 87);
            mesh.vertices
        };
        for (year, season, fruiting) in [
            (0., Season::Summer, false),
            (6., Season::Summer, true),
            (6., Season::Winter, false),
        ] {
            assert_eq!(
                vertices(shrub, year, season) != vertices(&bare, year, season),
                fruiting
            );
        }
    }

    #[test]
    fn lily_tepal_controls_change_both_detail_views() {
        let catalog = Catalog::embedded();
        let lily = catalog.get("lirio-del-campo").unwrap();
        for study in [false, true] {
            let render = |s: &Species| {
                let mut mesh = Mesh::new(s.bloom[0]);
                mesh.close = true;
                if study {
                    blossom(&mut mesh, s);
                } else {
                    crate::models::plant(&mut mesh, s, 6., 87);
                }
                mesh.vertices
            };
            let original = render(lily);
            let mut edited = lily.clone();
            edited.tepal_spot = None;
            assert!(render(&edited).len() < original.len());
            edited = lily.clone();
            edited.lower_tepal_marks = Some(0);
            assert!(render(&edited).len() < original.len());
            edited = lily.clone();
            edited.anther = Some(POLLEN);
            assert!(render(&edited) != original);
        }
    }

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
            grass(
                &mut mesh,
                &Seasonal::new(s, crate::catalog::Season::Spring, 6.),
                1.,
                0.4,
                6.,
                &mut Random::new(17),
                1.,
                bloom,
            );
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
    fn coiron_has_stalked_spikelets_only_in_summer() {
        use crate::catalog::Season;
        let catalog = Catalog::embedded();
        let mut s = catalog.get("coiron").unwrap().clone();
        assert_eq!(s.inflorescence, Head::Panicle);
        let render = |s: &Species, season| {
            let mut mesh = Mesh::new(season);
            crate::models::plant(&mut mesh, s, 8., 87);
            mesh.vertices
        };
        let summer = render(&s, Season::Summer);
        let winter = render(&s, Season::Winter);
        s.flowers_per_cluster = Some(2);
        assert!(summer.len() > render(&s, Season::Summer).len());
        assert!(winter == render(&s, Season::Winter));
        s.inflorescence = Head::Spike;
        assert!(summer != render(&s, Season::Summer));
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
