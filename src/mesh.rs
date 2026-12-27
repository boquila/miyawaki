use crate::{
    catalog::{Catalog, Season, Species},
    models,
    park::{BENCH, Item, Park},
    terrain,
};
use glam::{Quat, Vec3, Vec3A, vec3};
use rayon::prelude::*;
use std::ops::Range;

// XYZ remain unquantized for picking. The last word carries GL's RGB10_A2
// layout, with headroom for the water material above 1.0. The sign bit tags
// vegetation. Bit 30 stays zero, keeping the bit carrier a finite float.
pub type Vertex = [f32; 4];
const COLOR_SCALE: f32 = 1023. / 1.25;
// The low red bit distinguishes solid objects from leaf masses in the
// simplified crowns. Nine bits still recover every source red byte exactly.
#[derive(Default, Clone, Copy)]
#[repr(u32)]
pub(crate) enum Material {
    #[default]
    Rigid = 0,
    Plant = 1 << 31,
    Crown = (1 << 31) | 1,
}

/// Artistic presets. The seasonal elevation also sets the portrait lighting.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub enum Daylight {
    Morning,
    #[default]
    Day,
    Golden,
}

impl Daylight {
    pub fn sun(self, season: Season) -> Vec3 {
        let high = season.elevation();
        let (azimuth, elevation): (f32, f32) = match self {
            Self::Morning => (1.04, 0.45 * high),
            Self::Day => (-0.34, high),
            Self::Golden => (-1.04, 0.28 * high),
        };
        // North is -Z. The low sun skims the mountains from opposite sides.
        let horizontal = vec3(azimuth.sin(), 0., -azimuth.cos());
        horizontal * elevation.cos() + Vec3::Y * elevation.sin()
    }

    pub fn warmth(self) -> f32 {
        match self {
            Self::Morning => 0.38,
            Self::Day => 0.,
            Self::Golden => 1.,
        }
    }
}

fn rgb(v: &Vertex) -> [u8; 3] {
    let packed = v[3].to_bits();
    [0, 10, 20]
        .map(|shift| (((packed >> shift) & 1023) as f32 * (255. / COLOR_SCALE)).round() as u8)
}
impl Season {
    fn elevation(self) -> f32 {
        match self {
            Self::Spring => 0.93,
            Self::Summer => 1.15,
            Self::Autumn => 0.73,
            Self::Winter => 0.54,
        }
    }
}
#[derive(Default)]
pub struct Mesh {
    pub season: Season,
    pub close: bool,
    pub(crate) woodland: bool,
    pub vertices: Vec<Vertex>,
    rotation: Quat,
    pub(crate) material: Material,
}
impl Mesh {
    pub fn new(season: Season) -> Self {
        Self {
            season,
            ..Default::default()
        }
    }
    pub fn tri(&mut self, a: Vec3, b: Vec3, c: Vec3, color: [u8; 3]) {
        // Keep unlit colors. The park shader derives its normal after placement
        // and crown compression, while portraits shade only in raster().
        let [r, g, bv] = color.map(|channel| (channel as f32 * (COLOR_SCALE / 255.) + 0.5) as u32);
        let packed = f32::from_bits((r & !1) | (g << 10) | (bv << 20) | self.material as u32);
        self.vertices
            .extend([a, b, c].map(|p| [p.x, p.y, p.z, packed]));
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
            self.material = Material::Plant;
            models::plant(self, s, year, item.seed);
            self.material = Material::Rigid;
        }
        self.place(start, item.center());
        start..self.vertices.len()
    }

    fn people(&mut self, at: Vec3, yaw: f32) {
        use models::people::{ADULT, CHILD, figure};
        for (height, offset, child) in [(ADULT, -0.34, false), (CHILD, 0.34, true)] {
            let start = self.vertices.len();
            self.rotation = Quat::from_rotation_y(yaw);
            figure(self, child);
            for v in &mut self.vertices[start..] {
                v[0] = v[0] * height + offset;
                v[1] *= height;
                v[2] = v[2] * height + if child { 0.27 } else { 0. };
            }
            self.place(start, at);
        }
    }

    pub(crate) fn generated(&mut self, plant: crate::planting::Plant, cat: &Catalog, year: f32) {
        let start = self.vertices.len();
        self.rotation = Quat::from_rotation_y(plant.yaw());
        self.material = Material::Plant;
        models::plant(self, &cat.plants[plant.species], year, plant.seed);
        self.material = Material::Rigid;
        self.place(start, vec3(plant.at[0], 0., plant.at[1]));
    }

    fn place(&mut self, start: usize, center: Vec3) {
        for v in &mut self.vertices[start..] {
            let p = self.rotation * Vec3A::from_slice(v) + Vec3A::from(center);
            v[..3].copy_from_slice(&p.to_array());
        }
        self.rotation = Quat::IDENTITY;
    }
}
fn position(v: &Vertex) -> Vec3 {
    vec3(v[0], v[1], v[2])
}

#[derive(Default)]
pub(crate) struct Scratch {
    pub vertices: Vec<Vertex>,
    manual: Vec<Vec<Vertex>>,
    pub near: Vec<Vec<Vertex>>,
    pub far: Vec<Vec<Vertex>>,
}

#[derive(Default)]
pub struct Scene {
    pub mesh: Mesh,
    pub(crate) grass: std::sync::Arc<Vec<[f32; 4]>>,
    pub(crate) crowns: std::sync::Arc<crate::crowns::Frame>,
    pub site: crate::planting::Site,
    pub ground_cover: crate::park::GroundCover,
    pub sampled: bool,
    pub generated: std::sync::Arc<Vec<crate::planting::Plant>>,
    pub scope: crate::landscape::Scope,
    pub shadow_extent: f32,
    pub shadow_center: Vec3,
    pub ground_end: usize,
    pub(crate) ground_casters: Range<usize>,
    pub(crate) walk: crate::landscape::walk::Walk,
    pub(crate) manual_proxy: Vec<bool>,
    pub items: Vec<Range<usize>>,
    pub year: f32,
}
impl Scene {
    /// Keep mesh order deterministic across worker counts. Uses larger batches
    /// for the low-cost distant plants than for the detailed foreground.
    pub(crate) fn append_batches<T: Sync>(
        &mut self,
        buffers: &mut Vec<Vec<Vertex>>,
        data: &[T],
        batch: usize,
        emit: impl Fn(&mut Mesh, usize, &T) + Sync,
    ) {
        let season = self.mesh.season;
        // A short final batch must leave the preceding full batch's
        // allocations available for the next year. Merge only active slots.
        let n = data.len().div_ceil(batch);
        if n > buffers.len() {
            buffers.resize_with(n, Vec::new);
        }
        let buffers = &mut buffers[..n];
        // Fill disjoint slices of the final picking table directly. Each
        // batch records local ranges until the merge knows its offset.
        let first = self.items.len();
        self.items.resize(first + data.len(), 0..0);
        let ranges = &mut self.items[first..];
        data.par_chunks(batch)
            .zip(buffers.par_iter_mut())
            .zip(ranges.par_chunks_mut(batch))
            .enumerate()
            .for_each(|(i, ((group, buffer), ranges))| {
                let mut mesh = Mesh::new(season);
                mesh.vertices = std::mem::take(buffer);
                mesh.vertices.clear();
                for (j, (t, range)) in group.iter().zip(ranges).enumerate() {
                    let start = mesh.vertices.len();
                    emit(&mut mesh, i * batch + j, t);
                    *range = start..mesh.vertices.len();
                }
                *buffer = mesh.vertices;
            });
        self.mesh.vertices.reserve_exact({
            // Leave room for new terminal shoots on the next frames.
            let extra: usize = buffers.iter().map(Vec::len).sum();
            let total = self.mesh.vertices.len() + extra;
            if total > self.mesh.vertices.capacity() {
                extra + total / 12
            } else {
                extra
            }
        });
        for (v, group) in buffers.iter().zip(ranges.chunks_mut(batch)) {
            let offset = self.mesh.vertices.len();
            for range in group {
                range.start += offset;
                range.end += offset;
            }
            self.mesh.vertices.extend_from_slice(v);
        }
    }

    #[cfg(test)]
    pub fn build(
        park: &Park,
        cat: &Catalog,
        year: f32,
        season: Season,
        scope: crate::landscape::Scope,
    ) -> Self {
        let stand = std::sync::Arc::new(crate::crowns::Stand::new(park, &Default::default(), cat));
        Self::build_reusing(
            park,
            cat,
            year,
            season,
            scope,
            stand.frame(cat, year),
            &mut Scratch::default(),
        )
    }

    pub fn build_reusing(
        park: &Park,
        cat: &Catalog,
        year: f32,
        season: Season,
        scope: crate::landscape::Scope,
        competition: crate::crowns::Frame,
        scratch: &mut Scratch,
    ) -> Self {
        let mut mesh = Mesh::new(season);
        mesh.vertices = std::mem::take(&mut scratch.vertices);
        mesh.vertices.clear();
        let ground_casters = terrain::build(&mut mesh, park, scope.walk && !scope.laptop);
        terrain::litter(&mut mesh, park, cat, year);
        let ground_end = mesh.vertices.len();
        if let Some((at, yaw)) = scope.people {
            mesh.people(at, yaw);
        }
        let mut nearest = Vec::new();
        let mut simplified = vec![false; park.items.len()];
        let large_walk = scope.walk && park.site.scale() > 1.;
        let compact = large_walk && crate::landscape::walk::keep_manual(park, scope.laptop);
        if (large_walk && !compact) || (scope.laptop && park.items.len() > 32) {
            // Spend most of the budget on tree silhouettes. Limit work even
            // when the designer adds many individual beds in the same place.
            let mut candidates: Vec<_> = park
                .items
                .iter()
                .enumerate()
                .filter_map(|(i, item)| {
                    let species = cat.get(&item.id)?;
                    let d = item.center().distance_squared(scope.center);
                    Some((d, i, species.group))
                })
                .collect();
            candidates.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
            let mut remaining = if large_walk && !scope.laptop {
                [42usize, 16, 32]
            } else {
                [24, 12, 24]
            };
            for (d, i, group) in candidates {
                let (layer, reach) = match group {
                    crate::catalog::Group::Tree => (0, 20.),
                    crate::catalog::Group::Shrub => (1, 6.),
                    crate::catalog::Group::Flower => (2, 5.),
                };
                let in_range = if large_walk {
                    d < crate::landscape::walk::full_radius(scope).powi(2)
                } else if scope.near {
                    d <= reach * reach
                } else {
                    layer == 0 && scope.radius <= 64.
                };
                if in_range && remaining[layer] > 0 {
                    remaining[layer] -= 1;
                } else {
                    simplified[i] = true;
                }
            }
        }
        if scope.near && !scope.laptop && (!large_walk || compact) {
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
        let crowns = std::sync::Arc::new(competition);
        let mut scene = Self {
            crowns: crowns.clone(),
            mesh,
            grass: Default::default(),
            site: park.site,
            ground_cover: park.ground_cover,
            sampled: false,
            shadow_extent: 19.,
            shadow_center: Vec3::ZERO,
            scope,
            generated: Default::default(),
            ground_end,
            ground_casters,
            walk: Default::default(),
            manual_proxy: Vec::new(),
            items: vec![],
            year,
        };
        // A hand-placed forest can contain far more full models than a
        // sampled patch. Reuse a bounded set of temporary batches for it.
        for items in park.items.chunks(192) {
            let first = scene.items.len();
            scene.append_batches(&mut scratch.manual, items, 1, |mesh, i, item| {
                let start = mesh.vertices.len();
                mesh.close = nearest.iter().any(|&(_, j)| first + i == j);
                mesh.woodland = large_walk && !mesh.close;
                if simplified[first + i]
                    && let Some(s) = cat.get(&item.id)
                {
                    let dist = item.center().distance_squared(scope.center);
                    let middle = if large_walk {
                        crate::landscape::walk::middle_radius(scope)
                    } else {
                        34.
                    };
                    models::proxy(
                        mesh,
                        item.center(),
                        s,
                        year,
                        item.seed,
                        dist < middle * middle,
                    );
                } else {
                    mesh.item(item, cat, year);
                }
                crowns
                    .manual(first + i)
                    .shape(&mut mesh.vertices[start..], [item.x, item.z]);
            });
        }
        scene.manual_proxy = simplified;
        scene
    }

    // Only test triangles of objects whose bounds intersect the cursor ray.
    pub fn pick(
        &self,
        park: &Park,
        cat: &Catalog,
        tolerance: f32,
        ray: (Vec3, Vec3),
    ) -> Option<usize> {
        self.trace(park, cat, tolerance, ray).0
    }

    /// Use the same triangle and LOD as a study click. If there is no
    /// specimen under the pointer, focus on the ground or the horizon.
    pub(crate) fn focus_point(&self, park: &Park, cat: &Catalog, ray: (Vec3, Vec3)) -> Vec3 {
        let (origin, dir) = ray;
        let (_, nearest) = self.trace(park, cat, 0., ray);
        let ground = if dir.y < 0. { -origin.y / dir.y } else { 200. };
        origin + dir * nearest.min(ground).clamp(0., 200.)
    }

    fn trace(
        &self,
        park: &Park,
        cat: &Catalog,
        tolerance: f32,
        (o, d): (Vec3, Vec3),
    ) -> (Option<usize>, f32) {
        let mut hit = None;
        let mut nearest = f32::MAX;
        let mut stem_hit = None;
        let mut best = tolerance.powi(2);
        // Select against the actual snapshot while the timeline is playing.
        let year = self.year;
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
            // In plan view leave a small, screen-space target for the
            // central stem of a leafless or newly planted specimen. An
            // actual triangle hit always wins, even behind a canopy gap.
            if best > 0. && i < park.items.len() && park.items[i].id != BENCH {
                let v = (base - o).cross(d);
                let up = Vec3::Y.cross(d);
                let y = (-v.dot(up) / up.length_squared().max(1e-8)).clamp(0., h);
                let miss = (v + up * y).length_squared();
                if miss < best && (base - o).dot(d) > 0. {
                    best = miss;
                    stem_hit = Some(i);
                }
            }
            let center = base + Vec3::Y * h * 0.5;
            let reach_sq = 0.44 * (w * w + h * h);
            let along = (center - o).dot(d);
            if (o - center).cross(d).length_squared() > reach_sq
                || (along < 0. && along * along > reach_sq)
                || (along > nearest && (along - nearest).powi(2) > reach_sq)
            {
                continue;
            }
            let picked = self.walk.pick_range(i, glam::vec2(o.x, o.z), range.clone());
            for tri in self.mesh.vertices[picked].as_chunks::<3>().0 {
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
        (hit.or(stem_hit), nearest)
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
#[derive(Clone, Copy, Default)]
pub struct StudyMode {
    pub wood_only: bool,
    pub fixed: bool,
}
pub fn specimen<const N: usize>(
    species: Option<&Species>,
    season: Season,
    year: f32,
    yaw: f32,
    seed: u32,
) -> egui::ColorImage {
    study_image::<N>(species, season, year, yaw, seed, StudyMode::default())
}
pub fn study_image<const N: usize>(
    species: Option<&Species>,
    season: Season,
    year: f32,
    yaw: f32,
    seed: u32,
    mode: StudyMode,
) -> egui::ColorImage {
    let mut m = Mesh::new(season);
    m.close = N > 200;
    if let Some(s) = species {
        models::display(&mut m, s, year, seed, mode.wood_only);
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
        species.filter(|_| mode.fixed).map(|s| {
            s.height_m
                .iter()
                .chain(&s.spread_m)
                .copied()
                .fold(0., f32::max)
                * 1.18
        }),
    )
}

pub fn fruit_view(f: &crate::catalog::Fruit) -> egui::ColorImage {
    let mut m = Mesh::default();
    models::fruit::draw(
        &mut m,
        f,
        Vec3::ZERO,
        if matches!(
            f.shape,
            crate::catalog::FruitShape::Pod | crate::catalog::FruitShape::Follicle
        ) {
            vec3(0.34, -0.98, 0.07)
        } else {
            vec3(0.24, -0.65, 0.86)
        },
        1.,
        true,
    );
    raster::<384>(&m, Quat::IDENTITY, false, None)
}
pub fn macro_view(s: &Species) -> egui::ColorImage {
    let mut m = Mesh::default();
    models::blossom(&mut m, s);
    raster::<384>(&m, Quat::IDENTITY, false, None)
}

fn raster<const N: usize>(
    m: &Mesh,
    rot: Quat,
    grounded: bool,
    fixed_span: Option<f32>,
) -> egui::ColorImage {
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
    if let Some(span) = fixed_span {
        lo = vec3(-span * 0.5, -span * 0.96, 0.);
        hi = vec3(span * 0.5, span * 0.04, 0.);
    }
    let scale = (N - 6) as f32 / (hi - lo).truncate().max_element();
    let offset = if grounded {
        ((N - 6) as f32 - (hi.y - lo.y) * scale) * 0.46
    } else {
        0.
    };
    let (sin, cos) = m.season.elevation().sin_cos();
    let sun = vec3(-0.824 * cos, sin, 0.567 * cos);
    for (tri, local) in pts
        .as_chunks::<3>()
        .0
        .iter()
        .zip(m.vertices.as_chunks::<3>().0)
    {
        let [a, b, c] = [tri[0], tri[1], tri[2]].map(|p| {
            (p - (lo + hi) * 0.5) * scale + Vec3::splat(N as f32 * 0.5) + Vec3::Y * offset
        });
        let min = a.min(b).min(c).as_uvec3();
        let max = a.max(b).max(c).min(Vec3::splat(N as f32 - 1.)).as_uvec3();
        let den = (b - a).cross(c - a).z;
        if den.abs() < 1e-6 {
            continue;
        }
        let [pa, pb, pc] = local.each_ref().map(position);
        let mut normal = (pb - pa).cross(pc - pa).normalize_or_zero();
        if normal.y < 0. {
            normal = -normal;
        }
        let light = 0.74 + 0.34 * normal.dot(sun).max(0.) + 0.065 * normal.y;
        let [red, green, blue] = rgb(&local[0]).map(|v| (v as f32 * light).round() as u8);
        let color = egui::Color32::from_rgb(red, green, blue);
        for y in min.y..=max.y {
            for x in min.x..=max.x {
                let p = vec3(x as f32 + 0.5, y as f32 + 0.5, 0.) - a;
                let u = p.cross(c - a).z / den;
                let w = (b - a).cross(p).z / den;
                let z = a.z + (b.z - a.z) * u + (c.z - a.z) * w;
                let idx = y as usize * N + x as usize;
                if u >= 0. && w >= 0. && u + w <= 1. && z > depth[idx] {
                    depth[idx] = z;
                    image.pixels[idx] = color;
                }
            }
        }
    }
    image
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vegetation_tag_preserves_color_and_skips_rigid_objects() {
        let mut mesh = Mesh::default();
        for material in [Material::Rigid, Material::Plant, Material::Crown] {
            mesh.material = material;
            for byte in 0..=255 {
                mesh.tri(Vec3::ZERO, Vec3::X, Vec3::Y, [byte; 3]);
                let vertex = mesh.vertices.last().unwrap();
                assert_eq!(rgb(vertex), [byte; 3]);
                assert_eq!(vertex[3].to_bits() & 0x80000001, material as u32);
            }
        }
        assert!(mesh.vertices.iter().all(|v| v[3].is_finite()));

        let catalog = Catalog::embedded();
        let mut park = Park::empty();
        park.add("quillay", 1., 0., 0.);
        park.add(BENCH, -1., 1., 0.);
        let scope = crate::landscape::Scope {
            people: Some((Vec3::ZERO, 0.)),
            ..Default::default()
        };
        let scene = Scene::build(&park, &catalog, 6., Season::Spring, scope);
        for (i, v) in scene.mesh.vertices.iter().enumerate() {
            assert_eq!(v[3].is_sign_negative(), scene.items[0].contains(&i));
        }
    }

    #[test]
    fn lighting_presets_track_season_and_direction() {
        for season in Season::ALL {
            let morning = Daylight::Morning.sun(season);
            let day = Daylight::Day.sun(season);
            let golden = Daylight::Golden.sun(season);
            assert!(morning.x > 0. && golden.x < 0.);
            assert!(day.y > morning.y && morning.y > golden.y && golden.y > 0.);
            for sun in [morning, day, golden] {
                assert!((sun.length() - 1.).abs() < 0.001);
            }
        }
    }

    #[test]
    fn picking_ranges_follow_vertex_order_across_batches() {
        let mut scene = Scene::default();
        let mut scratch = Vec::new();
        // Ground vertices precede the item table. Exercise a partial batch,
        // zero-length ranges and repeated appends with reused storage.
        scene.mesh.tri(Vec3::ZERO, Vec3::X, Vec3::Y, [0; 3]);
        let mut expected = Vec::new();
        let mut end = 3;
        for counts in [&[1, 0, 3, 5, 2][..], &[0, 2, 1][..]] {
            scene.append_batches(&mut scratch, counts, 2, |mesh, _, &count| {
                for _ in 0..count {
                    mesh.tri(Vec3::ZERO, Vec3::X, Vec3::Y, [128; 3]);
                }
            });
            for &count in counts {
                expected.push(end..end + 3 * count);
                end += 3 * count;
            }
        }
        assert_eq!(scene.items, expected);
        assert_eq!(scene.mesh.vertices.len(), end);
        assert_eq!(scratch.len(), 3);
        assert!(scratch[2].capacity() >= 6);
    }

    #[test]
    fn generated_placements_match_manual_geometry_without_a_temporary_item() {
        let catalog = Catalog::embedded();
        let p = crate::planting::Plant {
            species: 0,
            patch: 1,
            at: [1.2, -4.],
            seed: 4932,
        };
        let item = Item {
            id: catalog.plants[p.species].id.clone(),
            x: p.at[0],
            z: p.at[1],
            seed: p.seed,
            yaw: p.yaw(),
        };
        for season in Season::ALL {
            let mut manual = Mesh::new(season);
            let mut generated = Mesh::new(season);
            manual.item(&item, &catalog, 6.5);
            generated.generated(p, &catalog, 6.5);
            assert!(manual.vertices == generated.vertices);
        }
    }
}
