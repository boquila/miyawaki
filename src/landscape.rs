//! Choose detail by visible ground extent. Never turn a large rule into
//! hundreds of thousands of full procedural meshes or undo records.
use crate::{
    camera::Camera,
    catalog::{Catalog, Group},
    mesh::{Mesh, Scene},
    models,
    planting::{Plan, Plant, Site},
};
use glam::{Vec3, vec3};
use std::sync::Arc;

mod builder;
pub(crate) mod walk;
pub use builder::Builder;

#[derive(Clone, Copy, PartialEq, Default)]
pub struct Scope {
    pub center: Vec3,
    pub radius: f32,
    pub walk: bool,
    pub near: bool,
    pub laptop: bool,
    pub people: Option<(Vec3, f32)>,
}
impl Scope {
    pub fn new(cam: Camera, r: egui::Rect, site: Site, count: usize) -> Self {
        let near = cam.walk || cam.zoom >= 1.6;
        if count <= 180 && site.scale() == 1. && !near {
            return Self::default();
        }
        let radius = if cam.walk {
            100.
        } else {
            let h = cam.height(r);
            let span = 0.5 * h * r.aspect_ratio().hypot(1. / cam.tilt.sin()) + 12. / cam.tilt.tan();
            (span * 1.12 + 5.).log2().ceil().exp2()
        };
        let step = if near {
            2.
        } else {
            (radius / 15.).clamp(2., 40.)
        };
        let center = vec3(
            (cam.focus.x / step).round(),
            0.,
            (cam.focus.z / step).round(),
        ) * step;
        Self {
            center,
            radius,
            walk: cam.walk,
            near,
            laptop: false,
            people: None,
        }
    }
}
// Reserve detail for each stratum so a bed of flowers cannot crowd out trees.
#[derive(Default)]
pub(crate) struct DetailBudget([usize; 3]);
impl DetailBudget {
    pub fn take(&mut self, group: Group, distance_sq: f32) -> bool {
        let (index, limit, reach) = match group {
            Group::Tree => (0, 4, 9.0_f32),
            Group::Shrub => (1, 4, 6.0),
            Group::Flower => (2, 6, 5.0),
        };
        if self.0[index] >= limit || distance_sq > reach * reach {
            return false;
        }
        self.0[index] += 1;
        true
    }
}
#[derive(Clone, Copy)]
enum Detail {
    Full(bool),
    Proxy(bool),
}

/// Age and season change appearance but not the visible set or the order used
/// for picking. Retain the selected instances instead of rescanning every plant.
struct Layout {
    scope: Scope,
    grass: Arc<Vec<[f32; 4]>>,
    sampled: bool,
    plants: Arc<Vec<Plant>>,
    details: Vec<Detail>,
    bands: Vec<walk::Bands>,
}

impl Layout {
    fn new(plan: &Plan, cat: &Catalog, scope: Scope, park: &crate::park::Park) -> Self {
        let mut visible: Vec<_> = plan
            .plants
            .iter()
            .filter_map(|plant| {
                let d =
                    (plant.at[0] - scope.center.x).powi(2) + (plant.at[1] - scope.center.z).powi(2);
                (scope.radius == 0. || d <= scope.radius.powi(2)).then_some((d, *plant))
            })
            .collect();
        let detailed = if scope.walk {
            if scope.laptop { 39 } else { 75 }
        } else if scope.radius <= 64. {
            if scope.laptop { 20 } else { 165 }
        } else {
            0
        };
        let medium = if scope.walk || scope.radius <= 128. {
            if scope.laptop { 460 } else { 1200 }
        } else {
            0
        };
        let bands: Vec<_> = park
            .patches
            .iter()
            .map(|p| {
                let mut bands = walk::Bands::patch(p.recipe.density, scope.laptop);
                // Compact gardens needn't fall back to distant silhouettes
                // just because a small part of the planting is dense. Test
                // the entire plan, keeping the bands fixed as the eye moves.
                let (near, mid) = walk::reach(scope.laptop);
                if plan.plants.len() <= medium {
                    bands.mid = mid;
                    if !scope.laptop && p.recipe.density <= 0.8 {
                        // Small beds rarely cover the full disk used by the
                        // density estimate. Keep near stems detailed a little
                        // longer, still respecting the nearest-75 cap below.
                        bands.near = (bands.near + walk::PAD).min(near);
                    }
                }
                if plan.plants.len() <= detailed {
                    bands.near = near;
                }
                bands
            })
            .collect();
        let k = medium.min(visible.len());
        if k > 0 {
            if k < visible.len() {
                visible.select_nth_unstable_by(k, |a, b| a.0.total_cmp(&b.0));
            }
            visible[..k].sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
        }
        // Keep sparse trees and shrubs in mixed landscapes even when a meadow
        // or a high density grove has hundreds of thousands of individuals.
        let mut totals = vec![0usize; plan.counts.len()];
        for (_, plant) in &visible {
            totals[plant.patch] += 1;
        }
        let share = if scope.laptop { 7000 } else { 20000 };
        let min_share = share / totals.len().max(1);
        let retain = (share as f32 / visible.len().max(1) as f32).min(1.);
        let fractions: Vec<_> = totals
            .iter()
            .map(|n| (min_share as f32 / (*n).max(1) as f32 + retain).min(1.))
            .collect();
        let mut budget = DetailBudget::default();
        let mut plants = Vec::with_capacity(visible.len().min(42_000));
        let mut details = Vec::with_capacity(plants.capacity());
        let mut sampled = false;
        for (index, (d, plant)) in visible.into_iter().enumerate() {
            let close = (!scope.laptop && scope.radius == 0.)
                || (index < detailed
                    && (!scope.walk || d < (bands[plant.patch].near + walk::PAD).powi(2)));
            let mid =
                index < medium && (!scope.walk || d < (bands[plant.patch].mid + walk::PAD).powi(2));
            if !mid && !close && (plant.seed as f32 / u32::MAX as f32) > fractions[plant.patch] {
                sampled = true;
                continue;
            }
            let detail = if close {
                Detail::Full(
                    scope.near
                        && !scope.laptop
                        && !scope.walk
                        && budget.take(cat.plants[plant.species].group, d),
                )
            } else {
                Detail::Proxy(mid)
            };
            plants.push(plant);
            details.push(detail);
        }
        Self {
            scope,
            grass: if scope.walk && !scope.laptop {
                Arc::new(crate::terrain::grass(park, scope.center))
            } else {
                Default::default()
            },
            sampled,
            plants: Arc::new(plants),
            details,
            bands,
        }
    }

    fn draw(
        &self,
        scene: &mut Scene,
        cat: &Catalog,
        year: f32,
        scratch: &mut crate::mesh::Scratch,
    ) {
        let scope = self.scope;
        if scene.site.scale() > 1. || scope.walk {
            scene.shadow_extent = if scope.walk {
                38.
            } else {
                scope
                    .radius
                    .min(scene.site.x().hypot(scene.site.z()) + scope.center.length() + 8.)
                    .max(19.)
            };
            scene.shadow_center = scope.center;
        }
        scene.sampled = self.sampled;
        // Share the immutable picking list across all ages of this layout.
        scene.generated = self.plants.clone();
        scene.grass = self.grass.clone();
        let crowns = scene.crowns.clone();
        // Mature trees retain more annual wood. Gradually switch the outer
        // part of the foreground to the middle detail level on large sites.
        // Keep close studies, picking indices and the underlying stand intact.
        let detailed = (165. / (1. + (year - 10.).max(0.) * 0.12)) as usize;
        let draw = |mesh: &mut Mesh, i: usize, &plant: &Plant| {
            let start = mesh.vertices.len();
            let detail = match self.details[i] {
                Detail::Full(false)
                    if scope.radius > 0.
                        && i >= detailed
                        && cat.plants[plant.species].group == Group::Tree =>
                {
                    Detail::Proxy(true)
                }
                level => level,
            };
            mesh.woodland = scope.walk;
            match detail {
                Detail::Full(close) => {
                    mesh.close = close;
                    mesh.generated(plant, cat, year);
                    mesh.close = false;
                }
                Detail::Proxy(mid) => models::proxy(
                    mesh,
                    vec3(plant.at[0], 0., plant.at[1]),
                    &cat.plants[plant.species],
                    year,
                    plant.seed,
                    mid,
                ),
            }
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
