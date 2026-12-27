//! Choose detail by visible ground extent. Never turn a large rule into
//! hundreds of thousands of full procedural meshes or undo records.
use crate::{
    camera::Camera,
    catalog::Catalog,
    mesh::{Mesh, Scene},
    models,
    park::Park,
    planting::{Plan, Plant},
};
use glam::{Vec2, Vec3, vec3};
use std::sync::Arc;

mod builder;
pub(crate) mod draw;
mod lod;
pub use builder::Builder;

#[derive(Clone, Copy, PartialEq, Default)]
pub struct Scope {
    pub center: Vec3,
    pub radius: f32,
    /// Camera travel from the wide end of an off-centre scroll to the
    /// narrow end, in ground coordinates. Other views use one centre.
    pub(crate) sweep: Vec2,
    pub walk: bool,
    pub near: bool,
    pub laptop: bool,
    /// Use the smaller plant budget on a Laptop view.
    pub economy: bool,
    /// Override the preset's ground vegetation in Walk.
    pub grass: Option<bool>,
    pub people: Option<(Vec3, f32)>,
}
/// Continuous inputs used when drawing and picking. Snapshot selection uses
/// a padded, quantized Scope so it can be reused between frames.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) struct Eye {
    pub at: Vec2,
    pub span: f32,
    pub zoom: f32,
}
impl Eye {
    pub fn walker(at: Vec2) -> Self {
        Self {
            at,
            span: 0.,
            zoom: 1.,
        }
    }
    pub fn new(cam: Camera, r: egui::Rect) -> Self {
        let at = Vec2::new(cam.focus.x, cam.focus.z);
        if cam.walk {
            return Self::walker(at);
        }
        let h = cam.height(r);
        let half = 0.5 * h * r.aspect_ratio().hypot(1. / cam.tilt.sin()) + 12. / cam.tilt.tan();
        Self {
            at,
            span: half * 1.12 + 5.,
            zoom: cam.zoom,
        }
    }
}
impl Scope {
    fn economical(self) -> bool {
        self.laptop && self.economy
    }

    fn walk_grass(self) -> bool {
        self.walk && self.grass.unwrap_or(!self.laptop)
    }

    fn same_quality(self, other: Self) -> bool {
        self.laptop == other.laptop && self.economy == other.economy && self.grass == other.grass
    }

    // Put the lower preload edge of each zoom band on the detail
    // cutoffs. Otherwise a wide view just beyond a cutoff can still
    // rebuild thousands of hidden branches on every growth tick.
    const ZOOM_MARGIN: f32 = 1.09;
    // At a fixed pointer, zooming also pans. Cover the next small stretch
    // of that path while a new band is being built. Both endpoints snap
    // to the same grid so the path survives a reversal or a change of speed.
    const SCROLL_MARGIN: f32 = 1.20;
    const SCROLL_GRID: f32 = 2.;

    fn minimum_span(radius: f32) -> f32 {
        radius / Self::ZOOM_MARGIN * 2_f32.powf(-0.25)
    }

    fn scroll_range(radius: f32) -> (f32, f32) {
        (
            Self::minimum_span(radius) / Self::SCROLL_MARGIN,
            radius * Self::ZOOM_MARGIN * Self::SCROLL_MARGIN,
        )
    }

    fn midpoint(self) -> Vec3 {
        self.center + vec3(self.sweep.x, 0., self.sweep.y) * 0.5
    }

    fn footprint(self) -> Vec3 {
        if self.sweep == Vec2::ZERO {
            return self.center;
        }
        // The extra endpoints prepare *detail*. Centre the outer disk on
        // the widest actual view in the band, before extrapolating past it.
        let (small, large) = Self::scroll_range(self.radius);
        let t = (large - self.radius * Self::ZOOM_MARGIN) / (large - small);
        self.center + vec3(self.sweep.x, 0., self.sweep.y) * t
    }

    fn step(radius: f32, near: bool) -> f32 {
        if near {
            2.
        } else {
            (radius / 15.).clamp(2., 40.)
        }
    }

    pub fn new(cam: Camera, r: egui::Rect, park: &Park, plan: &Plan) -> Self {
        Self::for_eye(cam, r, park, plan, Eye::new(cam, r), None)
    }

    fn for_eye(
        cam: Camera,
        r: egui::Rect,
        park: &Park,
        plan: &Plan,
        eye: Eye,
        previous: Option<Eye>,
    ) -> Self {
        // A large planting can take several frames to prepare. Request the
        // next band early, but keep the current eye inside the overlap even
        // if the motion stops or reverses. Painting and picking use the real eye.
        let last = previous.unwrap_or(eye);
        let radius = if cam.walk {
            100.
        } else {
            let scale = (1. + 3. * (eye.span / last.span - 1.))
                .clamp(1. / Self::ZOOM_MARGIN, Self::ZOOM_MARGIN);
            let span = eye.span * scale / Self::ZOOM_MARGIN;
            ((span.log2() * 4.).ceil() * 0.25).exp2() * Self::ZOOM_MARGIN
        };
        // Bring in close foliage with the first band that can show it.
        // An independent zoom threshold can restart that same build halfway
        // through a fast scroll, just as the first close leaves become visible.
        let near = cam.walk
            || Self::minimum_span(radius)
                < Eye::new(
                    Camera {
                        zoom: lod::CLOSE_ZOOM,
                        ..cam
                    },
                    r,
                )
                .span;
        if !near
            && park.site.scale() == 1.
            && plan.plants.len() <= lod::SMALL_PATCH
            && park.items.len() <= lod::SMALL_MANUAL
        {
            return Self::default();
        }
        let step = Self::step(radius, near);
        let snap = |p: Vec2| (p / step).round() * step;
        let padding = lod::overhead_padding(step);
        let travel = eye.at - last.at;
        let delta = eye.span - last.span;
        // An orthographic zoom about the pointer moves the focus linearly
        // with ground span. Ignore tiny deltas, nearly centred scrolls and
        // simultaneous drags faster than a pointer at the corner could cause.
        let anchored = !near
            && eye.zoom != last.zoom
            && delta.abs() > 0.001 * radius
            && travel.length_squared() <= delta * delta
            && travel.length_squared() > delta * delta * 0.01;
        let (center, sweep) = if anchored {
            let at = |span: f32| {
                let p = eye.at + travel * ((span - eye.span) / delta);
                (p / Self::SCROLL_GRID).round() * Self::SCROLL_GRID
            };
            let (small, large) = Self::scroll_range(radius);
            let start = at(large);
            (start, at(small) - start)
        } else {
            let center = [3., 2., 1.]
                .into_iter()
                .map(|frames| snap(eye.at + travel * frames))
                .find(|at| at.distance_squared(eye.at) <= padding * padding)
                .unwrap_or_else(|| snap(eye.at));
            (center, Vec2::ZERO)
        };
        Self {
            center: vec3(center.x, 0., center.y),
            radius,
            sweep,
            walk: cam.walk,
            near,
            laptop: false,
            economy: false,
            grass: None,
            people: None,
        }
    }
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Detail {
    Close,
    Full,
    Middle,
    Far,
}

impl Detail {
    fn draw(self, mesh: &mut Mesh, plant: Plant, cat: &Catalog, year: f32, walk: bool) {
        mesh.woodland = walk;
        mesh.close = self == Self::Close;
        match self {
            Self::Close | Self::Full => mesh.generated(plant, cat, year),
            Self::Middle | Self::Far => models::proxy(
                mesh,
                vec3(plant.at[0], 0., plant.at[1]),
                &cat.plants[plant.species],
                year,
                plant.seed,
                self == Self::Middle,
            ),
        }
    }
}

/// Age and season change appearance but not the visible set or the order used
/// for picking. Retain the selected instances instead of rescanning every plant.
pub(crate) struct Layout {
    pub(crate) scope: Scope,
    pub(crate) manual: Vec<Detail>,
    grass: Arc<Vec<[f32; 4]>>,
    sampled: bool,
    plants: Arc<Vec<Plant>>,
    details: Vec<Detail>,
    transitions: Vec<lod::Transition>,
}

impl Layout {
    pub(crate) fn new(plan: &Plan, cat: &Catalog, scope: Scope, park: &crate::park::Park) -> Self {
        let patches = lod::Patch::new(park, plan, scope);
        let mut sampled = false;
        let outer = scope.footprint();
        // Keep the outside corners covered as a fast scroll reaches the
        // widest view. Only the coarse perimeter needs the extra margin.
        let radius = if scope.sweep != Vec2::ZERO && scope.radius >= 128. {
            scope.radius * Scope::ZOOM_MARGIN
        } else {
            scope.radius
        };
        let mut visible: Vec<_> = plan
            .plants
            .iter()
            .filter_map(|plant| {
                let distance = |p: Vec3| (plant.at[0] - p.x).powi(2) + (plant.at[1] - p.z).powi(2);
                if radius != 0. && distance(outer) > radius.powi(2) {
                    return None;
                }
                // Cull by projected size before allocating and partitioning
                // candidates. A single patch can contain 600,000 stems.
                let patch = &patches[plant.patch];
                if (!scope.walk && !patch.visible(plant.seed))
                    || (scope.walk
                        && scope.economical()
                        && !patch.walk_visible(plant.seed, distance(scope.center)))
                {
                    sampled = true;
                    return None;
                }
                Some((distance(scope.center), *plant))
            })
            .collect();
        let mut transitions = Vec::new();
        let manual = lod::manual(park, cat, scope, &mut transitions);
        let (_, medium, _) = lod::patch_budget(scope);
        // Distance ordering only distributes the foreground jobs. Neither
        // the set of plants nor the blend weights depend on this rank.
        let k = medium.min(visible.len());
        if k > 0 {
            if k < visible.len() {
                visible.select_nth_unstable_by(k, |a, b| a.0.total_cmp(&b.0));
            }
            visible[..k].sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
        }
        let mut plants = Vec::with_capacity(visible.len().min(42_000));
        let mut details = Vec::with_capacity(plants.capacity());
        for (d, plant) in visible {
            let Some(detail) = patches[plant.patch].plant(
                plant,
                cat.plants[plant.species].group,
                manual.len() + plants.len(),
                d.sqrt(),
                &mut transitions,
            ) else {
                sampled = true;
                continue;
            };
            plants.push(plant);
            details.push(detail);
        }
        Self {
            scope,
            grass: if scope.walk_grass() {
                Arc::new(crate::terrain::grass(park, scope.center))
            } else {
                Default::default()
            },
            sampled,
            plants: Arc::new(plants),
            details,
            manual,
            transitions,
        }
    }

    fn draw(
        &self,
        scene: &mut Scene,
        cat: &Catalog,
        year: f32,
        scratch: &mut crate::mesh::Scratch,
        cache: Option<&draw::PlantCache>,
    ) {
        let scope = self.scope;
        scene.sampled = self.sampled;
        // Share the immutable picking list across all ages of this layout.
        scene.generated = self.plants.clone();
        scene.grass = self.grass.clone();
        let crowns = scene.crowns.clone();
        let draw = |mesh: &mut Mesh, i: usize, &plant: &Plant| {
            if let Some(vertices) = cache.and_then(|c| c.vertices(plant, self.details[i])) {
                mesh.vertices.extend_from_slice(vertices);
                return;
            }
            let start = mesh.vertices.len();
            self.details[i].draw(mesh, plant, cat, year, scope.walk);
            crowns
                .generated(plant)
                .shape(&mut mesh.vertices[start..], plant.at);
        };
        // The high-detail models are at the front of the list. Split them up
        // finely, then process distant plants in longer strips.
        let foreground = self
            .plants
            .len()
            .min(if scope.radius == 0. { 180 } else { 165 });
        let (near, far) = self.plants.split_at(foreground);
        scene.append_batches(&mut scratch.near, near, 1, draw);
        scene.append_batches(&mut scratch.far, far, 64, |mesh, i, plant| {
            draw(mesh, i + foreground, plant)
        });
    }
}
