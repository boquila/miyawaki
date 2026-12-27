//! One immutable scene snapshot in flight. Successive animation ticks request
//! the newest age, never a backlog of obsolete frames.
use super::{Eye, Layout, Scope};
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
    fn build(&self, year: f32, scratch: &mut Scratch) -> Scene {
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
        layout.draw(&mut scene, &self.catalog, year, scratch);
        super::draw::DrawList::build(&mut scene, &self.park, &self.catalog, layout, scratch);
        scene
    }
}

#[derive(Default)]
pub struct Builder {
    previous_overview: Option<Eye>,
    inputs: Option<Arc<Inputs>>,
    pending: Option<mpsc::Receiver<(Arc<Inputs>, Scene, Scratch)>>,
    scratch: Scratch,
}

fn present(current: &mut Arc<Scene>, scene: Scene, scratch: &mut Scratch) {
    let old = std::mem::replace(current, Arc::new(scene));
    if let Ok(old) = Arc::try_unwrap(old)
        && old.mesh.vertices.capacity() * size_of::<crate::mesh::Vertex>() <= 64 * 1024 * 1024
        && old.mesh.vertices.capacity() <= current.mesh.vertices.len().saturating_mul(2)
    {
        scratch.vertices = old.mesh.vertices;
    }
}

impl Builder {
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
        .build(year, &mut Scratch::default())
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
        Scope::for_eye(camera, rect, park, plan, eye, previous)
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
            .is_none_or(|s| s.season != season || s.park != *park);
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
            if let Some((source, scene, scratch)) = result
                && Arc::ptr_eq(input, &source)
                && (background.is_some() || scene.year == year)
            {
                self.scratch = scratch;
                present(current, scene, &mut self.scratch);
            }
        }
        if !edited && current.scope == scope && current.year == year {
            return;
        }
        if edited || current.scope.walk != scope.walk || current.scope.laptop != scope.laptop {
            // Discard old batch capacities when the job distribution changes.
            self.scratch = Scratch::default();
        }
        if let Some(ctx) = background {
            let (send, recv) = mpsc::channel();
            self.pending = Some(recv);
            let source = input.clone();
            let ctx = ctx.clone();
            let mut scratch = std::mem::take(&mut self.scratch);
            let previous = (scope.walk && current.year == year).then(|| current.clone());
            rayon::spawn(move || {
                let mut scene = source.build(year, &mut scratch);
                if let Some(last) = previous {
                    super::draw::DrawList::reuse(&mut scene, &last);
                }
                if send.send((source, scene, scratch)).is_ok() {
                    ctx.request_repaint();
                }
            });
        } else {
            let mut scene = input.build(year, &mut self.scratch);
            // Synchronous navigation (including the measured walk) can
            // share the same verified buffer ranges as the worker.
            if !edited && scope.walk && current.scope.walk && current.year == year {
                super::draw::DrawList::reuse(&mut scene, current);
            }
            present(current, scene, &mut self.scratch);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn walk_grass_is_reused_between_ages_and_skipped_on_dry_ground_or_laptop() {
        use crate::park::GroundCover;

        let catalog = Catalog::bundled().unwrap();
        let mut builder = Builder::default();
        let mut scene = Arc::new(Scene::default());
        let mut park = Park::empty();
        let plan = Plan::default();
        let mut refresh = |cover, laptop, year| {
            park.ground_cover = cover;
            let scope = Scope {
                walk: true,
                laptop,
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
        let first = refresh(GroundCover::Meadow, false, 1.);
        assert!(!first.grass.is_empty() && first.ground_casters.is_empty());
        let grown = refresh(GroundCover::Meadow, false, 18.);
        assert!(Arc::ptr_eq(&first.grass, &grown.grass));
        let woods = refresh(GroundCover::Woodland, false, 18.);
        assert!(!woods.grass.is_empty() && woods.grass.len() < first.grass.len());
        let laptop = refresh(GroundCover::Woodland, true, 18.);
        assert!(laptop.grass.is_empty());
        let dry = refresh(GroundCover::Dry, false, 18.);
        assert!(dry.grass.is_empty() && !dry.ground_casters.is_empty());
        assert!(dry.ground_casters.end <= dry.ground_end);
        assert!(dry.generated.is_empty() && dry.items.is_empty());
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
