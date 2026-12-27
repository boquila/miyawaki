//! Plan the set of meshes a walking camera can reach before the next
//! rebuild. Both the visibility budget and the blend belong to the plant.
//! The snapshot centre only decides which of those meshes to keep resident.
use super::{Detail, Scope};
use crate::{
    catalog::{Catalog, Group},
    park::Park,
    planting::{Plan, Plant},
};
use glam::Vec2;
use std::{collections::HashMap, f32::consts::PI};

// The normal refresh comes at 2.25 m. Allow another 75 cm while the
// background worker prepares the next part of the walk.
pub(super) const PAD: f32 = 3.;

pub(super) struct Transition {
    pub index: usize,
    pub band: [f32; 2],
    pub next: Option<Detail>,
}

struct Resident<'a> {
    index: usize,
    distance: f32,
    transitions: &'a mut Vec<Transition>,
}

impl Resident<'_> {
    // At most two levels are visible at the eye. A dense planting can
    // require three in memory when the buffer spans both transitions.
    fn choose(&mut self, mut detail: Detail, changes: &[(f32, Option<Detail>)]) -> Option<Detail> {
        for &(end, next) in changes {
            let start = end * 0.61;
            if end <= 0. || self.distance >= end + PAD {
                detail = next?;
            } else if self.distance + PAD > start {
                self.transitions.push(Transition {
                    index: self.index,
                    band: [start, end],
                    next,
                });
            } else {
                break;
            }
        }
        Some(detail)
    }
}

fn reach(laptop: bool) -> (f32, f32) {
    if laptop { (10., 33.) } else { (15., 46.) }
}

// Use a different seed stream from planted positions and species choice.
// Small offsets break up a row of transitions without changing their order.
fn stagger(seed: u32) -> f32 {
    let v = seed.wrapping_mul(0x9e3779b9);
    0.90 + 0.10 * (v >> 8) as f32 / 16_777_216.
}

pub(super) struct Patch {
    near: f32,
    mid: f32,
    detailed: f32,
    distant: f32,
}

impl Patch {
    pub fn new(park: &Park, plan: &Plan, scope: Scope) -> Vec<Self> {
        if !scope.walk {
            return vec![];
        }
        let (near, mid) = reach(scope.laptop);
        let (full, medium, far) = if scope.laptop {
            (39, 460, 14_000.)
        } else {
            (75, 1200, 40_000.)
        };
        let compact = plan.plants.len() <= medium;
        park.patches
            .iter()
            .map(|p| {
                let n = plan.plants.len() as f32;
                let density = p.recipe.density.max(0.001);
                let budget = |count: usize| (count as f32 / (PI * density)).sqrt() - PAD;
                let near = if plan.plants.len() <= full {
                    near
                } else {
                    // In a small park most of the disk falls outside the bed.
                    let extra = if compact && !scope.laptop && density <= 0.8 {
                        PAD
                    } else {
                        0.
                    };
                    (budget(full) + extra).clamp(2.4, near)
                };
                let mid = if compact {
                    mid
                } else {
                    budget(medium).clamp(5.2, mid)
                };
                // Very dense area recipes can exceed the near budget in the
                // padding alone. Promote a stable subset there. No camera rank
                // or changing visible population enters either sampling decision.
                let expected = |radius: f32| n.min(PI * radius * radius * density).max(1.);
                let detailed = if compact && density <= 0.8 {
                    1.
                } else {
                    (full as f32 / expected(near + PAD)).min(1.)
                };
                let distant = (far / expected(scope.radius)).min(1.);
                Self {
                    near,
                    mid,
                    detailed,
                    distant,
                }
            })
            .collect()
    }

    pub fn plant(
        &self,
        plant: Plant,
        index: usize,
        distance: f32,
        transitions: &mut Vec<Transition>,
    ) -> Option<Detail> {
        let factor = stagger(plant.seed);
        let near = if plant.seed as f32 / u32::MAX as f32 <= self.detailed {
            self.near * factor
        } else {
            0.
        };
        let far = (plant.seed.rotate_left(13) as f32 / u32::MAX as f32 <= self.distant)
            .then_some(Detail::Proxy(false));
        Resident {
            index,
            distance,
            transitions,
        }
        .choose(
            Detail::Full(false),
            &[(near, Some(Detail::Proxy(true))), (self.mid * factor, far)],
        )
    }
}

pub(super) fn manual(
    park: &Park,
    cat: &Catalog,
    scope: Scope,
    transitions: &mut Vec<Transition>,
) -> Vec<Detail> {
    if !scope.walk {
        return vec![];
    }
    let keep = if scope.laptop {
        park.site.scale() == 1. && park.items.len() <= 32
    } else {
        (park.site.scale() == 1. && park.items.len() <= 384)
            || (park.items.len() <= 24 && park.site.width.hypot(park.site.depth) <= 70.)
    };
    let (near, mid) = reach(scope.laptop);
    let budget = if keep {
        [6, 8, 12]
    } else if scope.laptop {
        [24, 12, 24]
    } else {
        [42, 16, 32]
    };
    let mut groups = [Vec::new(), Vec::new(), Vec::new()];
    let mut manual = vec![Detail::Full(false); park.items.len()];
    let eye = Vec2::new(scope.center.x, scope.center.z);
    for (index, item) in park.items.iter().enumerate() {
        let Some(s) = cat.get(&item.id) else { continue };
        let group = match s.group {
            Group::Tree => 0,
            Group::Shrub => 1,
            Group::Flower => 2,
        };
        let at = Vec2::new(item.x, item.z);
        groups[group].push((index, at));
    }
    let mut neighbors = Vec::new();
    for (layer, group) in groups.iter().enumerate() {
        let limit = budget[layer];
        let reach = if keep { [9., 6., 5.][layer] } else { near };
        let mut cells = HashMap::new();
        for &(index, root) in group {
            let distance = root.distance(eye);
            let scale = stagger(park.items[index].seed);
            // Measure crowding around this root, never around the moving
            // camera. A flower bed cannot displace a foreground tree.
            let mut radius = reach;
            if group.len() > limit {
                // Manual placements can be coincident. Bound promotions
                // within a fixed patch of land even in that degenerate case.
                // Use planting order so moving the eye never changes a tie.
                let cell = (root / 5.).floor().as_ivec2();
                let n = cells.entry(cell).or_insert(0);
                *n += 1;
                if *n > limit {
                    radius = 0.;
                } else if distance < reach + PAD {
                    neighbors.clear();
                    neighbors.extend(group.iter().map(|&(_, p)| p.distance_squared(root)));
                    let (_, edge, _) = neighbors.select_nth_unstable_by(limit, f32::total_cmp);
                    radius = (edge.sqrt() - PAD * 0.65).clamp(2.4, reach);
                }
            }
            let mut resident = Resident {
                index,
                distance,
                transitions,
            };
            manual[index] = if keep && scope.laptop {
                Detail::Full(false)
            } else if keep {
                resident
                    .choose(
                        Detail::Full(true),
                        &[(radius * scale, Some(Detail::Full(false)))],
                    )
                    .unwrap()
            } else {
                resident
                    .choose(
                        Detail::Full(false),
                        &[
                            (radius * scale, Some(Detail::Proxy(true))),
                            (mid * scale, Some(Detail::Proxy(false))),
                        ],
                    )
                    .unwrap()
            };
        }
    }
    transitions.sort_by_key(|step| step.index);
    manual
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coincident_placements_get_the_same_bounded_promotions_from_either_side() {
        let cat = Catalog::embedded();
        let mut park = Park::empty();
        for _ in 0..2048 {
            park.add("arrayan", 0., 0., 0.);
        }
        park.add("chilco", 1., 0., 0.);
        for laptop in [false, true] {
            let promoted = |x| {
                let mut transitions = vec![];
                let levels = manual(
                    &park,
                    &cat,
                    Scope {
                        center: glam::vec3(x, 0., 0.),
                        walk: true,
                        laptop,
                        ..Default::default()
                    },
                    &mut transitions,
                );
                assert_eq!(levels.len(), park.items.len());
                assert!(matches!(levels.last(), Some(Detail::Full(_))));
                levels
                    .into_iter()
                    .enumerate()
                    .filter_map(|(i, d)| matches!(d, Detail::Full(_)).then_some(i))
                    .collect::<Vec<_>>()
            };
            let left = promoted(-1.3);
            assert_eq!(left.len(), if laptop { 25 } else { 43 });
            assert_eq!(left, promoted(1.3));
        }
    }
}
