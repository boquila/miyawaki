use crate::{
    catalog::{Catalog, Season, Species},
    models,
    park::{BENCH, Item, Park},
    terrain,
};
use glam::{Quat, Vec3, vec3};
use std::ops::Range;

// GPU vertices are xyz + sunlit RGB, with all dimensions expressed in metres.
pub type Vertex = [f32; 6];
impl Season {
    pub fn sun(self) -> Vec3 {
        let elevation = match self {
            Self::Spring => 0.93,
            Self::Summer => 1.15,
            Self::Autumn => 0.73,
            Self::Winter => 0.54,
        };
        let (sin, cos) = f32::sin_cos(elevation);
        vec3(-0.824 * cos, sin, 0.567 * cos)
    }
}
#[derive(Default)]
pub struct Mesh {
    pub season: Season,
    pub close: bool,
    pub vertices: Vec<Vertex>,
    rotation: Quat,
}
impl Mesh {
    pub fn new(season: Season) -> Self {
        Self {
            season,
            ..Default::default()
        }
    }
    pub fn tri(&mut self, a: Vec3, b: Vec3, c: Vec3, color: [u8; 3]) {
        let mut n = self.rotation * (b - a).cross(c - a).normalize_or_zero();
        if n.y < 0. {
            n = -n;
        }
        let light = 0.74 + 0.34 * n.dot(self.season.sun()).max(0.) + 0.065 * n.y;
        let [r, g, bv] = color.map(|channel| channel as f32 * light / 255.);
        self.vertices
            .extend([a, b, c].map(|p| [p.x, p.y, p.z, r, g, bv]));
    }
    pub fn quad(&mut self, a: Vec3, b: Vec3, c: Vec3, d: Vec3, color: [u8; 3]) {
        self.tri(a, b, c, color);
        self.tri(c, d, a, color);
    }
    pub fn item(&mut self, item: &Item, cat: &Catalog, year: f32) -> Range<usize> {
        let start = self.vertices.len();
        self.rotation = Quat::from_rotation_y(item.yaw);
        if item.id == BENCH {
            models::bench(self);
        } else if let Some(s) = cat.get(&item.id) {
            models::plant(self, s, year, item.seed);
        }
        for v in &mut self.vertices[start..] {
            let p = self.rotation * position(v) + item.center();
            v[..3].copy_from_slice(&p.to_array());
        }
        self.rotation = Quat::IDENTITY;
        start..self.vertices.len()
    }
}
fn position(v: &Vertex) -> Vec3 {
    vec3(v[0], v[1], v[2])
}

#[derive(Default)]
pub struct Scene {
    pub mesh: Mesh,
    pub site: crate::planting::Site,
    pub sampled: bool,
    pub generated: Vec<crate::planting::Plant>,
    pub scope: crate::landscape::Scope,
    pub shadow_extent: f32,
    pub shadow_center: Vec3,
    pub ground_end: usize,
    pub items: Vec<Range<usize>>,
}
impl Scene {
    pub fn build(
        park: &Park,
        cat: &Catalog,
        year: f32,
        season: Season,
        scope: crate::landscape::Scope,
    ) -> Self {
        let mut mesh = Mesh::new(season);
        terrain::build(&mut mesh, park.path, park.site);
        terrain::litter(&mut mesh, park, cat, year);
        let ground_end = mesh.vertices.len();
        let mut nearest = Vec::new();
        if scope.near {
            for (i, item) in park.items.iter().enumerate() {
                let d = item.center().distance_squared(scope.center);
                if d <= 81. && item.id != BENCH {
                    nearest.push((d, i));
                }
            }
            nearest.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
            let mut budget = crate::landscape::DetailBudget::default();
            nearest.retain(|&(d, i)| {
                cat.get(&park.items[i].id)
                    .is_some_and(|s| budget.take(s.group, d))
            });
        }
        let items = park
            .items
            .iter()
            .enumerate()
            .map(|(i, item)| {
                mesh.close = nearest.iter().any(|&(_, j)| i == j);
                mesh.item(item, cat, year)
            })
            .collect();
        mesh.close = false;
        Self {
            mesh,
            site: park.site,
            sampled: false,
            shadow_extent: 19.,
            shadow_center: Vec3::ZERO,
            scope,
            generated: vec![],
            ground_end,
            items,
        }
    }

    // Only test triangles of objects whose bounds intersect the cursor ray.
    pub fn pick(
        &self,
        park: &Park,
        cat: &Catalog,
        year: f32,
        (o, d): (Vec3, Vec3),
    ) -> Option<usize> {
        let mut hit = None;
        let mut nearest = f32::MAX;
        for (i, range) in self.items.iter().enumerate() {
            let ((h, w), base) = if let Some(item) = park.items.get(i) {
                (item.size(cat, year), item.center())
            } else {
                let plant = self.generated[i - park.items.len()];
                (
                    cat.plants[plant.species].size(year),
                    vec3(plant.at[0], 0., plant.at[1]),
                )
            };
            let center = base + Vec3::Y * h * 0.5;
            if (o - center).cross(d).length_squared() > 0.44 * (w * w + h * h) {
                continue;
            }
            for tri in self.mesh.vertices[range.clone()].as_chunks::<3>().0 {
                let a = position(&tri[0]);
                let b = position(&tri[1]) - a;
                let c = position(&tri[2]) - a;
                let p = d.cross(c);
                let det = b.dot(p);
                if det.abs() < 1e-8 {
                    continue;
                }
                let s = o - a;
                let u = s.dot(p) / det;
                if !(0. ..=1.).contains(&u) {
                    continue;
                }
                let q = s.cross(b);
                let v = d.dot(q) / det;
                if v < 0. || u + v > 1. {
                    continue;
                }
                let dist = c.dot(q) / det;
                if dist > 0. && dist < nearest {
                    nearest = dist;
                    hit = Some(i);
                }
            }
        }
        hit
    }
}

/// Small orthographic render of the real model for the asset library.
pub fn portrait<const N: usize>(
    species: Option<&Species>,
    season: Season,
    year: f32,
    yaw: f32,
) -> egui::ColorImage {
    specimen::<N>(species, season, year, yaw, 87)
}
pub fn specimen<const N: usize>(
    species: Option<&Species>,
    season: Season,
    year: f32,
    yaw: f32,
    seed: u32,
) -> egui::ColorImage {
    let mut m = Mesh::new(season);
    m.close = N > 200;
    if let Some(s) = species {
        models::plant(&mut m, s, year, seed);
    } else {
        models::bench(&mut m);
    }
    let pitch = match species {
        None => 0.44,
        Some(s) if s.group == crate::catalog::Group::Flower => 0.36,
        Some(_) if N > 200 => 0.09,
        _ => 0.19,
    };
    raster::<N>(
        &m,
        Quat::from_rotation_x(pitch) * Quat::from_rotation_y(yaw),
        true,
    )
}

pub fn fruit_view(f: &crate::catalog::Fruit) -> egui::ColorImage {
    let mut m = Mesh::default();
    models::fruit::draw(
        &mut m,
        f,
        Vec3::ZERO,
        if f.shape == crate::catalog::FruitShape::Pod {
            vec3(0.34, -0.98, 0.07)
        } else {
            vec3(0.24, -0.65, 0.86)
        },
        1.,
        true,
    );
    raster::<384>(&m, Quat::IDENTITY, false)
}
pub fn macro_view(s: &Species) -> egui::ColorImage {
    let mut m = Mesh::default();
    models::blossom(&mut m, s);
    raster::<384>(&m, Quat::IDENTITY, false)
}

fn raster<const N: usize>(m: &Mesh, rot: Quat, grounded: bool) -> egui::ColorImage {
    let mut image = egui::ColorImage::filled([N, N], egui::Color32::TRANSPARENT);
    if m.vertices.is_empty() {
        return image;
    }
    let mut depth = vec![f32::NEG_INFINITY; N * N];
    let mut lo = Vec3::splat(f32::MAX);
    let mut hi = -lo;
    let pts: Vec<_> = m
        .vertices
        .iter()
        .map(|v| {
            let p = rot * position(v) * vec3(1., -1., 1.);
            lo = lo.min(p);
            hi = hi.max(p);
            p
        })
        .collect();
    let scale = (N - 6) as f32 / (hi - lo).truncate().max_element();
    let offset = if grounded {
        ((N - 6) as f32 - (hi.y - lo.y) * scale) * 0.46
    } else {
        0.
    };
    for (tri, v) in pts
        .as_chunks::<3>()
        .0
        .iter()
        .zip(m.vertices.iter().step_by(3))
    {
        let [a, b, c] = [tri[0], tri[1], tri[2]].map(|p| {
            (p - (lo + hi) * 0.5) * scale + Vec3::splat(N as f32 * 0.5) + Vec3::Y * offset
        });
        let min = a.min(b).min(c).as_uvec3();
        let max = a.max(b).max(c).as_uvec3();
        let den = (b - a).cross(c - a).z;
        if den.abs() < 1e-6 {
            continue;
        }
        for y in min.y..=max.y {
            for x in min.x..=max.x {
                let p = vec3(x as f32 + 0.5, y as f32 + 0.5, 0.) - a;
                let u = p.cross(c - a).z / den;
                let w = (b - a).cross(p).z / den;
                let z = a.z + (b.z - a.z) * u + (c.z - a.z) * w;
                let idx = y as usize * N + x as usize;
                if u >= 0. && w >= 0. && u + w <= 1. && z > depth[idx] {
                    depth[idx] = z;
                    image.pixels[idx] = egui::Color32::from_rgb(
                        (v[3] * 255.) as u8,
                        (v[4] * 255.) as u8,
                        (v[5] * 255.) as u8,
                    );
                }
            }
        }
    }
    image
}
