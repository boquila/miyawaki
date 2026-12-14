use crate::{
    catalog::{Catalog, Habit, Season},
    mesh::Mesh,
    park::{Park, Random},
    planting::Site,
};
use glam::{Vec3, vec3};

pub mod garden;
pub mod presets;

pub fn build(m: &mut Mesh, park: &Park) {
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
    let corners = [
        vec3(-half_w, 0., half_d),
        vec3(half_w, 0., half_d),
        vec3(half_w, 0., -half_d),
        vec3(-half_w, 0., -half_d),
    ];
    m.quad(corners[0], corners[1], corners[2], corners[3], turf);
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
    layout.draw(m, site, gravel);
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
        } else if surface.is_none() {
            let h = random.range(0.035, 0.145);
            let color = if h > 0.09 { blade } else { tip };
            for i in -1..=1 {
                let v = vec3(0.6 * i as f32, 1., random.range(-0.5, 0.5)) * h;
                m.tri(
                    center - Vec3::X * 0.024,
                    center + Vec3::X * 0.024,
                    center + v,
                    color,
                );
            }
        }
    }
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
