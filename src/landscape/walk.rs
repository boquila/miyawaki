//! Camera-independent packets for a walking snapshot. Keep both meshes
//! resident across each transition, then choose coverage at the actual eye.
use super::{Detail, Scope};
use crate::{catalog::Catalog, mesh::Scene, models, park::Park};
use glam::{Mat4, Vec2, Vec3A, Vec4, vec2, vec3};
use rayon::prelude::*;
use std::{
    ops::Range,
    sync::{Arc, Weak},
};

// The camera can move 2.25 m before requesting a fresh snapshot. The
// extra 75 cm allow time for background construction during a fast walk.
pub(super) const PAD: f32 = 3.;

#[derive(Clone, Copy)]
pub(super) struct Bands {
    pub near: f32,
    pub mid: f32,
}

impl Bands {
    pub fn patch(density: f32, laptop: bool) -> Self {
        // End each transition before the nearest-N safety cap. Derive
        // distances from the recipe, never from the current camera rank.
        let (near, mid) = reach(laptop);
        let budget =
            |count: f32| (count / (std::f32::consts::PI * density.max(0.001))).sqrt() - PAD;
        Self {
            near: near.min(budget(if laptop { 31. } else { 58. })).max(1.6),
            mid: mid.min(budget(if laptop { 390. } else { 1000. })).max(4.8),
        }
    }
}
pub(super) fn reach(laptop: bool) -> (f32, f32) {
    if laptop { (10., 33.) } else { (15., 46.) }
}

// Hand-placed focal plants in small gardens can stay in their original
// shape for the entire walk. Don't cross-fade a specimen into a different
// branching pattern if we can keep all of them resident.
pub(crate) fn keep_manual(park: &Park, laptop: bool) -> bool {
    park.site.scale() == 1.
        || (!laptop && park.items.len() <= 24 && park.site.width.hypot(park.site.depth) <= 70.)
}

pub(crate) fn full_radius(scope: Scope) -> f32 {
    reach(scope.laptop).0 + PAD
}

pub(crate) fn middle_radius(scope: Scope) -> f32 {
    reach(scope.laptop).1 + PAD
}

#[derive(Default)]
pub(crate) struct Walk {
    packets: Vec<Packet>,
    start: usize,
    pub source: Weak<Scene>,
    // Previous vertex offset, destination range. Only large byte-identical
    // runs are worth a device copy. Gaps stream in one upload each.
    pub copies: Vec<(usize, Range<usize>)>,
}

struct Packet {
    low: Vec3A,
    high: Vec3A,
    root: Vec2,
    coarse: Range<usize>,
    fade: [f32; 2],
}

impl Packet {
    fn coverage(&self, eye: Vec2) -> f32 {
        if self.coarse.is_empty() {
            return 1.;
        }
        let [near, far] = self.fade;
        let x = ((eye.distance(self.root) - near) / (far - near)).clamp(0., 1.);
        1. - x * x * (3. - 2. * x)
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
        self.0
            .iter()
            .all(|&(n, d, mask)| n.dot(Vec3A::select(mask, p.high, p.low)) + d >= -0.001)
    }
}

impl Walk {
    pub(super) fn build(scene: &mut Scene, park: &Park, cat: &Catalog, layout: &super::Layout) {
        let scope = scene.scope;
        if !scope.walk {
            return;
        }
        let (near, mid) = reach(scope.laptop);
        let manual_lod = !keep_manual(park, scope.laptop);
        let mut packets = Vec::with_capacity(scene.items.len());
        let mut mesh = crate::mesh::Mesh::new(scene.mesh.season);
        mesh.woodland = true;
        for i in 0..scene.items.len() {
            let (at, species, seed, detail) = if let Some(item) = park.items.get(i) {
                let at = [item.x, item.z];
                let d = item.center().distance_squared(scope.center);
                let detail = if scene.manual_proxy[i] {
                    Detail::Proxy(d < middle_radius(scope).powi(2))
                } else {
                    Detail::Full(false)
                };
                (at, cat.get(&item.id), item.seed, detail)
            } else {
                let j = i - park.items.len();
                let plant = scene.generated[j];
                (
                    plant.at,
                    Some(&cat.plants[plant.species]),
                    plant.seed,
                    layout.details[j],
                )
            };
            let root = Vec2::from(at);
            let d = root.distance(vec2(scope.center.x, scope.center.z));
            let Bands { near, mid } = if i < park.items.len() {
                Bands { near, mid }
            } else {
                layout.bands[scene.generated[i - park.items.len()].patch]
            };
            let (fade, lower) = match detail {
                Detail::Full(_) => ([near * 0.71, near], true),
                Detail::Proxy(true) => ([mid * 0.68, mid], false),
                Detail::Proxy(false) => ([0., 0.], false),
            };
            let start = scene.mesh.vertices.len();
            if let Some(s) = species
                && d >= fade[0] - PAD
                && d <= fade[1] + PAD
                && fade[1] > 0.
                && (i >= park.items.len() || manual_lod)
            {
                mesh.vertices.clear();
                models::proxy(
                    &mut mesh,
                    vec3(at[0], 0., at[1]),
                    s,
                    scene.year,
                    seed,
                    lower,
                );
                let crown = if i < park.items.len() {
                    scene.crowns.manual(i)
                } else {
                    scene
                        .crowns
                        .generated(scene.generated[i - park.items.len()])
                };
                crown.shape(&mut mesh.vertices, at);
                scene.mesh.vertices.extend_from_slice(&mesh.vertices);
            }
            packets.push(Packet {
                root,
                fade,
                coarse: start..scene.mesh.vertices.len(),
                low: Vec3A::splat(f32::INFINITY),
                high: Vec3A::splat(f32::NEG_INFINITY),
            });
        }
        let vertices = &scene.mesh.vertices;
        packets
            .par_iter_mut()
            .zip(&scene.items)
            .for_each(|(packet, range)| {
                for v in vertices[range.clone()]
                    .iter()
                    .chain(&vertices[packet.coarse.clone()])
                {
                    let point = Vec3A::new(v[0], v[1], v[2]);
                    packet.low = packet.low.min(point);
                    packet.high = packet.high.max(point);
                }
            });
        scene.walk = Self {
            packets,
            copies: Vec::new(),
            source: Weak::new(),
            start: scene.items.first().map_or(vertices.len(), |r| r.start),
        };
    }

    pub(super) fn reuse(scene: &mut Scene, previous: &Arc<Scene>) {
        use std::collections::HashMap;
        if previous.walk.packets.is_empty()
            || scene.walk.packets.is_empty()
            || previous.year != scene.year
            || previous.mesh.season != scene.mesh.season
        {
            return;
        }
        let key = |p: &Packet| (p.root.x.to_bits(), p.root.y.to_bits());
        let index: HashMap<_, _> = previous
            .walk
            .packets
            .iter()
            .zip(&previous.items)
            .filter(|(_, r)| r.len() >= 1024)
            .map(|(p, r)| (key(p), r))
            .collect();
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
        compare(0..previous.walk.start, 0..scene.walk.start);
        for (packet, dst) in scene.walk.packets.iter().zip(&scene.items) {
            if dst.len() >= 1024
                && let Some(src) = index.get(&key(packet))
            {
                compare((*src).clone(), dst.clone());
            }
        }
        if copies.iter().map(|(_, r)| r.len()).sum::<usize>() > scene.mesh.vertices.len() / 4 {
            scene.walk.source = Arc::downgrade(previous);
            scene.walk.copies = copies;
        }
    }

    pub(crate) fn pick_range(&self, index: usize, eye: Vec2, full: Range<usize>) -> Range<usize> {
        let Some(p) = self.packets.get(index) else {
            return full;
        };
        if p.root.distance_squared(eye) > 95. * 95. {
            return 0..0;
        }
        if p.coverage(eye) < 0.5 {
            p.coarse.clone()
        } else {
            full
        }
    }

    /// The signed threshold gives the two draws complementary screen samples.
    /// Merge neighbouring opaque ranges to bound driver overhead in dense beds.
    pub(crate) fn draw(
        &self,
        scene: &Scene,
        matrix: Mat4,
        eye: Option<Vec2>,
        mut draw: impl FnMut(Range<usize>, f32),
    ) {
        if self.packets.is_empty() {
            draw(scene.ground_end..scene.mesh.vertices.len(), 1.);
            return;
        }
        let frustum = Frustum::new(matrix);
        let mut run = scene.ground_end..self.start;
        for (packet, range) in self.packets.iter().zip(&scene.items) {
            if range.is_empty() || !frustum.contains(packet) {
                continue;
            }
            let coverage = eye.map_or(1., |p| packet.coverage(p));
            if coverage == 1. && range.start == run.end {
                run.end = range.end;
                continue;
            }
            if !run.is_empty() {
                draw(run, 1.);
            }
            if coverage == 1. {
                run = range.clone();
            } else {
                if coverage > 0. {
                    draw(range.clone(), coverage);
                }
                draw(
                    packet.coarse.clone(),
                    if coverage == 0. { 1. } else { -coverage },
                );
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
    use crate::{
        camera::Camera, catalog::Season, landscape::Builder, park::Design, planting::Plan,
    };

    #[test]
    fn walk_culls_behind_the_eye_but_keeps_intersecting_crowns() {
        let view = Camera::walker();
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1024., 606.));
        let frustum = Frustum::new(view.matrix(screen));
        let at = Vec3A::from(view.focus);
        let mut packet = Packet {
            low: at + Vec3A::new(-1., -1., -6.),
            high: at + Vec3A::new(1., 1., -4.),
            root: Vec2::ZERO,
            coarse: 3..6,
            fade: [10., 15.],
        };
        assert!(frustum.contains(&packet));
        packet.low.z += 10.;
        packet.high.z += 10.;
        assert!(!frustum.contains(&packet));
        packet.low.z -= 10.;
        assert!(frustum.contains(&packet));
        for (z, w) in [(0., 1.), (10., 1.), (12.5, 0.5), (15., 0.), (20., 0.)] {
            assert_eq!(packet.coverage(vec2(0., z)), w);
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
            Walk::reuse(scene, &prior);
            assert!(scene.walk.source.ptr_eq(&Arc::downgrade(&prior)));
            let mut last = 0;
            for (from, to) in &scene.walk.copies {
                assert!(last <= to.start);
                assert_eq!(
                    prior.mesh.vertices[*from..*from + to.len()],
                    scene.mesh.vertices[to.clone()]
                );
                last = to.end;
            }
            let eye = vec2(next.x, next.z);
            let mut overlapping = 0;
            for (i, p) in prior.walk.packets.iter().enumerate() {
                if p.root.distance(eye) > 16. {
                    continue;
                }
                let j = scene
                    .walk
                    .packets
                    .iter()
                    .position(|q| q.root == p.root)
                    .unwrap();
                let a = prior.walk.pick_range(i, eye, prior.items[i].clone());
                let b = scene.walk.pick_range(j, eye, scene.items[j].clone());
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
            scene
                .walk
                .draw(scene, cam.matrix(r), Some(eye), |range, coverage| {
                    assert!(range.end <= scene.mesh.vertices.len());
                    assert!(coverage.abs() <= 1.);
                    total += range.len();
                });
            assert!(total > 0 && total < scene.mesh.vertices.len() / 2);
        }
    }
}
