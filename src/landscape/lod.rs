//! Distance and projected-size bands. A snapshot only decides which meshes
//! to have ready. Every draw and pick evaluates the same continuous weights.
use super::{Detail, Eye, Scope};
use crate::{
    catalog::{Catalog, Group},
    park::Park,
    planting::{Plan, Plant},
};
use glam::Vec2;
use std::{collections::HashMap, f32::consts::PI};

pub(super) const CLOSE_ZOOM: f32 = 1.6;
pub(super) const SMALL_PATCH: usize = 180;
pub(super) const SMALL_MANUAL: usize = 384;
// A walk refreshes after 2.25 m. Allow another 75 cm while the background
// worker prepares the next part of the walk.
const PAD: f32 = 3.;
const ALWAYS: f32 = f32::INFINITY;
const MIDDLE_SPAN: f32 = 128.;
const FAR_MARGIN: f32 = 1.14;

pub(super) fn overhead_padding(step: f32) -> f32 {
    // Half a diagonal for grid rounding, plus room for a moving camera.
    (step * 0.71 + 0.75).max(PAD)
}

#[derive(Clone, Copy)]
pub(super) struct Band {
    pub end: f32,
    pub span: f32,
    pub close: bool,
}
impl Band {
    pub fn coverage(self, distance: f32, eye: Eye) -> f32 {
        let x = (distance / self.end - 0.61) / 0.39;
        let x = if eye.span > 0. {
            // Increasing the projected ground span or moving the focal
            // point away from a plant can each make a lower mesh sufficient.
            let scale = eye.span / self.span;
            let scale = if self.close {
                scale.max(CLOSE_ZOOM / eye.zoom)
            } else {
                scale
            };
            x.max((scale - 0.75) * 4.)
        } else {
            x
        }
        .clamp(0., 1.);
        1. - x * x * (3. - 2. * x)
    }
}

pub(super) struct Transition {
    pub index: usize,
    pub band: Band,
    pub next: Option<Detail>,
}

// In the overhead view Scope::new rounds the span up to a quarter-octave.
// In Walk there is no projected-size cutoff or dependence on lens zoom.
#[derive(Clone, Copy)]
struct Window {
    center: Vec2,
    sweep: Vec2,
    padding: f32,
    span: f32,
    minimum: f32,
    close: bool,
}

impl Window {
    fn new(scope: Scope) -> Self {
        if scope.walk {
            Self {
                center: Vec2::ZERO,
                sweep: Vec2::ZERO,
                padding: PAD,
                span: 0.,
                minimum: 0.,
                close: true,
            }
        } else if scope.sweep != Vec2::ZERO {
            let (minimum, span) = Scope::scroll_range(scope.radius);
            Self {
                center: Vec2::new(scope.center.x, scope.center.z),
                sweep: scope.sweep,
                // Half a diagonal for rounding and room for small pointer drift.
                padding: Scope::SCROLL_GRID,
                span,
                minimum,
                close: false,
            }
        } else {
            let minimum = Scope::minimum_span(scope.radius);
            Self {
                center: Vec2::ZERO,
                sweep: Vec2::ZERO,
                padding: overhead_padding(Scope::step(scope.radius, scope.near)),
                // Preload just across both edges of the quarter-octave.
                // The live camera can still be zooming while we build.
                span: scope.radius * Scope::ZOOM_MARGIN,
                // Before the first scroll event there is no direction to
                // predict. Keep a little more of the coarse canopy resident,
                // stopping at the first band that would need real branches.
                minimum: if minimum > MIDDLE_SPAN {
                    (minimum / FAR_MARGIN).max(MIDDLE_SPAN)
                } else {
                    minimum
                },
                close: scope.near,
            }
        }
    }

    // For a fixed pointer the ground track is a segment. A level can only
    // contribute on the part of it where the projected size is large enough.
    // A broad disk around the whole path can load thousands of hidden shoots.
    fn nearest(self, at: Vec2, distance: f32, cutoff: f32) -> f32 {
        if self.sweep == Vec2::ZERO {
            return distance;
        }
        let offset = at - self.center;
        let t = offset.dot(self.sweep) / self.sweep.length_squared();
        let start = ((self.span - cutoff) / (self.span - self.minimum)).clamp(0., 1.);
        (offset - self.sweep * t.clamp(start, 1.)).length()
    }

    fn choose(
        self,
        index: usize,
        (at, distance): (Vec2, f32),
        mut detail: Detail,
        changes: &[(f32, f32, Option<Detail>)],
        transitions: &mut Vec<Transition>,
    ) -> Option<Detail> {
        let first = transitions.len();
        let mut current = detail;
        for &(end, span, next) in changes {
            let close = current == Detail::Close;
            if end <= 0.
                || self.minimum >= span
                || (close && !self.close)
                || (end.is_finite() && self.nearest(at, distance, span) >= end + self.padding)
            {
                current = next?;
                debug_assert_eq!(first, transitions.len());
                detail = current;
            } else if self.span > span * 0.75
                || distance + self.padding > end * 0.61
                || (self.sweep != Vec2::ZERO
                    && end.is_finite()
                    && (at - self.center - self.sweep).length() + self.padding > end * 0.61)
                || (self.span > 0. && close)
            {
                transitions.push(Transition {
                    index,
                    band: Band { end, span, close },
                    next,
                });
                current = next.unwrap_or(current);
            } else {
                break;
            }
        }
        // The first resident mesh supplies the regular picking range. An
        // empty destination is a fade to no visible geometry in a sampled stand.
        Some(detail)
    }
}

// Keep the level-of-detail calculation inside the area the worker
// prepared. The projection and pointer still follow the live camera.
pub(super) fn covered(scope: Scope, mut eye: Eye) -> Eye {
    if scope.walk || scope.radius == 0. {
        return eye;
    }
    let window = Window::new(scope);
    eye.span = eye.span.clamp(window.minimum, window.span);
    if !scope.near {
        eye.zoom = eye.zoom.min(CLOSE_ZOOM);
    }
    let center = if scope.sweep == Vec2::ZERO {
        Vec2::new(scope.center.x, scope.center.z)
    } else {
        let t = (window.span - eye.span) / (window.span - window.minimum);
        window.center + t * window.sweep
    };
    let delta = eye.at - center;
    if delta.length_squared() > window.padding * window.padding {
        eye.at = center + delta.normalize() * window.padding;
    }
    eye
}

fn reach(scope: Scope) -> (f32, f32) {
    if scope.economical() {
        // Keep small gardens inside the middle tier. A shorter far cutoff
        // would make whole beds blend two meshes at walking distances.
        (7., 33.)
    } else if scope.laptop {
        (10., 33.)
    } else {
        (15., 46.)
    }
}

// Keep the same continuous bands on every preset. Spend the smallest
// budget on plants beside the walker before filling in distant stands.
pub(super) fn patch_budget(scope: Scope) -> (usize, usize, f32) {
    if scope.economical() {
        (if scope.walk { 24 } else { 8 }, 220, 4_800.)
    } else if scope.laptop {
        (if scope.walk { 39 } else { 20 }, 460, 14_000.)
    } else {
        (if scope.walk { 75 } else { 85 }, 1200, 40_000.)
    }
}

fn layer(group: Group) -> usize {
    match group {
        Group::Tree => 0,
        Group::Shrub => 1,
        Group::Flower => 2,
    }
}

// Use a different seed stream from planted positions and species choice.
// Small offsets break up a row of transitions without changing their order.
fn stagger(seed: u32) -> f32 {
    let v = seed.wrapping_mul(0x9e3779b9);
    0.90 + 0.10 * (v >> 8) as f32 / 16_777_216.
}

fn far_rank(seed: u32) -> f32 {
    seed.rotate_left(13) as f32 / u32::MAX as f32
}

pub(super) struct Patch {
    window: Window,
    walk: bool,
    laptop: bool,
    near: f32,
    mid: f32,
    detailed: f32,
    distant: f32,
    extent: f32,
    density: f32,
    compact: bool,
}

impl Patch {
    pub fn new(park: &Park, plan: &Plan, scope: Scope) -> Vec<Self> {
        let (near, mid) = reach(scope);
        let (full, medium, far) = patch_budget(scope);
        let compact = plan.plants.len() <= medium;
        let window = Window::new(scope);
        // Reserve half the distant budget across non-empty patches. Small
        // stands remain visible even beside a site-wide dense meadow. Count
        // the complete planting so panning cannot reshuffle distant stems.
        let totals: Vec<_> = plan
            .counts
            .iter()
            .map(|c| c.iter().sum::<usize>() as f32)
            .collect();
        let per_patch = far * 0.5 / totals.iter().filter(|&&n| n > 0.).count().max(1) as f32;
        let reserved = totals.iter().map(|&n| n.min(per_patch)).sum::<f32>();
        let total = plan.plants.len() as f32;
        let share = ((far - reserved) / (total - reserved).max(1.)).min(1.);
        park.patches
            .iter()
            .zip(totals)
            .map(|(p, n)| {
                let density = p.recipe.density.max(0.001);
                let budget = |count: usize| (count as f32 / (PI * density)).sqrt() - PAD;
                let near = if plan.plants.len() <= full {
                    near
                } else {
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
                // In a dense area even the padding can contain more stems than
                // the foreground target. Promote a deterministic subset.
                let expected = |radius: f32| total.min(PI * radius * radius * density).max(1.);
                let detailed = if compact && density <= 0.8 {
                    1.
                } else {
                    (full as f32 / expected(near + PAD)).min(1.)
                };
                let fraction = if n <= per_patch {
                    1.
                } else {
                    share + (1. - share) * per_patch / n
                };
                let distant = if scope.walk {
                    fraction.max(far / expected(scope.radius))
                } else {
                    fraction
                };
                Self {
                    window,
                    walk: scope.walk,
                    laptop: scope.laptop,
                    near,
                    mid,
                    detailed,
                    distant,
                    density,
                    extent: far / (PI * density),
                    compact: !scope.walk
                        && park.site.scale() == 1.
                        && plan.plants.len() <= SMALL_PATCH,
                }
            })
            .collect()
    }

    // Every stem has a stable projected-size cutoff. Use the same rule
    // before sorting and when setting up the fade to an empty destination.
    fn far_end(&self, rank: f32) -> f32 {
        if rank <= self.distant {
            ALWAYS
        } else {
            (self.extent / rank).sqrt() * FAR_MARGIN
        }
    }

    pub fn visible(&self, seed: u32) -> bool {
        self.window.minimum < self.far_end(far_rank(seed))
    }

    pub fn walk_visible(&self, seed: u32, distance_sq: f32) -> bool {
        // The middle band is staggered inward. Outside its widest padded
        // edge only the fixed distant sample can ever have a mesh.
        distance_sq <= (self.mid + PAD).powi(2) || far_rank(seed) <= self.distant
    }

    pub fn plant(
        &self,
        plant: Plant,
        group: Group,
        index: usize,
        distance: f32,
        transitions: &mut Vec<Transition>,
    ) -> Option<Detail> {
        let distance = (Vec2::from(plant.at), distance);
        let far_rank = far_rank(plant.seed);
        let factor = stagger(plant.seed);
        let near = if plant.seed as f32 / u32::MAX as f32 <= self.detailed {
            self.near * factor
        } else {
            0.
        };
        if self.walk {
            let far = (far_rank <= self.distant).then_some(Detail::Far);
            return self.window.choose(
                index,
                distance,
                Detail::Full,
                &[
                    (near, ALWAYS, Some(Detail::Middle)),
                    (self.mid * factor, ALWAYS, far),
                ],
                transitions,
            );
        }

        // Give each distant plant its own zoom cutoff instead of changing
        // the sample of an entire forest every time the view doubles.
        let far_end = self.far_end(far_rank);
        if self.window.minimum >= far_end {
            return None;
        }
        let mid_end = MIDDLE_SPAN.min(far_end * 0.75);
        let full_end = 64_f32.min(mid_end * 0.75);
        let range = [6.5_f32, 4., 3.][layer(group)].min(near * 0.6);
        let count = self.density * PI * (range + PAD).powi(2);
        let close = if self.laptop || plant.seed as f32 / u32::MAX as f32 * count > 10. {
            0.
        } else {
            range
        };
        if self.compact {
            if self.laptop {
                return Some(Detail::Middle);
            }
            return self.window.choose(
                index,
                distance,
                Detail::Close,
                &[(close, ALWAYS, Some(Detail::Full))],
                transitions,
            );
        }
        self.window.choose(
            index,
            distance,
            Detail::Close,
            &[
                (close, full_end * 0.75, Some(Detail::Full)),
                (near, full_end, Some(Detail::Middle)),
                (self.mid * factor, mid_end, Some(Detail::Far)),
                (ALWAYS, far_end, None),
            ],
            transitions,
        )
    }
}
pub(super) fn manual(
    park: &Park,
    cat: &Catalog,
    scope: Scope,
    transitions: &mut Vec<Transition>,
) -> Vec<Detail> {
    let count = park.items.len();
    let garden = park.site.scale() == 1.;
    let keep = if scope.laptop {
        !scope.economy && (garden || !scope.walk) && count <= 32
    } else {
        (!scope.walk || garden) && count <= SMALL_MANUAL
            || (count <= 24 && park.site.width.hypot(park.site.depth) <= 70.)
    };
    let mut manual = vec![Detail::Full; count];
    if keep && (scope.laptop || !scope.near) {
        return manual;
    }
    if !scope.walk && garden && scope.laptop {
        // The entire garden fits in the overview. A fixed set of full
        // models keeps detail stable through camera motion and new planting.
        let budget = if scope.economy { [4, 2, 4] } else { [24, 0, 0] };
        let mut placed = [0; 3];
        for (index, item) in park.items.iter().enumerate() {
            let Some(s) = cat.get(&item.id) else { continue };
            let i = layer(s.group);
            placed[i] += 1;
            if placed[i] > budget[i] {
                manual[index] = Detail::Middle;
            }
        }
        return manual;
    }
    let (near, mid) = reach(scope);
    let budget = if keep {
        [6, 8, 12]
    } else if scope.economical() {
        [8, 6, 10]
    } else if scope.laptop {
        [24, 12, 24]
    } else {
        [42, 16, 32]
    };
    let window = Window::new(scope);
    let mut groups = [Vec::new(), Vec::new(), Vec::new()];
    let eye = Vec2::new(scope.center.x, scope.center.z);
    for (index, item) in park.items.iter().enumerate() {
        let Some(s) = cat.get(&item.id) else { continue };
        groups[layer(s.group)].push((index, Vec2::new(item.x, item.z)));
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
                } else if window.nearest(root, distance, ALWAYS) < reach + window.padding {
                    neighbors.clear();
                    neighbors.extend(group.iter().map(|&(_, p)| p.distance_squared(root)));
                    let (_, edge, _) = neighbors.select_nth_unstable_by(limit, f32::total_cmp);
                    radius = (edge.sqrt() - PAD * 0.65).clamp(2.4, reach);
                }
            }
            manual[index] = if keep {
                window.choose(
                    index,
                    (root, distance),
                    Detail::Close,
                    &[(radius * scale, ALWAYS, Some(Detail::Full))],
                    transitions,
                )
            } else {
                window.choose(
                    index,
                    (root, distance),
                    Detail::Full,
                    &[
                        (radius * scale, 64., Some(Detail::Middle)),
                        (mid * scale, MIDDLE_SPAN, Some(Detail::Far)),
                    ],
                    transitions,
                )
            }
            .expect("a placed plant always has a mesh");
        }
    }
    transitions.sort_by_key(|step| step.index);
    manual
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{camera::Camera, landscape::Builder};

    #[test]
    fn a_scroll_away_from_the_centre_covers_the_ground_under_the_cursor() {
        let mut park = Park::empty();
        park.site.width = 500.;
        park.site.depth = 400.;
        let plan = Plan::default();
        let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(2244., 1278.));
        for (u, v, yaw, tilt) in [(0.84, 0.25, 0., 0.83), (0.19, 0.80, 0.54, 0.63)] {
            let mut builder = Builder::default();
            let first = Camera {
                zoom: 0.15,
                yaw,
                tilt,
                ..Camera::default()
            };
            let cursor = egui::pos2(u * rect.width(), v * rect.height());
            let anchor = first.ground(rect, cursor);
            let mut previous = Scope::default();
            let mut reused = 0;
            for step in (0..=90).chain((0..90).rev()) {
                let mut cam = Camera {
                    zoom: first.zoom * (3.2 / first.zoom).powf(step as f32 / 90.),
                    ..first
                };
                cam.focus += (anchor - cam.ground(rect, cursor)).with_y(0.);
                let eye = Eye::new(cam, rect);
                let scope = builder.scope(cam, rect, &park, &plan, true);
                let window = Window::new(scope);
                assert!((window.minimum..=window.span).contains(&eye.span));
                if scope.sweep != Vec2::ZERO {
                    assert!(window.nearest(eye.at, 0., eye.span) <= window.padding);
                    for corner in [
                        rect.left_top(),
                        rect.right_top(),
                        rect.left_bottom(),
                        rect.right_bottom(),
                    ] {
                        assert!(
                            scope.footprint().distance(cam.ground(rect, corner)) < scope.radius
                        );
                    }
                    reused += usize::from(scope == previous);
                }
                previous = scope;
            }
            assert!(reused > 45);
        }
    }

    #[test]
    fn a_distant_crown_is_ready_before_its_branches_need_to_be_drawn() {
        let scope = Scope {
            radius: 197.31,
            ..Scope::default()
        };
        let window = Window::new(scope);
        assert!(window.minimum < 140.);
        assert!(window.minimum >= MIDDLE_SPAN);
        let changes = [
            (12., 64., Some(Detail::Middle)),
            (36., MIDDLE_SPAN, Some(Detail::Far)),
            (ALWAYS, 145., None),
        ];
        let mut transitions = vec![];
        let level = window.choose(
            0,
            (Vec2::ZERO, 0.),
            Detail::Full,
            &changes,
            &mut transitions,
        );
        assert_eq!(level, Some(Detail::Far));
        assert_eq!(transitions.len(), 1);
        assert_eq!(transitions[0].next, None);
    }

    #[test]
    fn branches_only_load_along_the_visible_part_of_a_zoom_path() {
        let window = Window {
            center: Vec2::ZERO,
            sweep: Vec2::new(40., 0.),
            padding: 2.,
            span: 124.,
            minimum: 44.,
            close: false,
        };
        // Full detail starts 75% along this path. A tree at the wide end
        // is already 30 m away by then, despite starting under the camera.
        assert_eq!(window.nearest(Vec2::ZERO, 0., 64.), 30.);
        assert_eq!(window.nearest(Vec2::new(35., 3.), 35., 64.), 3.);
        assert_eq!(window.nearest(Vec2::new(45., 0.), 45., 64.), 5.);
        let changes = [(12., 64., Some(Detail::Middle))];
        let detail =
            |at: Vec2| window.choose(0, (at, at.length()), Detail::Full, &changes, &mut vec![]);
        assert_eq!(detail(Vec2::ZERO), Some(Detail::Middle));
        assert_eq!(detail(Vec2::new(35., 3.)), Some(Detail::Full));
    }

    #[test]
    fn a_fast_pan_requests_the_next_cell_while_both_cover_the_eye() {
        let mut park = Park::empty();
        park.site.width = 500.;
        let plan = Plan::default();
        let mut builder = Builder::default();
        let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(2244., 1278.));
        let mut cam = Camera {
            zoom: 0.82,
            tilt: 0.83,
            ..Camera::default()
        };
        let mut early = 0;
        // Move at 48 m/s, reverse and stop. A last sudden jump must not
        // extrapolate beyond the ground that this camera can actually see.
        for i in (0..=60).chain((0..60).rev()).chain([0, 0, 240, 240]) {
            cam.focus.x = i as f32 * 0.8 - 24.;
            let eye = Eye::new(cam, rect);
            let scope = builder.scope(cam, rect, &park, &plan, true);
            let window = Window::new(scope);
            assert!((scope.center.x - eye.at.x).abs() <= window.padding);
            let ordinary = Scope::new(cam, rect, &park, &plan);
            if scope.center != ordinary.center {
                early += 1;
            }
        }
        assert!(early > 10);
        assert_eq!(
            builder.scope(cam, rect, &park, &plan, true).center,
            Scope::new(cam, rect, &park, &plan).center
        );
    }

    #[test]
    fn zoom_preloads_close_foliage_in_the_same_request_as_its_band() {
        let mut park = Park::empty();
        park.site.width = 500.;
        let plan = Plan::default();
        let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(2244., 1278.));
        let mut builder = Builder::default();
        let mut cam = Camera {
            tilt: 0.83,
            ..Camera::default()
        };
        let mut previous = Scope::default();
        let mut switches = 0;
        let mut early = 0;
        for i in (0..=90).chain((0..90).rev()) {
            cam.zoom = 0.15 * (3.2_f32 / 0.15).powf(i as f32 / 90.);
            let eye = Eye::new(cam, rect);
            let scope = builder.scope(cam, rect, &park, &plan, true);
            let window = Window::new(scope);
            assert!((window.minimum..=window.span).contains(&eye.span));
            assert!(eye.zoom <= CLOSE_ZOOM || scope.near);
            if scope.near != previous.near {
                switches += 1;
                assert_ne!(scope.radius, previous.radius);
            }
            if scope.radius != Scope::new(cam, rect, &park, &plan).radius {
                early += 1;
            }
            previous = scope;
        }
        assert_eq!(switches, 2);
        assert!(early > 10);
    }

    #[test]
    fn wide_overviews_skip_the_hidden_foreground_until_zoom_approaches_the_band() {
        let cat = Catalog::embedded();
        let design: crate::park::Design =
            serde_json::from_str(include_str!("../../data/scenarios/tineo.json")).unwrap();
        let mut plan = Plan::default();
        plan.sync(&design.park, &cat);
        let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(748., 606.));
        let mut camera = crate::camera::Camera::fit(design.park.site);
        camera.tilt = 0.83;
        let ready = |cam| {
            let scope = Scope::new(cam, rect, &design.park, &plan);
            let layout = super::super::Layout::new(&plan, &cat, scope, &design.park);
            layout.details.contains(&Detail::Full)
        };
        assert!(Eye::new(camera, rect).span > 64. * Scope::ZOOM_MARGIN);
        assert!(!ready(camera));
        camera.zoom *= 1.18;
        assert!(Eye::new(camera, rect).span > 64.);
        assert!(ready(camera));
    }

    #[test]
    fn crowded_manual_gardens_follow_the_view_before_the_close_zoom_threshold() {
        let mut park = Park::empty();
        let plan = Plan::default();
        let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(748., 606.));
        let camera = crate::camera::Camera::fit(park.site);
        assert_eq!(Scope::new(camera, rect, &park, &plan).radius, 0.);
        for _ in 0..=SMALL_MANUAL {
            park.add("arrayan", 0., 0., 0.);
        }
        assert!(Scope::new(camera, rect, &park, &plan).radius > 0.);
    }

    #[test]
    fn adjacent_overhead_snapshots_agree_when_panning_and_zooming() {
        let cat = Catalog::embedded();
        let design: crate::park::Design =
            serde_json::from_str(include_str!("../../data/scenarios/pocket.json")).unwrap();
        let park = design.park;
        let mut plan = Plan::default();
        plan.sync(&park, &cat);
        assert!(plan.plants.len() > 100);
        let level_at = |levels: &[Patch], p: Plant, distance: f32, eye: Eye| {
            let mut changes = vec![];
            let mut level =
                levels[p.patch].plant(p, cat.plants[p.species].group, 0, distance, &mut changes);
            for step in changes {
                let coverage = step.band.coverage(eye.at.length(), eye);
                if coverage > 0. {
                    return (
                        level,
                        coverage,
                        if coverage < 1. { step.next } else { None },
                    );
                }
                level = step.next;
            }
            (level, 1., None)
        };
        for (laptop, economy) in [(false, false), (true, false), (true, true)] {
            for span in [16_f32, 32., 64., 128., 256.] {
                let levels = |radius, near| {
                    Patch::new(
                        &park,
                        &plan,
                        Scope {
                            radius,
                            near,
                            laptop,
                            economy,
                            ..Default::default()
                        },
                    )
                };
                let a = levels(span, true);
                let b = levels(span * 2_f32.powf(0.25), false);
                for &p in plan.plants.iter() {
                    for d in [0_f32, 0.7, 1.1, 1.9, 2.4, 4., 7., 13., 23., 31., 45.] {
                        let eye = Eye {
                            at: Vec2::new(d, 0.),
                            span,
                            zoom: CLOSE_ZOOM * 0.9,
                        };
                        let x = level_at(&a, p, (d - 1.).abs(), eye);
                        let y = level_at(&b, p, d + 1.4, eye);
                        assert_eq!(x, y, "{laptop} at {d} m, span {span}");
                    }
                }
            }
        }
    }

    #[test]
    fn foreground_and_zoom_changes_never_step_a_whole_level_at_once() {
        let band = Band {
            end: 9.,
            span: 64.,
            close: true,
        };
        let mut eye = Eye {
            at: Vec2::ZERO,
            span: 24.,
            zoom: 1.,
        };
        assert_eq!(band.coverage(1., eye), 0.);
        let mut last = 0.;
        for i in 0..=120 {
            eye.zoom = 1. + i as f32 * 0.01;
            let next = band.coverage(1., eye);
            assert!((0.0..0.04).contains(&(next - last)));
            last = next;
        }
        assert_eq!(last, 1.);
        eye.span = 56.;
        assert_eq!(band.coverage(1., eye), 0.5);
        eye.span = 64.;
        assert_eq!(band.coverage(1., eye), 0.);
    }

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
                assert!(matches!(levels.last(), Some(Detail::Full)));
                levels
                    .into_iter()
                    .enumerate()
                    .filter_map(|(i, d)| matches!(d, Detail::Full).then_some(i))
                    .collect::<Vec<_>>()
            };
            let left = promoted(-1.3);
            assert_eq!(left.len(), if laptop { 25 } else { 43 });
            assert_eq!(left, promoted(1.3));
        }
    }
}
