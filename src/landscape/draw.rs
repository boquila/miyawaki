//! Keep the meshes for both sides of each transition resident. The camera,
//! sun, reflections and selection overlay all use the same coverage split.
use super::{Detail, Eye, lod::Band};
use crate::{
    catalog::Catalog,
    mesh::{Scene, Vertex},
    park::Park,
    planting::Plant,
};
use glam::{Mat4, Vec2, Vec3A, Vec4, vec2};
use rayon::prelude::*;
use std::{
    collections::HashMap,
    ops::Range,
    sync::{Arc, Weak},
};

#[derive(Default)]
pub(crate) struct DrawList {
    ground: Clusters,
    branches: Clusters,
    packets: Vec<Packet>,
    fades: Vec<Fade>,
    start: usize,
    pub source: Weak<Scene>,
    // Previous vertex offset, destination range. Only large byte-identical
    // runs are worth a device copy. Gaps stream in one upload each.
    pub copies: Vec<(usize, Range<usize>)>,
}

// Keep terrain::build's first quad separate for the clipped floor on macOS.
// Test short stretches of path, but keep small gaps in the same draw.
const FLOOR: usize = 6;
const GROUND_CHUNK: usize = 8 * 6;
const GROUND_GAP: usize = 64 * 6;
const MAX_GROUND_DRAWS: usize = 16;

// A camera can be inside the bounds of a tall tree while seeing very little
// of it. Test consecutive groups of triangles within the surviving ranges.
// Keep spare room for the maximum wind displacement in park.vert.
const BRANCH_CHUNK: usize = 64 * 3;
const MAX_BRANCH_SPLITS: usize = 8;
const SWAY: f32 = 0.08;

#[derive(Default)]
struct Clusters {
    base: usize,
    size: usize,
    max_gap: usize,
    bounds: Vec<(Vec3A, Vec3A)>,
}

impl Clusters {
    fn new(scene: &Scene, span: Range<usize>, size: usize, pad: f32) -> Self {
        if !scene.scope.walk || !scene.scope.economical() || span.is_empty() {
            return Self::default();
        }
        let base = span.start;
        let bounds = scene.mesh.vertices[span]
            .chunks(size)
            .map(|vertices| {
                let mut low = Vec3A::splat(f32::INFINITY);
                let mut high = Vec3A::splat(f32::NEG_INFINITY);
                for &[x, y, z, _] in vertices {
                    let p = Vec3A::new(x, y, z);
                    low = low.min(p);
                    high = high.max(p);
                }
                (low - Vec3A::splat(pad), high + Vec3A::splat(pad))
            })
            .collect();
        Self {
            base,
            size,
            max_gap: size,
            bounds,
        }
    }

    fn ground(scene: &Scene) -> Self {
        Self {
            max_gap: GROUND_GAP,
            ..Self::new(scene, FLOOR..scene.ground_end, GROUND_CHUNK, 0.)
        }
    }

    // Only skip whole clusters outside a clip plane. A cluster can straddle
    // two plant models, so intersect each surviving run with the caller's
    // original range. Never join draws across a change of blend weight.
    fn draw(
        &self,
        frustum: &Frustum,
        range: Range<usize>,
        splits: &mut usize,
        mut draw: impl FnMut(Range<usize>),
    ) {
        if range.is_empty() {
            return;
        }
        if self.bounds.is_empty() || range.len() < self.size || *splits == 0 {
            draw(range);
            return;
        }
        let first = range.start.saturating_sub(self.base) / self.size;
        let last = range.end.saturating_sub(self.base).div_ceil(self.size);
        let mut run = range.start..self.base.clamp(range.start, range.end);
        for i in first..last {
            let (low, high) = self.bounds[i];
            if !frustum.intersects(low, high) {
                continue;
            }
            let start = self.base + i * self.size;
            if run.is_empty() {
                run.start = start.max(range.start);
            } else if start > run.end + self.max_gap && *splits > 0 {
                draw(run);
                *splits -= 1;
                run = start..start;
            }
            run.end = range.end.min(start + self.size);
        }
        if !run.is_empty() {
            draw(run);
        }
    }
}

struct Packet {
    low: Vec3A,
    high: Vec3A,
    root: Vec2,
    level: Detail,
    fades: Range<usize>,
}

struct Fade {
    band: Band,
    level: Option<Detail>,
    lower: Range<usize>,
}

/// Borrow generated plants from the displayed overview for one background
/// build. A primary model in one view can be the lower model in the next.
/// The seed is just a fast lookup. Check the entire plant before copying.
pub(super) struct PlantCache<'a> {
    scene: &'a Scene,
    indices: HashMap<u32, usize>,
}

impl<'a> PlantCache<'a> {
    pub fn new(scene: &'a Scene) -> Self {
        let indices = scene
            .generated
            .iter()
            .enumerate()
            .map(|(i, plant)| (plant.seed, i))
            .collect();
        Self { scene, indices }
    }

    pub fn vertices(&self, plant: Plant, level: Detail) -> Option<&'a [Vertex]> {
        let i = *self.indices.get(&plant.seed)?;
        if self.scene.generated[i] != plant {
            return None;
        }
        let manual = self.scene.items.len() - self.scene.generated.len();
        let list = &self.scene.draw_list;
        let packet = list.packets.get(manual + i)?;
        let range = if packet.level == level {
            &self.scene.items[manual + i]
        } else {
            &list.fades[packet.fades.clone()]
                .iter()
                .find(|f| f.level == Some(level))?
                .lower
        };
        Some(&self.scene.mesh.vertices[range.clone()])
    }
}

struct Blend {
    primary: Range<usize>,
    coverage: f32,
    secondary: Range<usize>,
}

impl Blend {
    fn opaque(range: Range<usize>) -> Self {
        Self {
            primary: range,
            coverage: 1.,
            secondary: 0..0,
        }
    }

    fn draw(self, mut draw: impl FnMut(Range<usize>, f32)) {
        if !self.primary.is_empty() {
            draw(self.primary, self.coverage);
        }
        if !self.secondary.is_empty() {
            draw(self.secondary, -self.coverage);
        }
    }
}

impl Packet {
    fn blend(&self, fades: &[Fade], mut range: Range<usize>, eye: Option<Eye>) -> Blend {
        if !self.fades.is_empty()
            && let Some(eye) = eye
        {
            let distance = self.root.distance(eye.at);
            for fade in &fades[self.fades.clone()] {
                let weight = fade.band.coverage(distance, eye);
                if weight >= 1. {
                    break;
                }
                if weight > 0. {
                    return Blend {
                        primary: range,
                        coverage: weight,
                        secondary: fade.lower.clone(),
                    };
                }
                range = fade.lower.clone();
            }
        }
        Blend::opaque(range)
    }
}

// Positive support corner against each inward-facing clip plane. Planes
// need no normalization. Include off-camera casters in the separate sun pass.
struct Frustum([(Vec3A, f32, glam::BVec3A); 6]);
impl Frustum {
    fn new(matrix: Mat4) -> Self {
        let [x, y, z, w] = matrix.transpose().to_cols_array_2d().map(Vec4::from);
        Self([w + x, w - x, w + y, w - y, w + z, w - z].map(|plane| {
            let n = Vec3A::from(plane.truncate());
            (n, plane.w, n.cmpge(Vec3A::ZERO))
        }))
    }
    fn contains(&self, p: &Packet) -> bool {
        self.intersects(p.low, p.high)
    }
    fn intersects(&self, low: Vec3A, high: Vec3A) -> bool {
        self.0
            .iter()
            .all(|&(n, d, mask)| n.dot(Vec3A::select(mask, high, low)) + d >= -0.001)
    }
}

impl DrawList {
    pub(super) fn build(
        scene: &mut Scene,
        park: &Park,
        cat: &Catalog,
        layout: &super::Layout,
        scratch: &mut crate::mesh::Scratch,
        cache: Option<&PlantCache>,
    ) {
        if !scene.scope.walk && layout.transitions.is_empty() {
            return;
        }
        let count = scene.items.len();
        let year = scene.year;
        let crowns = scene.crowns.clone();
        let manual = park.items.len();
        // Keep the expensive hand-placed models on the same parallel path
        // as their primary meshes. Extra levels have no separate pick IDs.
        scene.append_batches(
            &mut scratch.fades,
            &layout.transitions,
            1,
            |mesh, _, step| {
                let Some(level) = step.next else { return };
                let i = step.index;
                if let Some(item) = park.items.get(i) {
                    mesh.manual(
                        item,
                        cat,
                        year,
                        level,
                        layout.scope.walk && park.site.scale() > 1.,
                    );
                    crowns.manual(i).shape(&mut mesh.vertices, [item.x, item.z]);
                } else {
                    let plant = layout.plants[i - manual];
                    if let Some(vertices) = cache.and_then(|c| c.vertices(plant, level)) {
                        mesh.vertices.extend_from_slice(vertices);
                    } else {
                        level.draw(mesh, plant, cat, year, layout.scope.walk);
                        crowns.generated(plant).shape(&mut mesh.vertices, plant.at);
                    }
                }
            },
        );
        let fades: Vec<_> = layout
            .transitions
            .iter()
            .zip(scene.items.drain(count..))
            .map(|(step, lower)| Fade {
                band: step.band,
                level: step.next,
                lower,
            })
            .collect();
        let vertices = &scene.mesh.vertices;
        let mut next = 0;
        let mut packets: Vec<_> = park
            .items
            .iter()
            .map(|item| vec2(item.x, item.z))
            .chain(scene.generated.iter().map(|p| Vec2::from(p.at)))
            .enumerate()
            .map(|(index, root)| {
                let begin = next;
                while layout
                    .transitions
                    .get(next)
                    .is_some_and(|step| step.index == index)
                {
                    next += 1;
                }
                Packet {
                    root,
                    level: if index < manual {
                        layout.manual[index]
                    } else {
                        layout.details[index - manual]
                    },
                    fades: begin..next,
                    low: Vec3A::splat(f32::INFINITY),
                    high: Vec3A::splat(f32::NEG_INFINITY),
                }
            })
            .collect();
        debug_assert_eq!(next, fades.len());
        debug_assert_eq!(count, packets.len());
        packets
            .par_iter_mut()
            .zip(&scene.items)
            .for_each(|(packet, range)| {
                for v in vertices[range.clone()].iter().chain(
                    fades[packet.fades.clone()]
                        .iter()
                        .flat_map(|f| &vertices[f.lower.clone()]),
                ) {
                    let point = Vec3A::new(v[0], v[1], v[2]);
                    packet.low = packet.low.min(point);
                    packet.high = packet.high.max(point);
                }
                // The wind can move the outer leaves beyond their rest bounds.
                packet.low -= Vec3A::splat(SWAY);
                packet.high += Vec3A::splat(SWAY);
            });
        scene.draw_list = Self {
            ground: Clusters::ground(scene),
            branches: Clusters::new(
                scene,
                scene.ground_end..scene.mesh.vertices.len(),
                BRANCH_CHUNK,
                SWAY,
            ),
            packets,
            fades,
            copies: Vec::new(),
            source: Weak::new(),
            start: scene.items.first().map_or(vertices.len(), |r| r.start),
        };
    }

    // Visit destinations in buffer order, including a lower mesh that can
    // become the primary mesh (or vice versa) on the next step.
    fn ranges<'a>(
        &'a self,
        items: &'a [Range<usize>],
    ) -> impl Iterator<Item = ((u32, u32, usize), &'a Range<usize>)> {
        let primary = self.packets.iter().zip(items);
        let lower = self
            .packets
            .iter()
            .filter(|p| !p.fades.is_empty())
            .flat_map(|p| {
                self.fades[p.fades.clone()]
                    .iter()
                    .map(move |f| (p, &f.lower))
            });
        primary
            .chain(lower)
            .filter(|(_, r)| r.len() >= 1024)
            .map(|(p, r)| ((p.root.x.to_bits(), p.root.y.to_bits(), r.len()), r))
    }

    pub(super) fn reuse(scene: &mut Scene, previous: &Arc<Scene>) {
        if previous.draw_list.packets.is_empty()
            || scene.draw_list.packets.is_empty()
            || !previous.scope.same_quality(scene.scope)
            || previous.year != scene.year
            || previous.mesh.season != scene.mesh.season
        {
            return;
        }
        let index: HashMap<_, _> = previous.draw_list.ranges(&previous.items).collect();
        let mut copies: Vec<(usize, Range<usize>)> = Vec::new();
        let mut compare = |src: Range<usize>, dst: Range<usize>| {
            if src.len() != dst.len() || dst.len() < 1024 {
                return;
            }
            fn bytes(v: &[crate::mesh::Vertex]) -> &[u8] {
                bytemuck::cast_slice(v)
            }
            if bytes(&previous.mesh.vertices[src.clone()])
                != bytes(&scene.mesh.vertices[dst.clone()])
            {
                return;
            }
            if let Some((from, to)) = copies.last_mut()
                && to.end == dst.start
                && *from + to.len() == src.start
            {
                to.end = dst.end;
            } else {
                copies.push((src.start, dst));
            }
        };
        compare(0..previous.draw_list.start, 0..scene.draw_list.start);
        for (key, dst) in scene.draw_list.ranges(&scene.items) {
            if let Some(src) = index.get(&key) {
                compare((*src).clone(), dst.clone());
            }
        }
        if copies.iter().map(|(_, r)| r.len()).sum::<usize>() > scene.mesh.vertices.len() / 4 {
            scene.draw_list.source = Arc::downgrade(previous);
            scene.draw_list.copies = copies;
        }
    }

    pub(crate) fn blends(&self) -> bool {
        !self.fades.is_empty()
    }

    /// Keep flat surface layers separate from depth-tested ground, even when a
    /// culling cluster straddles the boundary. Preserve board vertex IDs.
    pub(crate) fn draw_ground(
        &self,
        scene: &Scene,
        matrix: Mat4,
        start: usize,
        mut draw: impl FnMut(Range<usize>, bool),
    ) -> usize {
        let end = scene.ground_end;
        if start >= end {
            return 0;
        }
        let mut ordered_ground =
            scene.ordered_ground.start.max(start)..scene.ordered_ground.end.min(end);
        if ordered_ground.is_empty() {
            ordered_ground = start..start;
        }
        let layers = [
            start..ordered_ground.start,
            ordered_ground.clone(),
            ordered_ground.end..end,
        ];
        if self.ground.bounds.is_empty() {
            for (layer, range) in layers.into_iter().enumerate() {
                if !range.is_empty() {
                    draw(range, layer == 1);
                }
            }
            return end - start;
        }
        let frustum = Frustum::new(matrix);
        // Keep the largest gaps. Spending the whole budget on the first
        // bends of a path can send an entire off-screen boardwalk to the GPU.
        #[derive(Clone, Copy, Default)]
        struct Run {
            start: usize,
            end: usize,
            layer: usize,
        }
        let mut runs = [Run::default(); MAX_GROUND_DRAWS + 1];
        let mut count = 0;
        for (layer, range) in layers.into_iter().enumerate() {
            let mut splits = self.ground.bounds.len();
            self.ground.draw(&frustum, range, &mut splits, |run| {
                runs[count] = Run {
                    start: run.start,
                    end: run.end,
                    layer,
                };
                count += 1;
                if count > MAX_GROUND_DRAWS {
                    // There are only three layers. A same-layer pair always exists.
                    let i = (0..count - 1)
                        .rev()
                        .filter(|&i| runs[i].layer == runs[i + 1].layer)
                        .min_by_key(|&i| runs[i + 1].start - runs[i].end)
                        .unwrap();
                    runs[i].end = runs[i + 1].end;
                    runs.copy_within(i + 2..count, i + 1);
                    count -= 1;
                }
            });
        }
        let mut submitted = 0;
        for run in &runs[..count] {
            submitted += run.end - run.start;
            draw(run.start..run.end, run.layer == 1);
        }
        submitted
    }

    pub(crate) fn pick_range(&self, index: usize, eye: Eye, full: Range<usize>) -> Range<usize> {
        let Some(p) = self.packets.get(index) else {
            return full;
        };
        if eye.span == 0. && p.root.distance_squared(eye.at) > 95. * 95. {
            return 0..0;
        }
        let blend = p.blend(&self.fades, full, Some(eye));
        if blend.coverage < 0.5 {
            blend.secondary
        } else {
            blend.primary
        }
    }

    pub(crate) fn draw_item(
        &self,
        index: usize,
        full: Range<usize>,
        eye: Option<Eye>,
        mut draw: impl FnMut(Range<usize>, f32),
    ) {
        if let Some(p) = self.packets.get(index) {
            p.blend(&self.fades, full, eye).draw(draw);
        } else {
            draw(full, 1.);
        }
    }

    /// The signed threshold gives the two draws complementary screen samples.
    /// Merge neighbouring opaque ranges to bound driver overhead in dense beds.
    pub(crate) fn draw(
        &self,
        scene: &Scene,
        matrix: Mat4,
        eye: Option<Eye>,
        mut draw: impl FnMut(Range<usize>, f32),
    ) {
        if self.packets.is_empty() {
            draw(scene.ground_end..scene.mesh.vertices.len(), 1.);
            return;
        }
        let frustum = Frustum::new(matrix);
        let mut splits = MAX_BRANCH_SPLITS;
        let mut draw = |range: Range<usize>, coverage: f32| {
            self.branches
                .draw(&frustum, range, &mut splits, |r| draw(r, coverage));
        };
        let mut run = scene.ground_end..self.start;
        for (packet, range) in self.packets.iter().zip(&scene.items) {
            if !frustum.contains(packet) {
                continue;
            }
            let blend = packet.blend(&self.fades, range.clone(), eye);
            if blend.coverage == 1. && blend.primary.start == run.end {
                run.end = blend.primary.end;
                continue;
            }
            if !run.is_empty() {
                draw(run, 1.);
            }
            if blend.coverage == 1. {
                run = blend.primary;
            } else {
                blend.draw(&mut draw);
                run = range.end..range.end;
            }
        }
        if !run.is_empty() {
            draw(run, 1.);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::landscape::Scope;
    use crate::{
        camera::Camera, catalog::Season, landscape::Builder, park::Design, planting::Plan,
    };
    use glam::vec3;

    #[test]
    fn only_ordered_ground_overrides_depth_with_or_without_the_floor_quad() {
        let scene = Scene {
            ground_end: 63,
            ordered_ground: 18..48,
            ..Default::default()
        };
        for start in [0, FLOOR] {
            let mut runs = Vec::new();
            let count = scene
                .draw_list
                .draw_ground(&scene, Mat4::IDENTITY, start, |r, ordered| {
                    runs.push((r, ordered))
                });
            assert_eq!(count, scene.ground_end - start);
            assert_eq!(runs, [(start..18, false), (18..48, true), (48..63, false)]);
        }
    }

    #[test]
    fn reduced_walk_skips_only_ground_triangles_outside_a_clip_plane() {
        let park =
            serde_json::from_str::<Design>(include_str!("../../data/scenarios/arrayanes.json"))
                .unwrap()
                .park;
        // Paths, ponds, banks and leaf litter retain their original indices
        // even in a scene with no generated plants.
        let scene = Builder::snapshot(
            park,
            Catalog::embedded(),
            Plan::default(),
            Scope {
                walk: true,
                laptop: true,
                economy: true,
                grass: Some(false),
                radius: 100.,
                ..Default::default()
            },
            Season::Autumn,
            16.,
        );
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1024., 606.));
        let mut saved = 0;
        for (yaw, tilt, zoom) in [
            (0., 0.11, 1.),
            (0.56, 0.11, 1.),
            (1.57, -0.5, 1.),
            (-2.8, 0.15, Camera::MAX_WALK_ZOOM),
            (2.1, 1.3, Camera::MAX_WALK_ZOOM),
        ] {
            let vp = Camera {
                yaw,
                tilt,
                zoom,
                ..Camera::walker()
            }
            .matrix(screen);
            // Independent homogeneous outcodes. A triangle that crosses the
            // screen must survive even when none of its corners are inside.
            let outside = |v: &Vertex| {
                let p = vp * Vec4::new(v[0], v[1], v[2], 1.);
                (p.truncate().cmpgt(glam::Vec3::splat(p.w)).bitmask() << 3)
                    | p.truncate().cmplt(glam::Vec3::splat(-p.w)).bitmask()
            };
            for start in [0, FLOOR] {
                let mut runs = Vec::new();
                let count = scene
                    .draw_list
                    .draw_ground(&scene, vp, start, |r, ordered| {
                        assert_eq!(ordered, scene.ordered_ground.contains(&r.start));
                        assert_eq!(ordered, scene.ordered_ground.contains(&(r.end - 1)));
                        runs.push(r);
                    });
                assert!(runs.len() <= MAX_GROUND_DRAWS);
                assert_eq!(count, runs.iter().map(Range::len).sum::<usize>());
                saved += scene.ground_end - start - count;
                let mut cursor = start;
                let end = scene.ground_end;
                for run in runs.into_iter().chain(std::iter::once(end..end)) {
                    assert!(cursor <= run.start && run.end <= end);
                    assert_eq!((run.start % 3, run.end % 3), (0, 0));
                    for [a, b, c] in scene.mesh.vertices[cursor..run.start].as_chunks::<3>().0 {
                        assert_ne!(outside(a) & outside(b) & outside(c), 0);
                    }
                    cursor = run.end;
                }
            }
        }
        assert!(saved > scene.ground_end);
    }

    #[test]
    fn fragmented_terrain_has_bounded_draws_and_preserves_a_partial_final_chunk() {
        let mut scene = Scene::default();
        let vertices = &mut scene.mesh.vertices;
        vertices.resize(FLOOR, [0.; 4]);
        let stride = GROUND_GAP / GROUND_CHUNK + 2;
        for i in 0..MAX_GROUND_DRAWS * 2 * stride {
            let x = if i % stride == 0 { 0. } else { 2. };
            vertices.extend(std::iter::repeat_n([x, 0., 0., 0.], GROUND_CHUNK));
        }
        // Spend a draw on the large gap at the end even if earlier gaps
        // were enough to fill the budget. The tail has only one triangle.
        vertices.extend(std::iter::repeat_n([2., 0., 0., 0.], GROUND_GAP * 12));
        vertices.extend([[0.; 4]; 3]);
        scene.ground_end = vertices.len();
        for (walk, laptop, economy) in [
            (true, false, false),
            (true, true, false),
            (false, true, true),
            (true, true, true),
        ] {
            scene.scope = Scope {
                walk,
                laptop,
                economy,
                ..Default::default()
            };
            scene.draw_list.ground = Clusters::ground(&scene);
            let mut runs = Vec::new();
            let count = scene
                .draw_list
                .draw_ground(&scene, Mat4::IDENTITY, FLOOR, |r, ordered| {
                    assert!(!ordered);
                    runs.push(r);
                });
            if walk && economy {
                assert_eq!(runs.len(), MAX_GROUND_DRAWS);
                assert_eq!(runs[0], FLOOR..FLOOR + GROUND_CHUNK);
                assert_eq!(
                    runs.last().unwrap(),
                    &(scene.ground_end - 3..scene.ground_end)
                );
                assert!(count < scene.ground_end - FLOOR);
            } else {
                assert_eq!(runs.len(), 1);
                assert_eq!(runs[0], FLOOR..scene.ground_end);
                assert_eq!(count, scene.ground_end - FLOOR);
            }
        }
    }

    #[test]
    fn filling_the_draw_budget_never_joins_paving_with_depth_tested_ground() {
        let mut scene = Scene::default();
        scene.scope.walk = true;
        scene.scope.laptop = true;
        scene.scope.economy = true;
        let vertices = &mut scene.mesh.vertices;
        vertices.resize(FLOOR, [0.; 4]);
        for _ in 0..MAX_GROUND_DRAWS * 2 {
            vertices.extend(std::iter::repeat_n([0.; 4], GROUND_CHUNK));
            vertices.extend(std::iter::repeat_n(
                [2., 0., 0., 0.],
                GROUND_GAP + GROUND_CHUNK,
            ));
        }
        let last = vertices.len();
        vertices.extend(std::iter::repeat_n([0.; 4], GROUND_CHUNK));
        scene.ground_end = vertices.len();
        // Split the first and last visible clusters across the material boundaries.
        scene.ordered_ground = FLOOR + 6..last + 6;
        scene.draw_list.ground = Clusters::ground(&scene);
        let mut runs = vec![];
        scene
            .draw_list
            .draw_ground(&scene, Mat4::IDENTITY, FLOOR, |r, ordered| {
                assert_eq!(ordered, scene.ordered_ground.contains(&r.start));
                assert_eq!(ordered, scene.ordered_ground.contains(&(r.end - 1)));
                runs.push((r, ordered));
            });
        assert_eq!(runs.len(), MAX_GROUND_DRAWS);
        assert_eq!(runs[0], (FLOOR..scene.ordered_ground.start, false));
        assert_eq!(
            runs.last().unwrap(),
            &(scene.ordered_ground.end..scene.ground_end, false)
        );
        assert!(runs[1..runs.len() - 1].iter().all(|(_, ordered)| *ordered));
    }

    #[test]
    fn branch_culling_preserves_partial_models_wind_and_draw_budget() {
        let mut scene = Scene::default();
        scene.scope.walk = true;
        scene.scope.laptop = true;
        scene.scope.economy = true;
        scene.mesh.vertices.resize(FLOOR, [0.; 4]);
        // Alternate a cluster just outside the image that wind can blow
        // into frame with two invisible clusters. End on a partial cluster.
        for i in 0..(MAX_BRANCH_SPLITS + 3) * 3 {
            let x = if i % 3 == 0 { 1.05 } else { 1.2 };
            scene
                .mesh
                .vertices
                .extend(std::iter::repeat_n([x, 0., 0., 0.], BRANCH_CHUNK));
        }
        scene.mesh.vertices.extend([[0.; 4]; 9]);
        let end = scene.mesh.vertices.len();
        let groups = Clusters::new(&scene, FLOOR..end, BRANCH_CHUNK, SWAY);
        let view = Frustum::new(Mat4::IDENTITY);
        let mut runs = Vec::new();
        let mut budget = MAX_BRANCH_SPLITS;
        let start = FLOOR + 9;
        groups.draw(&view, start..end - 3, &mut budget, |r| runs.push(r));
        assert_eq!(budget, 0);
        assert_eq!(runs.len(), MAX_BRANCH_SPLITS + 1);
        assert_eq!(runs[0], start..FLOOR + BRANCH_CHUNK);
        assert_eq!(runs.last().unwrap().end, end - 3);
        for pair in runs.windows(2) {
            assert_eq!(pair[1].start - pair[0].end, BRANCH_CHUNK * 2);
            assert!(
                scene.mesh.vertices[pair[0].end..pair[1].start]
                    .iter()
                    .all(|v| v[0] - SWAY > 1.)
            );
        }
        let mut fallthrough = Vec::new();
        groups.draw(&view, start..end, &mut budget, |r| fallthrough.push(r));
        assert_eq!(fallthrough, vec![start..end]);
    }

    #[test]
    fn walk_culls_behind_the_eye_but_keeps_intersecting_crowns() {
        let view = Camera::walker();
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1024., 606.));
        let frustum = Frustum::new(view.matrix(screen));
        let at = Vec3A::from(view.focus);
        let mut packet = Packet {
            level: Detail::Full,
            low: at + Vec3A::new(-1., -1., -6.),
            high: at + Vec3A::new(1., 1., -4.),
            root: Vec2::ZERO,
            fades: 0..1,
        };
        assert!(frustum.contains(&packet));
        packet.low.z += 10.;
        packet.high.z += 10.;
        assert!(!frustum.contains(&packet));
        packet.low.z -= 10.;
        assert!(frustum.contains(&packet));
        for (z, w) in [(0., 1.), (9., 1.), (15., 0.), (20., 0.)] {
            let fades = [Fade {
                level: Some(Detail::Middle),
                band: Band {
                    end: 15.,
                    span: f32::INFINITY,
                    close: false,
                },
                lower: 3..6,
            }];
            let blend = packet.blend(&fades, 0..3, Some(Eye::walker(vec2(0., z))));
            assert_eq!(
                if blend.primary.start == 0 {
                    blend.coverage
                } else {
                    0.
                },
                w
            );
        }
    }

    // Compare the actual vertex bytes *and* signed weights of both draws
    // using the live eye. A dominant-mesh length check alone misses a
    // change in branch placement, an omitted lower level or a weight jump.
    #[test]
    fn rebuilding_a_walk_never_changes_visible_plant_geometry_at_the_same_eye() {
        let catalog = Catalog::embedded();
        for (name, file) in [
            ("native", include_str!("../../data/scenarios/native.json")),
            ("lagoon", include_str!("../../data/scenarios/lagoon.json")),
            ("tineo", include_str!("../../data/scenarios/tineo.json")),
            ("pocket", include_str!("../../data/scenarios/pocket.json")),
        ] {
            let design = serde_json::from_str::<Design>(file).unwrap();
            let park = design.park;
            let mut plan = Plan::default();
            plan.sync(&park, &catalog);
            for (laptop, economy) in [(false, false), (true, false), (true, true)] {
                let mut builder = Builder::default();
                let mut current = Arc::new(Scene::default());
                let mut build = |x, z| {
                    let scope = Scope {
                        walk: true,
                        near: true,
                        laptop,
                        economy,
                        radius: 100.,
                        center: vec3(x, 0., z),
                        ..Default::default()
                    };
                    builder.update(
                        &mut current,
                        &park,
                        &catalog,
                        &plan,
                        scope,
                        Season::Spring,
                        design.year.unwrap(),
                        None,
                    );
                    current.clone()
                };
                let a = build(2.42, 8.35);
                let b = build(1.02, 6.35);
                assert_eq!(a.draw_list.packets.len(), b.draw_list.packets.len());
                for (i, p) in a.draw_list.packets.iter().enumerate() {
                    let j = if i < park.items.len() {
                        i
                    } else {
                        let plant = a.generated[i - park.items.len()];
                        park.items.len() + b.generated.iter().position(|q| *q == plant).unwrap()
                    };
                    assert_eq!(b.draw_list.packets[j].root, p.root);
                    for eye in [vec2(2.42, 8.35), vec2(1.02, 6.35), vec2(1.45, 7.92)] {
                        let parts = |s: &Scene, k: usize| {
                            let mut v = Vec::new();
                            s.draw_list.draw_item(
                                k,
                                s.items[k].clone(),
                                Some(Eye::walker(eye)),
                                |r, w| v.push((r, w)),
                            );
                            v
                        };
                        let first = parts(&a, i);
                        let second = parts(&b, j);
                        assert_eq!(first.len(), second.len(), "{name} {laptop} at {:?}", p.root);
                        for ((ra, wa), (rb, wb)) in first.into_iter().zip(second) {
                            assert_eq!(wa, wb);
                            assert!(
                                a.mesh.vertices[ra] == b.mesh.vertices[rb],
                                "{name} {laptop} changed a branch at {:?}",
                                p.root
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn two_transitions_can_fit_in_one_walk_snapshot_in_either_direction() {
        let p = Packet {
            level: Detail::Full,
            low: Vec3A::ZERO,
            high: Vec3A::ONE,
            root: Vec2::ZERO,
            fades: 0..2,
        };
        let mut fades = [
            Fade {
                level: Some(Detail::Middle),
                band: Band {
                    end: 2.4,
                    span: f32::INFINITY,
                    close: false,
                },
                lower: 3..6,
            },
            Fade {
                level: Some(Detail::Far),
                band: Band {
                    end: 5.2,
                    span: f32::INFINITY,
                    close: false,
                },
                lower: 6..9,
            },
        ];
        for (end, visible) in [(9, 1.), (6, 0.)] {
            fades[1].lower = 6..end;
            let weights = |cm: i32| {
                let mut weights = [0.; 3];
                let eye = vec2(cm as f32 * 0.01, 0.);
                p.blend(&fades, 0..3, Some(Eye::walker(eye))).draw(|r, w| {
                    assert!(w != 0. && w.abs() <= 1.);
                    weights[r.start / 3] = if w < 0. { 1. + w } else { w };
                });
                weights
            };
            assert_eq!(weights(0), [1., 0., 0.]);
            assert_eq!(weights(260), [0., 1., 0.]);
            assert_eq!(weights(530), [0., 0., visible]);
            let mut prev = weights(0);
            for cm in (0..=550).chain((0..550).rev()) {
                let w = weights(cm);
                let sum = w.iter().sum::<f32>();
                if visible > 0. || cm <= 310 {
                    assert!((sum - 1.).abs() < 1e-6);
                }
                assert!(w.into_iter().zip(prev).all(|(a, b)| (a - b).abs() < 0.0161));
                prev = w;
            }
        }
    }

    #[test]
    fn woodland_walk_reuses_exact_ranges_and_holds_detail_across_rebuilds() {
        let park =
            serde_json::from_str::<Design>(include_str!("../../data/scenarios/arrayanes.json"))
                .unwrap()
                .park;
        let catalog = Catalog::embedded();
        let mut plan = Plan::default();
        plan.sync(&park, &catalog);
        // Off the boardwalk, among the generated trees of the isthmus.
        for laptop in [false, true] {
            let mut builder = Builder::default();
            let mut current = Arc::new(Scene::default());
            let center = vec3(-35., 0., -16.);
            let scope = Scope {
                walk: true,
                near: true,
                laptop,
                radius: 100.,
                center,
                ..Default::default()
            };
            builder.update(
                &mut current,
                &park,
                &catalog,
                &plan,
                scope,
                Season::Autumn,
                16.,
                None,
            );
            assert_eq!(builder.walk_center(center + vec3(2., 1.6, 0.)), center);
            let next = builder.walk_center(center + vec3(2.3, 1.6, 0.));
            assert_ne!(next, center);
            let prior = current.clone();
            builder.update(
                &mut current,
                &park,
                &catalog,
                &plan,
                Scope {
                    center: next,
                    ..scope
                },
                Season::Autumn,
                16.,
                None,
            );
            let scene = Arc::get_mut(&mut current).unwrap();
            DrawList::reuse(scene, &prior);
            assert!(scene.draw_list.source.ptr_eq(&Arc::downgrade(&prior)));
            let mut last = 0;
            for (from, to) in &scene.draw_list.copies {
                assert!(last <= to.start);
                assert_eq!(
                    prior.mesh.vertices[*from..*from + to.len()],
                    scene.mesh.vertices[to.clone()]
                );
                last = to.end;
            }
            let eye = vec2(next.x, next.z);
            let mut overlapping = 0;
            for (i, p) in prior.draw_list.packets.iter().enumerate() {
                if p.root.distance(eye) > 16. {
                    continue;
                }
                let j = scene
                    .draw_list
                    .packets
                    .iter()
                    .position(|q| q.root == p.root)
                    .unwrap();
                let a = prior
                    .draw_list
                    .pick_range(i, Eye::walker(eye), prior.items[i].clone());
                let b = scene
                    .draw_list
                    .pick_range(j, Eye::walker(eye), scene.items[j].clone());
                assert_eq!(a.len(), b.len(), "mesh changed at {:?}", p.root);
                overlapping += 1;
            }
            assert!(overlapping > 30);
            let cam = Camera {
                focus: next.with_y(1.63),
                ..Camera::walker()
            };
            let r = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1024., 606.));
            let mut total = 0;
            scene.draw_list.draw(
                scene,
                cam.matrix(r),
                Some(Eye::walker(eye)),
                |range, coverage| {
                    assert!(range.end <= scene.mesh.vertices.len());
                    assert!(coverage.abs() <= 1.);
                    total += range.len();
                },
            );
            assert!(total > 0 && total < scene.mesh.vertices.len() / 2);
        }
    }
}
