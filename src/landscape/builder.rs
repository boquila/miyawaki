//! One immutable scene snapshot in flight. Successive animation ticks request
//! the newest age, never a backlog of obsolete frames.
use super::{
    Eye, Layout, Scope,
    draw::{DrawList, PlantCache},
    lod::SMALL_PATCH,
};
use crate::{
    camera::Camera,
    catalog::{Catalog, Season},
    mesh::{Scene, Scratch},
    park::Park,
    planting::Plan,
};
use std::sync::{Arc, mpsc};

struct Inputs {
    park: Park,
    catalog: Catalog,
    layout: std::sync::OnceLock<Layout>,
    stand: Arc<crate::crowns::Stand>,
    scope: Scope,
    plan: Plan,
    season: Season,
}

impl Inputs {
    // Called only for background navigation in an unchanged design. Edits,
    // including care settings and catalog reloads, build from scratch.
    fn can_copy_plants(&self, scene: &Scene, year: f32) -> bool {
        !self.scope.walk
            && !self.scope.laptop
            && !scene.scope.walk
            && self.scope.same_quality(scene.scope)
            && scene.year == year
            && scene.mesh.season == self.season
            && scene.generated.len() > SMALL_PATCH
            && scene.draw_list.blends()
            && scene.crowns.uses_stand(&self.stand)
    }

    fn build(&self, year: f32, scratch: &mut Scratch, previous: Option<&Scene>) -> Scene {
        let layout = self
            .layout
            .get_or_init(|| Layout::new(&self.plan, &self.catalog, self.scope, &self.park));
        let mut scene = Scene::build_reusing(
            &self.park,
            &self.catalog,
            year,
            self.season,
            layout,
            self.stand.frame(&self.catalog, year),
            scratch,
        );
        debug_assert!(previous.is_none_or(|old| self.can_copy_plants(old, year)));
        let cache = previous.map(PlantCache::new);
        layout.draw(&mut scene, &self.catalog, year, scratch, cache.as_ref());
        DrawList::build(
            &mut scene,
            &self.park,
            &self.catalog,
            layout,
            scratch,
            cache.as_ref(),
        );
        scene
    }
}

// On a slow worker the eye can cross a second grid line before the first
// request completes. Accept progress in either dimension without giving up
// ground in the other. Reversing direction must never resurrect a worse view.
fn advances(ready: Scope, displayed: Scope, target: Scope) -> bool {
    if target.walk
        || ready.walk
        || !ready.same_quality(target)
        || ready.people != target.people
        || (displayed.near == target.near && ready.near != target.near)
    {
        return false;
    }
    // At the start of a scroll the wide end can lie *behind* the current
    // view. Compare the centres of the covered paths to measure progress.
    let remaining = |s: Scope| {
        (
            s.midpoint().distance_squared(target.midpoint()),
            (s.radius - target.radius).abs(),
        )
    };
    let old = remaining(displayed);
    let new = remaining(ready);
    new.0 <= old.0 && new.1 <= old.1 && new != old
}

#[derive(Default)]
pub struct Builder {
    previous_overview: Option<Eye>,
    pub(crate) lod_eye: Option<Eye>,
    inputs: Option<Arc<Inputs>>,
    pending: Option<mpsc::Receiver<(Arc<Inputs>, Scene, Scratch)>>,
    scratch: Scratch,
}

fn present(current: &mut Arc<Scene>, scene: Scene, scratch: &mut Scratch) {
    let old = std::mem::replace(current, Arc::new(scene));
    // A dense overview can have both models of several million vertices
    // ready during a scroll. Recycle one buffer while the views stay large.
    let limit_mib = if !current.scope.walk && !current.scope.laptop {
        128
    } else {
        64
    };
    if let Ok(old) = Arc::try_unwrap(old)
        && old.mesh.vertices.capacity() * size_of::<crate::mesh::Vertex>()
            <= limit_mib * 1024 * 1024
        && old.mesh.vertices.capacity() <= current.mesh.vertices.len().saturating_mul(2)
    {
        scratch.vertices = old.mesh.vertices;
    }
}

impl Builder {
    /// If streaming falls behind, use the overlapping part of the two
    /// snapshots at the handoff. Then uncover the new branches over several
    /// draws. Normal movement within the resident area has no extra delay.
    pub(crate) fn settle_zoom(&mut self, previous: Scope, loaded: Scope) -> bool {
        use super::lod::covered;
        let last = self.lod_eye.take();
        let Some(eye) = self.previous_overview else {
            return false;
        };
        if loaded.walk || loaded.radius == 0. || !loaded.same_quality(previous) {
            return false;
        }
        let target = covered(loaded, eye);
        let mut shown = target;
        if let Some(from) = last {
            // Limit the retreat of the smallest detail band and the travel
            // of the foreground circle. The camera itself is never delayed.
            let delta = target.at - from.at;
            let step = (from.span * 0.024).clamp(0.5, 3.);
            if delta.length_squared() > step * step {
                shown.at = from.at + delta.normalize() * step;
            }
            shown.span = target.span.clamp(from.span * 0.94, from.span * 1.06);
            shown.zoom = target.zoom.clamp(from.zoom * 0.94, from.zoom * 1.06);
        }
        if loaded != previous && !previous.walk && previous.radius > 0. {
            shown = covered(previous, shown);
        }
        if shown != target {
            shown = covered(loaded, shown);
        }
        self.lod_eye = (shown != eye).then_some(shown);
        shown != target && (loaded != previous || self.lod_eye != last)
    }

    /// A one-off preview owns its inputs. Use the same layout, competition
    /// and mesh paths without cloning the design again for a persistent builder.
    pub(crate) fn snapshot(
        park: Park,
        catalog: Catalog,
        plan: Plan,
        scope: Scope,
        season: Season,
        year: f32,
    ) -> Scene {
        let stand = Arc::new(crate::crowns::Stand::new(&park, &plan, &catalog));
        Inputs {
            park,
            catalog,
            plan,
            scope,
            season,
            stand,
            layout: Default::default(),
        }
        .build(year, &mut Scratch::default(), None)
    }

    pub(crate) fn scope(
        &mut self,
        camera: Camera,
        rect: egui::Rect,
        park: &Park,
        plan: &Plan,
        live: bool,
    ) -> Scope {
        if camera.walk || !live {
            self.previous_overview = None;
            let mut scope = Scope::new(camera, rect, park, plan);
            if camera.walk {
                scope.center = self.walk_center(camera.focus);
            }
            return scope;
        }
        let eye = Eye::new(camera, rect);
        let previous = self.previous_overview.replace(eye);
        let requested = Scope::for_eye(camera, rect, park, plan, eye, previous);
        // Avoid spending the first few frames of a scroll rebuilding the
        // band already on screen. Leave the worker free for the next band.
        if requested.sweep != glam::Vec2::ZERO
            && let Some(input) = &self.inputs
        {
            let current = input.scope;
            let padding = super::lod::overhead_padding(Scope::step(current.radius, false));
            if !current.walk
                && !current.near
                && current.radius == requested.radius
                && current.sweep == glam::Vec2::ZERO
                && current.center.distance_squared(camera.focus.with_y(0.)) <= padding * padding
            {
                return Scope {
                    center: current.center,
                    sweep: glam::Vec2::ZERO,
                    ..requested
                };
            }
        }
        requested
    }

    // Keep the requested centre (including a pending worker) while the eye
    // stays in its buffer. Crossing a grid line cannot thrash two scenes.
    pub(crate) fn walk_center(&self, eye: glam::Vec3) -> glam::Vec3 {
        let eye = eye.with_y(0.);
        self.inputs
            .as_ref()
            .map(|s| s.scope)
            .filter(|s| s.walk && s.center.distance_squared(eye) <= 2.25 * 2.25)
            .map_or(eye, |s| s.center)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn update(
        &mut self,
        current: &mut Arc<Scene>,
        park: &Park,
        catalog: &Catalog,
        plan: &Plan,
        scope: Scope,
        season: Season,
        year: f32,
        repaint: Option<&egui::Context>,
    ) {
        let edited = self
            .inputs
            .as_ref()
            .is_none_or(|s| s.season != season || s.park != *park || !s.scope.same_quality(scope));
        if edited || self.inputs.as_ref().is_some_and(|s| s.scope != scope) {
            let stand = self
                .inputs
                .as_ref()
                .filter(|s| {
                    s.park.site == park.site
                        && s.park.items == park.items
                        && Arc::ptr_eq(&s.plan.plants, &plan.plants)
                })
                .map_or_else(
                    || Arc::new(crate::crowns::Stand::new(park, plan, catalog)),
                    |s| s.stand.clone(),
                );
            self.inputs = Some(Arc::new(Inputs {
                stand,
                park: park.clone(),
                catalog: catalog.clone(),
                layout: Default::default(),
                plan: plan.clone(),
                scope,
                season,
            }));
        }
        let input = self.inputs.as_ref().unwrap();
        let background = repaint.filter(|_| !edited && current.scope.walk == scope.walk);
        if let Some(rx) = &self.pending {
            let result = if background.is_some() {
                match rx.try_recv() {
                    Ok(result) => Some(result),
                    Err(mpsc::TryRecvError::Empty) => return,
                    Err(mpsc::TryRecvError::Disconnected) => None,
                }
            } else {
                // Pause, edits and export require the requested snapshot. Drain
                // the one worker before a replacement to bound peak memory.
                rx.recv().ok()
            };
            self.pending = None;
            if let Some((source, scene, scratch)) = result {
                let exact = Arc::ptr_eq(input, &source);
                let intermediate = !exact
                    && background.is_some()
                    && scene.year == year
                    && advances(scene.scope, current.scope, scope)
                    && Arc::ptr_eq(&input.stand, &source.stand)
                    && source.season == season
                    && source.park == *park;
                // Keep the worker's temporary batches even after a reversal.
                // Repeated allocation would delay the replacement again.
                self.scratch = scratch;
                if (exact && (background.is_some() || scene.year == year)) || intermediate {
                    present(current, scene, &mut self.scratch);
                }
            }
        }
        if !edited && current.scope == scope && current.year == year {
            return;
        }
        if edited || current.scope.walk != scope.walk {
            // Discard old batch capacities when the job distribution changes.
            self.scratch = Scratch::default();
        }
        if let Some(ctx) = background {
            let (send, recv) = mpsc::channel();
            self.pending = Some(recv);
            let source = input.clone();
            let ctx = ctx.clone();
            let mut scratch = std::mem::take(&mut self.scratch);
            let previous = ((scope.walk && current.year == year)
                || source.can_copy_plants(current, year))
            .then(|| current.clone());
            rayon::spawn(move || {
                let mut scene = source.build(
                    year,
                    &mut scratch,
                    previous.as_deref().filter(|_| !scope.walk),
                );
                if let Some(last) = previous
                    && scope.walk
                {
                    DrawList::reuse(&mut scene, &last);
                }
                if send.send((source, scene, scratch)).is_ok() {
                    ctx.request_repaint();
                }
            });
        } else {
            let mut scene = input.build(year, &mut self.scratch, None);
            // Synchronous navigation (including the measured walk) can
            // share the same verified buffer ranges as the worker.
            if !edited && scope.walk && current.scope.walk && current.year == year {
                DrawList::reuse(&mut scene, current);
            }
            present(current, scene, &mut self.scratch);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::vec3;

    fn overview(x: f32, radius: f32) -> Scope {
        Scope {
            center: vec3(x, 0., 0.),
            radius,
            ..Default::default()
        }
    }

    #[test]
    fn late_zoom_keeps_the_existing_model_on_arrival_and_unfolds_the_rest() {
        let mut builder = Builder::default();
        let wide = overview(0., 82.95909);
        let ready = Scope {
            center: vec3(-2., 0., 6.),
            sweep: glam::vec2(8., -18.),
            radius: 69.76,
            ..Default::default()
        };
        // The worker is twelve input ticks behind a scroll toward a tree.
        builder.previous_overview = Some(Eye {
            at: glam::vec2(4., -8.8),
            span: 54.29,
            zoom: 0.96,
        });
        assert!(!builder.settle_zoom(wide, wide));
        let before = builder.lod_eye.unwrap();
        assert!((before.span - 64.).abs() < 0.001);
        assert!(before.at.length() < 5.);
        assert!(!builder.settle_zoom(wide, wide));
        assert!(builder.settle_zoom(wide, ready));
        let handoff = builder.lod_eye.unwrap();
        assert!((before.at - handoff.at).length() < 0.01);
        assert_eq!(before.span, handoff.span);
        let mut steps = 0;
        while builder.settle_zoom(ready, ready) {
            steps += 1;
            let eye = builder.lod_eye.unwrap();
            assert!(eye.span < before.span && eye.span >= 54.29);
            assert!(steps < 10);
        }
        assert!(steps > 0);
        assert!(builder.lod_eye.is_none());
        // Synchronous picking, exports and Walk always reset the blend.
        builder.settle_zoom(wide, wide);
        builder.previous_overview = None;
        assert!(!builder.settle_zoom(wide, ready));
        assert!(builder.lod_eye.is_none());
    }

    #[test]
    fn a_path_can_advance_even_when_its_wide_end_starts_behind_the_camera() {
        let displayed = overview(0., 197.);
        let ready = Scope {
            sweep: glam::vec2(32., 0.),
            ..overview(-3., 166.)
        };
        assert!(advances(ready, displayed, overview(15., 140.)));
        assert!(!advances(ready, displayed, overview(-15., 140.)));
    }

    #[test]
    fn a_superseded_job_must_get_closer_without_undoing_a_pan_or_zoom() {
        let start = overview(0., 64.);
        let target = overview(8., 32.);
        let ready = overview(4., 48.);
        assert!(advances(ready, start, target));
        assert!(advances(overview(4., 64.), start, target));
        assert!(advances(overview(0., 48.), start, target));
        assert!(!advances(ready, start, overview(-8., 32.)));
        assert!(!advances(ready, start, overview(8., 96.)));
        assert!(!advances(ready, start, start));
        assert!(!advances(
            Scope {
                near: true,
                ..ready
            },
            start,
            target
        ));
        assert!(!advances(
            Scope {
                laptop: true,
                ..ready
            },
            start,
            target
        ));
        assert!(!advances(
            Scope {
                walk: true,
                ..ready
            },
            start,
            target
        ));
    }

    #[test]
    fn a_slow_worker_can_advance_during_a_drag_and_edits_still_take_priority() {
        let cat = Catalog::embedded();
        let mut park = Park::empty();
        let plan = Plan::default();
        let ctx = egui::Context::default();
        let mut builder = Builder::default();
        let mut scene = Arc::new(Scene::default());
        let update = |builder: &mut Builder, scene: &mut Arc<Scene>, park: &Park, x| {
            builder.update(
                scene,
                park,
                &cat,
                &plan,
                overview(x, 64.),
                Season::Spring,
                6.,
                Some(&ctx),
            );
        };
        update(&mut builder, &mut scene, &park, 0.);
        update(&mut builder, &mut scene, &park, 4.);
        assert_eq!(scene.scope.center.x, 0.);
        // Deliver the result for 4 m on the frame that already wants 8 m,
        // independently of the speed of the test machine.
        let ready = builder.pending.take().unwrap().recv().unwrap();
        let (send, receive) = mpsc::channel();
        assert!(send.send(ready).is_ok());
        builder.pending = Some(receive);
        update(&mut builder, &mut scene, &park, 8.);
        assert_eq!(scene.scope.center.x, 4.);
        assert!(builder.pending.is_some());
        park.add("quillay", 1., 0., 0.);
        update(&mut builder, &mut scene, &park, 12.);
        assert_eq!(scene.scope.center.x, 12.);
        assert_eq!(scene.items.len(), 1);
        assert!(builder.pending.is_none());
    }

    #[test]
    fn copying_an_overview_matches_regenerating_both_models_for_each_plant() {
        let catalog = Catalog::embedded();
        let design: crate::park::Design =
            serde_json::from_str(include_str!("../../data/scenarios/tineo.json")).unwrap();
        let park = design.park;
        let mut plan = Plan::default();
        plan.sync(&park, &catalog);
        let mut input = Inputs {
            stand: Arc::new(crate::crowns::Stand::new(&park, &plan, &catalog)),
            park,
            plan,
            catalog,
            layout: Default::default(),
            scope: overview(-4., 64.),
            season: Season::Spring,
        };
        let mut scratch = Scratch::default();
        let first = input.build(14., &mut scratch, None);
        input.layout.take();
        input.scope = overview(0., 48.);
        assert!(input.can_copy_plants(&first, 14.));
        let cached = input.build(14., &mut scratch, Some(&first));
        let fresh = input.build(14., &mut scratch, None);
        assert!(cached.mesh.vertices == fresh.mesh.vertices);
        assert_eq!(cached.items, fresh.items);
        assert_eq!(cached.generated, fresh.generated);
        let cache = PlantCache::new(&first);
        let layout = input.layout.get().unwrap();
        let hits = layout
            .plants
            .iter()
            .zip(&layout.details)
            .filter(|&(&p, &level)| cache.vertices(p, level).is_some())
            .count();
        assert!(hits > layout.plants.len() / 2);
        let mut moved = layout.plants[0];
        moved.at[0] += 0.5;
        assert!(cache.vertices(moved, layout.details[0]).is_none());
        assert!(!input.can_copy_plants(&first, 15.));
        input.season = Season::Winter;
        assert!(!input.can_copy_plants(&first, 14.));
        input.season = Season::Spring;
        input.stand = Arc::new(crate::crowns::Stand::new(
            &input.park,
            &input.plan,
            &input.catalog,
        ));
        assert!(!input.can_copy_plants(&first, 14.));
    }

    #[test]
    fn economy_switch_and_edits_preserve_every_manual_pick() {
        let catalog = Catalog::embedded();
        let mut park = Park::empty();
        for i in 0..48 {
            park.add(
                "arrayan",
                (i % 8) as f32 * 3. - 10.5,
                (i / 8) as f32 * 3. - 7.5,
                0.,
            );
        }
        let plan = Plan::default();
        let mut builder = Builder::default();
        let mut scene = Arc::new(Scene::default());
        let ctx = egui::Context::default();
        let camera = Camera::fit(park.site);
        let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1280., 720.));
        let mut refresh = |park: &Park, economy| {
            let scope = Scope {
                laptop: true,
                economy,
                ..Scope::default()
            };
            builder.update(
                &mut scene,
                park,
                &catalog,
                &plan,
                scope,
                Season::Spring,
                2.,
                Some(&ctx),
            );
            assert!(scene.scope == scope);
            assert_eq!(scene.items.len(), park.items.len());
            for (i, item) in park.items.iter().enumerate() {
                let cursor = camera.screen(rect, item.center());
                assert_eq!(
                    scene.pick(park, &catalog, camera, rect, cursor, None),
                    Some(i)
                );
            }
            scene.mesh.vertices.len()
        };
        let laptop = refresh(&park, false);
        assert!(refresh(&park, true) < laptop);
        park.items[43].x += 0.9;
        park.items.remove(1);
        refresh(&park, true);
    }

    #[test]
    fn walk_grass_is_reused_between_ages_and_skipped_on_dry_ground_or_laptop() {
        use crate::park::GroundCover;

        let catalog = Catalog::bundled().unwrap();
        let mut builder = Builder::default();
        let mut scene = Arc::new(Scene::default());
        let mut park = Park::empty();
        let plan = Plan::default();
        let mut refresh = |cover, laptop, grass, year| {
            park.ground_cover = cover;
            let scope = Scope {
                walk: true,
                laptop,
                grass,
                ..Default::default()
            };
            builder.update(
                &mut scene,
                &park,
                &catalog,
                &plan,
                scope,
                Season::Spring,
                year,
                None,
            );
            scene.clone()
        };
        let first = refresh(GroundCover::Meadow, false, None, 1.);
        assert!(!first.grass.is_empty() && first.ground_casters.is_empty());
        let grown = refresh(GroundCover::Meadow, false, None, 18.);
        assert!(Arc::ptr_eq(&first.grass, &grown.grass));
        let woods = refresh(GroundCover::Woodland, false, None, 18.);
        assert!(!woods.grass.is_empty() && woods.grass.len() < first.grass.len());
        let laptop = refresh(GroundCover::Woodland, true, None, 18.);
        assert!(laptop.grass.is_empty());
        let enabled = refresh(GroundCover::Woodland, true, Some(true), 18.);
        assert_eq!(woods.grass, enabled.grass);
        let disabled = refresh(GroundCover::Woodland, false, Some(false), 18.);
        assert!(disabled.grass.is_empty());
        let off = refresh(GroundCover::Woodland, true, Some(false), 18.);
        assert!(off.grass.is_empty());
        assert!(off.mesh.vertices == enabled.mesh.vertices);
        let dry = refresh(GroundCover::Dry, false, None, 18.);
        assert!(dry.grass.is_empty() && !dry.ground_casters.is_empty());
        assert!(dry.ground_casters.end <= dry.ground_end);
        assert!(dry.generated.is_empty() && dry.items.is_empty());
        let bare = refresh(GroundCover::Dry, false, Some(false), 18.);
        assert_eq!(dry.ground_casters, bare.ground_casters);
    }

    #[test]
    fn pause_and_edits_require_the_exact_scene() {
        let catalog = Catalog::bundled().unwrap();
        let mut park = Park::empty();
        park.add("arrayan", 0., 0., 0.);
        let mut builder = Builder::default();
        let mut scene = Arc::new(Scene::default());
        let ctx = egui::Context::default();
        let mut refresh = |park: &Park, year, async_render| {
            builder.update(
                &mut scene,
                park,
                &catalog,
                &Plan::default(),
                Scope::default(),
                Season::Spring,
                year,
                if async_render { Some(&ctx) } else { None },
            );
            scene.clone()
        };
        let initial = refresh(&park, 1., true);
        assert!(Arc::ptr_eq(&initial, &refresh(&park, 2., true)));
        let paused = refresh(&park, 3., false);
        let expected = Scene::build(&park, &catalog, 3., Season::Spring, Scope::default());
        assert_eq!(paused.year, 3.);
        assert_eq!(paused.items, expected.items);
        assert_eq!(paused.mesh.vertices, expected.mesh.vertices);
        refresh(&park, 4., true);
        park.add(crate::park::BENCH, 1., 1., 0.);
        let edited = refresh(&park, 4., true);
        assert_eq!(edited.year, 4.);
        assert_eq!(edited.items.len(), 2);
        assert!(!edited.items[1].is_empty());
    }
}
