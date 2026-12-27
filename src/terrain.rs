use crate::{
    catalog::{Catalog, Habit, Season},
    mesh::Mesh,
    park::{GroundCover, Park, Random},
    planting::Site,
};
use glam::{Vec3, vec3};
use std::ops::Range;

pub mod garden;
pub mod presets;

/// Return the ordered ground layers and the relief geometry that casts shadows.
pub fn build(m: &mut Mesh, park: &Park, walk_detail: bool) -> (Range<usize>, Range<usize>) {
    let site = park.site;
    let (half_w, half_d) = (site.x(), site.z());
    let (turf, blade, tip, gravel) = match m.season {
        Season::Spring => (
            [148, 182, 96],
            [128, 162, 63],
            [172, 196, 95],
            [215, 191, 148],
        ),
        Season::Summer => (
            [175, 182, 103],
            [147, 153, 67],
            [201, 188, 111],
            [218, 192, 146],
        ),
        Season::Autumn => (
            [168, 162, 91],
            [140, 127, 59],
            [186, 163, 76],
            [219, 187, 144],
        ),
        Season::Winter => (
            [133, 164, 119],
            [105, 138, 88],
            [162, 178, 129],
            [194, 179, 156],
        ),
    };
    let (turf, blade, tip) = match park.ground_cover {
        GroundCover::Meadow => (turf, blade, tip),
        GroundCover::Woodland => ([109, 125, 69], [73, 100, 54], [122, 145, 75]),
        GroundCover::Dry => ([193, 149, 102], [163, 120, 83], [198, 168, 129]),
    };
    let corners = [
        vec3(-half_w, 0., half_d),
        vec3(half_w, 0., half_d),
        vec3(half_w, 0., -half_d),
        vec3(-half_w, 0., -half_d),
    ];
    m.quad(corners[0], corners[1], corners[2], corners[3], turf);
    if walk_detail {
        surroundings(m, corners, park.ground_cover, turf);
    }
    let mut random = Random(565);
    for i in 0..4 {
        let a = corners[i];
        let b = corners[(i + 1) % 4];
        let point = |t: f32, y: f32| a.lerp(b, t) - Vec3::Y * y;
        let mut last = 0.18;
        for j in 1..=48 {
            let l = (j - 1) as f32 / 48.;
            let r = j as f32 / 48.;
            let h = random.range(0.12, 0.22);
            m.quad(
                point(l, 0.),
                point(r, 0.),
                point(r, h),
                point(l, last),
                blade,
            );
            m.quad(
                point(l, last),
                point(r, h),
                point(r, 0.64),
                point(l, 0.64),
                [154, 118, 84],
            );
            m.quad(
                point(l, 0.64),
                point(r, 0.64),
                point(r, 0.86),
                point(l, 0.86),
                [115, 91, 72],
            );
            last = h;
        }
    }
    let layout = garden::Layout::new(&park.surfaces);
    let ordered_ground = layout.draw(m, site, gravel);
    let detail = m.vertices.len();
    // Speckled gravel and tiny turf blades give scale at eye level.
    for _ in 0..3900 {
        let x = random.range(-half_w + 0.08, half_w - 0.08);
        let z = random.range(-half_d + 0.08, half_d - 0.08);
        let center = vec3(x, 0., z);
        let surface = layout.material(x, z);
        if surface == Some(garden::Kind::Gravel) {
            let r = random.range(0.012, 0.05);
            let p = center + Vec3::Y * 0.017;
            m.tri(
                p + Vec3::X * r,
                p - Vec3::X * r,
                p + Vec3::Z * r,
                if x.sin() > 0. {
                    [193, 168, 127]
                } else {
                    [232, 211, 175]
                },
            );
        } else if surface.is_none() && park.ground_cover == GroundCover::Dry {
            // Group small stones into broken shelves. Larger facets cast
            // real shadows alongside the finer grain supplied by the shader.
            let shelf = (x * 0.81 + z * 1.47).sin() + (x * 2.26 - z * 0.7).sin();
            let width = random.range(0.02, 0.11) * (shelf + 0.52).max(0.);
            if width < 0.026
                || layout.blocked(x, z, width)
                || x.abs() + width > half_w
                || z.abs() + width > half_d
            {
                continue;
            }
            let shade = random.range(0.68, 1.03);
            let color = tip.map(|c| (c as f32 * shade) as u8);
            let angle = random.range(0., std::f32::consts::TAU);
            let along = vec3(angle.sin(), 0., angle.cos()) * width;
            let across = along.cross(Vec3::Y) * random.range(0.42, 0.86);
            let peak = center
                + along * random.range(-0.4, 0.4)
                + Vec3::Y * width * random.range(0.4, 0.92);
            let points = [along, across, -along, -across];
            for i in 0..4 {
                m.tri(
                    center + points[i],
                    center + points[(i + 1) % 4],
                    peak,
                    color,
                );
            }
        } else if surface.is_none() && !walk_detail {
            let mut h = random.range(0.035, 0.145);
            if park.ground_cover == GroundCover::Woodland {
                h *= 0.69;
            }
            let color = if h > 0.09 { blade } else { tip };
            let angle = random.range(0., std::f32::consts::TAU);
            let side = vec3(angle.sin(), 0., angle.cos());
            for i in -1..=1 {
                let v = (0.6 * i as f32 * side
                    + Vec3::Y * random.range(0.65, 1.15)
                    + side.cross(Vec3::Y) * random.range(-0.5, 0.5))
                    * h;
                m.tri(
                    center - side * 0.012,
                    center + side * 0.012,
                    center + v,
                    color,
                );
            }
        }
    }
    let casters = if park.ground_cover == GroundCover::Dry {
        detail..m.vertices.len()
    } else {
        0..0
    };
    (ordered_ground, casters)
}

// In Walk, carry the ground past the site edge into a few low folds below
// the distant ridge. Rings meet at the corners, stay fixed in world space
// and leave the whole editable rectangle flat. No effect on the plan or picks.
fn surroundings(m: &mut Mesh, corners: [Vec3; 4], cover: GroundCover, turf: [u8; 3]) {
    let relief = match cover {
        GroundCover::Meadow => 0.63,
        GroundCover::Woodland => 0.9,
        GroundCover::Dry => 1.24,
    };
    const STEPS: usize = 64;
    for i in 0..4 {
        let a = corners[i];
        let b = corners[(i + 1) % 4];
        let row = |d: f32| -> [Vec3; STEPS + 1] {
            let start = a + a.signum().with_y(0.) * d;
            let end = b + b.signum().with_y(0.) * d;
            std::array::from_fn(|j| {
                let p = start.lerp(end, j as f32 / STEPS as f32);
                let swell = (p.x * 0.127 + p.z * 0.042).sin()
                    + 0.69 * (p.z * 0.183 - p.x * 0.092).cos()
                    + 0.38 * (p.z * 0.28 + p.x * 0.37).sin();
                let rise = (d - 4.).max(0.) * (0.014 + 0.014 * swell);
                p.with_y(relief * rise)
            })
        };
        let mut inner = row(0.);
        for d in [4., 9., 15., 22., 30., 41., 54., 70., 93., 130., 180.] {
            let outer = row(d);
            for j in 0..STEPS {
                m.quad(inner[j], outer[j], outer[j + 1], inner[j + 1], turf);
            }
            inner = outer;
        }
    }
}

/// One world-anchored tuft per jittered cell. The GPU fans the tuft into
/// blades. Keep a margin beyond the 12 m fade for walking between snapshots.
/// The anchors survive growth updates and never enter the planting inventory.
pub(crate) fn grass(park: &Park, eye: Vec3) -> Vec<[f32; 4]> {
    if park.ground_cover == GroundCover::Dry {
        return Vec::new();
    }
    let layout = garden::Layout::new(&park.surfaces);
    const RADIUS: f32 = 15.;
    const CELL: f32 = 0.17;
    let rows = |origin: f32, edge: f32| {
        ((origin - RADIUS).max(-edge) / CELL).floor() as i32
            ..((origin + RADIUS).min(edge) / CELL).ceil() as i32
    };
    let mut anchors = Vec::with_capacity(24576);
    for iz in rows(eye.z, park.site.z()) {
        for ix in rows(eye.x, park.site.x()) {
            // Seed by cell, never by iteration order or the current camera.
            let seed = (ix as u32).wrapping_mul(0x9e3779b9) ^ (iz as u32).wrapping_mul(0x85ebca6b);
            let mut rng = Random(seed ^ (seed >> 16));
            let x = (ix as f32 + rng.range(0., 1.)) * CELL;
            let z = (iz as f32 + rng.range(0., 1.)) * CELL;
            if (x - eye.x).powi(2) + (z - eye.z).powi(2) > RADIUS * RADIUS
                || x.abs() > park.site.x() - 0.09
                || z.abs() > park.site.z() - 0.09
                || layout.blocked(x, z, 0.085)
            {
                continue;
            }
            // Soft swathes of longer grass break up the scattering without
            // baking color, season or simulated age into the instance buffer.
            let patch = (x * 1.71 + z * 0.67).sin() * (z * 2.45 - x * 0.83).sin();
            let height = rng.range(0.055, 0.145) * (1. + 0.42 * patch);
            let seed = rng.range(0., 1.);
            let height = if park.ground_cover == GroundCover::Woodland {
                if seed + 0.4 * patch < 0.26 {
                    continue;
                }
                height * 0.69
            } else {
                height
            };
            anchors.push([x, height, z, seed]);
        }
    }
    anchors
}

#[test]
fn walk_turf_is_bounded_stable_and_clear_of_paths_and_water() {
    let park: crate::park::Design =
        serde_json::from_str(include_str!("../data/scenarios/lagoon.json")).unwrap();
    let layout = garden::Layout::new(&park.park.surfaces);
    let here = grass(&park.park, Vec3::ZERO);
    let next = grass(&park.park, vec3(2.4, 0., -0.5));
    assert!(here.len() > 1000 && here.len() < 26_000);
    for [x, h, z, seed] in &here {
        assert!(park.park.site.contains([*x, *z]));
        assert!(!layout.blocked(*x, *z, 0.085));
        assert!(*h > 0. && *h < 0.21 && (0.0..=1.0).contains(seed));
    }
    // Both snapshots cover the whole visible disk of the first viewpoint.
    let visible = |v: &&[f32; 4]| v[0].hypot(v[2]) < 12.;
    assert!(here.iter().filter(visible).eq(next.iter().filter(visible)));
}

/// Scatter fallen leaves only around trees and shrubs that actually shed.
pub fn litter(m: &mut Mesh, park: &Park, cat: &Catalog, year: f32) {
    if !matches!(m.season, Season::Autumn | Season::Winter) {
        return;
    }
    let winter = m.season == Season::Winter;
    for item in &park.items {
        let Some(s) = cat.get(&item.id) else { continue };
        if !matches!(s.habit, Habit::Deciduous | Habit::SemiDeciduous)
            || s.retention(Season::Winter) > 0.75
        {
            continue;
        }
        let mut rng = Random(item.seed);
        let diameter = s.size(year).1;
        let base = if winter {
            [138, 95, 60]
        } else {
            s.autumn.unwrap_or([203, 96, 39])
        };
        let count = (diameter * diameter * if winter { 10. } else { 22. }) as usize;
        for _ in 0..count.min(800) {
            let dir = |a: f32| vec3(a.cos(), 0., a.sin());
            let pos = item.center()
                + dir(rng.range(0., 6.29)) * rng.range(0.06, 0.87) * diameter
                + Vec3::Y * rng.range(0.018, 0.028);
            if pos.x.abs() > park.site.x() - 0.1 || pos.z.abs() > park.site.z() - 0.1 {
                continue;
            }
            let along = dir(rng.range(0., 6.29)) * rng.range(0.03, 0.082);
            let across = along.cross(Vec3::Y) * 0.55;
            let gain = rng.range(0.67, 1.24);
            let color = base.map(|v| (v as f32 * gain) as u8);
            m.tri(pos - along, pos + across, pos + along, color);
            m.tri(
                pos - along,
                pos + along,
                pos - across + Vec3::Y * 0.012,
                color,
            );
        }
    }
}
