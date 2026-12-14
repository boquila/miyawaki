mod care;
mod compare;
mod controls;
mod files;
mod graphics;
mod ground;
mod library;
mod plan_sheet;
mod planner;
mod preview;
mod profile;
mod project;
mod recovery;
mod scale;
mod scenarios;
mod seasons;
mod study;
mod style;
mod swap;
#[cfg(test)]
mod tests;
mod viewport;

use crate::{
    camera::Camera,
    catalog::{Catalog, Group, LAST_YEAR, Season, Species},
    mesh::{self, Scene},
    park::{BENCH, Design, DesignView, History, PATCH, Park},
    planting::{Patch, Plan, Point, Recipe, Site},
    render::Renderer,
};
use egui::*;
use preview::Change;
use std::{collections::HashMap, sync::Arc};
use style::*;

pub struct Gui {
    park: Park,
    history: History<project::View>,
    planner: planner::Planner,
    ground: ground::Editor,
    plan: Plan,
    project: Option<project::Draft>,
    catalog: Catalog,
    care: care::Panel,
    thumbs: HashMap<String, TextureHandle>,
    tab: Option<Group>,
    search: String,
    library_search: library::Search,
    year: f32,
    season: Season,
    comparison: Option<compare::Comparison>,
    study: Option<study::Study>,
    export: Option<std::path::PathBuf>,
    export_plan: bool,
    export_result: Option<std::sync::mpsc::Receiver<String>>,
    playing: bool,
    god: Camera,
    person: Camera,
    walking: bool,
    grid: bool,
    scale: scale::Scale,
    brush: Option<String>,
    last_placed: Option<usize>,
    rotation: f32,
    selected: Option<usize>,
    selected_stem: Option<crate::planting::Plant>,
    swap: Option<swap::Picker>,
    preview: preview::Preview,
    moving: Option<glam::Vec3>,
    scene: Arc<Scene>,
    scene_builder: crate::landscape::Builder,
    dirty: bool,
    renderer: Renderer,
    graphics: graphics::Graphics,
    profile: Option<profile::Profile>,

    gallery: bool,
    previews: Vec<TextureHandle>,
    help: bool,
    message: Option<(String, f64)>,
    capture: Option<String>,
    frames: u32,
    recovery: recovery::Recovery,
}

impl Gui {
    pub fn run() -> eframe::Result {
        let compact = profile::enabled() && std::env::var_os("MIYAWAKI_COMPACT").is_some();
        let mut opts = eframe::NativeOptions {
            viewport: ViewportBuilder::default()
                .with_inner_size(if compact { [980., 650.] } else { [1400., 880.] })
                .with_min_inner_size([970., 640.]),
            depth_buffer: 24,
            multisampling: if compact { 0 } else { 4 },
            renderer: eframe::Renderer::Glow,
            persist_window: std::env::var_os("MIYAWAKI_CAPTURE").is_none() && !profile::enabled(),

            ..Default::default()
        };
        opts.glow_options.vsync = !profile::enabled();
        eframe::run_native(
            "Miyawaki",
            opts,
            Box::new(|cc| Ok(Box::new(Self::new(&cc.egui_ctx, cc.storage)))),
        )
    }

    fn new(ctx: &Context, storage: Option<&dyn eframe::Storage>) -> Self {
        setup(ctx);
        let capture = std::env::var("MIYAWAKI_CAPTURE").ok();
        let profile = profile::Profile::start();
        let storage = storage.filter(|_| profile.is_none() && capture.is_none());
        let mut message = None;
        let catalog = Catalog::load().unwrap_or_else(|e| {
            message = Some((format!("Using bundled data. {e}"), 12.));
            Catalog::bundled().unwrap_or_else(|_| {
                // A local rebuild can embed the same broken file. Keep F5 available.
                message = Some((format!("Fix the catalog and press F5. {e}"), 60.));
                Catalog { plants: Vec::new() }
            })
        });
        let (recovery, saved) = recovery::Recovery::load(storage, &catalog);
        let restored = storage
            .filter(|_| saved.is_some())
            .and_then(|s| eframe::get_value::<(Season, f32)>(s, "preview"))
            .filter(|(_, year)| year.is_finite())
            .unwrap_or((Season::Spring, 6.));
        let has_saved_park = saved.is_some();
        let park = saved.unwrap_or_else(|| {
            scenarios::native()
                .and_then(|demo| {
                    demo.validate(&catalog)?;
                    Ok(demo)
                })
                .unwrap_or_else(|e| {
                    message = Some((e, 15.));
                    Park::empty()
                })
        });
        // Sample launch flags must never replace a normal interactive autosave.
        let sample = capture.is_some() || profile.is_some() || cfg!(test) && storage.is_none();
        let launch_option = |key| {
            if sample {
                std::env::var(key).unwrap_or_default()
            } else {
                String::new()
            }
        };
        let view = launch_option("MIYAWAKI_VIEW");
        let season_name = launch_option("MIYAWAKI_SEASON");
        let season = Season::ALL
            .into_iter()
            .find(|s| format!("{s:?}").eq_ignore_ascii_case(&season_name))
            .unwrap_or(restored.0);
        let planner = planner::Planner::new(&catalog, storage, &mut message);
        let care = care::Panel::new(catalog, &mut message);
        let catalog = care.model.scenario(&care.reference, park.care);
        if recovery.has_new() {
            message = Some(("An autosave could not be opened. A copy is available under Park settings → Recover autosaves.".into(),30.));
        }
        let mut app = Self {
            care,
            planner,
            ground: Default::default(),
            plan: Plan::default(),
            project: None,
            park,
            history: History::default(),
            catalog,
            thumbs: HashMap::new(),
            tab: Some(Group::Tree),
            search: String::new(),
            library_search: Default::default(),
            season,
            comparison: None,
            study: None,
            export: None,
            export_plan: view == "plan" && capture.is_some(),
            export_result: None,
            year: view
                .parse::<f32>()
                .ok()
                .filter(|v| v.is_finite())
                .or_else(|| {
                    if std::env::var_os("MIYAWAKI_CAPTURE").is_some() {
                        std::env::var("MIYAWAKI_YEAR")
                            .ok()?
                            .parse::<f32>()
                            .ok()
                            .filter(|v| v.is_finite())
                    } else {
                        None
                    }
                })
                .unwrap_or(restored.1)
                .clamp(0., LAST_YEAR as f32),
            playing: false,
            god: Camera::default(),
            person: Camera::walker(),
            walking: view == "walk",
            grid: false,
            scale: Default::default(),
            brush: None,
            last_placed: None,
            rotation: 0.,
            selected: None,
            selected_stem: None,
            swap: None,
            preview: Default::default(),
            moving: None,
            scene: Default::default(),
            scene_builder: Default::default(),
            dirty: true,
            graphics: graphics::Graphics::new(storage),
            profile,
            renderer: Renderer::default(),

            gallery: false,
            previews: Vec::new(),
            help: false,
            message,
            capture,
            frames: 0,
            recovery,
        };
        app.god = app.fitted_camera(app.year);
        app.person = Camera::walker();
        if let Some(view) = storage
            .filter(|_| has_saved_park)
            .and_then(|s| eframe::get_value(s, "design_view"))
        {
            app.restore_view(view);
        }
        if matches!(
            view.as_str(),
            "site" | "plan" | "forest" | "dense" | "grove" | "trail"
        ) {
            let mut p = scenarios::reserve().unwrap_or_else(|_| Park::empty());
            if view == "dense" {
                p.surfaces.clear();
                if let Some(recipe) = p.patches.last().map(|b| b.recipe.clone()) {
                    p.patches[0].recipe = recipe;
                }
                p.patches.truncate(1);
                if let Some(b) = p.patches.first_mut() {
                    b.points = p.site.corners();

                    b.recipe.density = 3.;
                }
            }
            if p.validate(&app.catalog).is_ok() {
                app.replace(p);
                app.history = History::default();
                if view == "grove" || view == "trail" {
                    app.god.focus = glam::vec3(-114., 1.05, -14.);
                    app.person.focus = glam::vec3(-114., 1.63, -14.);
                    app.walking = view == "trail";
                    app.god.zoom = 0.92;
                } else if view != "forest" {
                    app.open_planner();
                    app.choose_patch(Some(0));
                }
            }
        }
        if matches!(view.as_str(), "care" | "costs" | "evidence") && app.capture.is_some() {
            let dry = app.care.model.dry_site(
                Default::default(),
                crate::establishment::Soil::Compacted,
                0,
            );
            app.care.remember(Some(dry));
            app.park.care = app
                .care
                .model
                .dry_site(dry, crate::establishment::Soil::Compacted, 2);
            app.apply_care();
            app.care.open = true;
            app.year = 5.;
            if view == "costs" {
                app.park.pricing = crate::budget::Pricing {
                    water: 1000,
                    round: 15000,
                    annual_m3: 3.,
                    budget_clp: 800_000,
                    ..Default::default()
                };
                app.care.tab = care::editor::Tab::Budget;
            } else if view == "evidence" {
                app.care.tab = care::editor::Tab::Evidence;
            }
        }
        if view == "carestart" && app.capture.is_some() {
            app.care.open = true;
        }
        if let Some((example, _, _, _)) = scenarios::EXAMPLES
            .iter()
            .find(|(_, id, _, _)| *id == view.strip_prefix("walk:").unwrap_or(&view))
            && (app.capture.is_some() || app.profile.is_some())
        {
            app.scenario(*example).expect("invalid scenario");
            if view.starts_with("walk:") {
                app.change_view(true);
                if let Ok(yaw) = launch_option("MIYAWAKI_YAW").parse::<f32>()
                    && yaw.is_finite()
                {
                    app.person.yaw = yaw;
                }
            }
            app.history = History::default();
        }
        if matches!(view.as_str(), "method" | "water" | "soil") && app.capture.is_some() {
            if view == "method" {
                app.scenario(scenarios::Example::Pocket).unwrap();
                app.care.tab = care::editor::Tab::Changes;
            } else {
                app.park.care = app.care.model.dry_site(
                    Default::default(),
                    crate::establishment::Soil::Compacted,
                    2,
                );
                app.care.remember(Some(app.park.care));
                app.care.tab = care::editor::Tab::Water;
                if view == "water" {
                    app.park.care = app.care.model.dry_site(
                        app.park.care,
                        crate::establishment::Soil::Compacted,
                        3,
                    );
                }
                if view == "soil" {
                    app.park.care.soil = crate::establishment::Soil::Rebuilt;
                    app.care.tab = care::editor::Tab::Soil;
                }
                app.apply_care();
            }
            app.care.open = true;
            app.year = if view == "water" { 3. } else { 5. };
            app.history = History::default();
        }
        if view == "new" && app.capture.is_some() {
            app.new_park();
        }
        if view == "placing" && app.capture.is_some() {
            app.brush = Some("arrayan".into());
        }
        if view == "gallery" {
            app.gallery = true;
        }
        if view == "paths" {
            app.scenario(scenarios::Example::Lagoon).unwrap();
            app.open_ground();
        }
        if view == "people" && app.capture.is_some() {
            app.change_view(true);
        }
        if view == "help" {
            app.help = true;
        }
        if view == "dimensions" {
            app.selected = app.park.items.iter().rposition(|i| i.id == "arrayan");
            app.scale.dimensions = true;
            app.restore_view(DesignView {
                people: true,
                ..app.design_view()
            });
        }
        if view == "neighbors" && app.capture.is_some() {
            let mut grove: Design =
                serde_json::from_str(include_str!("../../data/quillay-grove.json"))
                    .expect("invalid quillay example");
            if let Some(year) = std::env::var("MIYAWAKI_YEAR")
                .ok()
                .and_then(|v| v.parse::<f32>().ok())
                .filter(|v| v.is_finite())
            {
                grove.year = Some(year);
            }
            app.open_design(grove);
            app.history = Default::default();
            app.god.focus = glam::vec3(-2.6, 4.2, 0.);
            app.god.zoom = 1.05;
            app.selected = Some(1);
        }
        if view == "inspect" {
            app.selected = app.park.items.iter().rposition(|i| i.id == "arrayan");
        }
        if view == "swap" && app.capture.is_some() {
            app.selected = app.park.items.iter().rposition(|i| i.id == "quillay");
            if let Some(i) = app.selected {
                app.god.focus = app.park.items[i].center().with_y(1.7);
                app.god.zoom = 3.1;
                app.god.yaw = -2.6;
            }
            app.swap = Some(swap::Picker::example());
        }
        if view == "compare" || view == "flowers" {
            app.compare();
            if view == "flowers" {
                app.tab = Some(Group::Flower);
                if let Some(c) = &mut app.comparison {
                    c.ids = ["amancay".into(), "capachito".into()];
                }
            }
        }
        if matches!(
            view.as_str(),
            "study" | "spines" | "lily" | "needle" | "blind"
        ) || view
            .strip_prefix("plant:")
            .is_some_and(|id| app.catalog.get(id).is_some())
        {
            let id = match view.as_str() {
                "spines" => "espino",
                "lily" => "amancay",
                "needle" => "araucaria",
                "blind" => "fuinque",
                _ => view.strip_prefix("plant:").unwrap_or("chilco"),
            };
            let mut study = study::Study::new(id, 87);
            study.blind = view == "blind";
            if app.capture.is_some() && !study.blind {
                study.mode.wood_only = std::env::var_os("MIYAWAKI_WOOD").is_some();
                study.mode.fixed = std::env::var_os("MIYAWAKI_FIXED").is_some();
            }
            app.study = Some(study);
        }
        if let Some(storage) = storage.filter(|_| has_saved_park) {
            app.resume_drawing(storage);
            app.resume_ground_draft(storage);
        }
        app.thumbnails(ctx);
        app
    }
    fn thumbnails(&mut self, ctx: &Context) {
        self.library_search = Default::default();
        self.thumbs.clear();
        let options = TextureOptions::LINEAR;
        // Library portraits describe the reference species independently of the site.
        for s in &self.care.reference.plants {
            self.thumbs.insert(
                s.id.clone(),
                ctx.load_texture(
                    &s.id,
                    mesh::portrait::<160>(
                        Some(s),
                        s.bloom.first().copied().unwrap_or_default(),
                        10.,
                        -0.47,
                    ),
                    options,
                ),
            );
        }
        self.thumbs.insert(
            BENCH.into(),
            ctx.load_texture(
                BENCH,
                mesh::portrait::<160>(None, self.season, 10., -0.47),
                options,
            ),
        );
    }
    fn notify(&mut self, ctx: &Context, text: impl Into<String>) {
        self.message = Some((text.into(), ctx.input(|i| i.time) + 5.));
        ctx.request_repaint_after(std::time::Duration::from_secs(5));
    }
    fn cancel(&mut self) {
        self.brush = None;
        self.last_placed = None;
        self.selected = None;
        self.clear_stem();
        self.moving = None;
        self.rotation = 0.;
    }
    fn clear_stem(&mut self) {
        self.selected_stem = None;
        self.swap = None;
    }
    fn change_view(&mut self, walk: bool) {
        self.scale.ruler = None;
        self.cancel();
        self.care.close();
        let departure = self.god;
        self.close_ground();
        if self.planner.active {
            self.god = self
                .planner
                .previous_view
                .unwrap_or_else(|| Camera::fit(self.park.site));
        }
        self.planner.close();
        self.comparison = None;
        if walk && !self.walking && self.park.site.scale() > 1. {
            let site = self.park.site;
            self.person.focus.x = departure.focus.x.clamp(-site.x(), site.x());
            self.person.focus.z = departure.focus.z.clamp(-site.z(), site.z());
            self.person.yaw = departure.yaw;
            // Keep the walk near a zoomed-in design. At whole-site scale
            // enter on a nearby path with room to look ahead.
            let layout = crate::terrain::garden::Layout::new(&self.park.surfaces);
            let eye = self.person.focus;
            let in_water =
                layout.material(eye.x, eye.z) == Some(crate::terrain::garden::Kind::Water);
            if (in_water || departure.zoom * site.scale() <= 1.05)
                && let Some(([x, z], direction, _, _)) =
                    layout.nearest_path(eye.x, eye.z + site.z().min(9.) * 0.8)
            {
                self.person.focus.x = x.clamp(-site.x(), site.x());
                self.person.focus.z = z.clamp(-site.z(), site.z());
                self.person.yaw = if direction.cos() >= 0. {
                    direction
                } else {
                    direction + std::f32::consts::PI
                };
            }
        }
        self.walking = walk;
    }
    fn edit(&mut self) {
        self.history.record(&self.park);
        self.dirty = true;
    }
    fn step(&mut self, redo: bool) {
        if self.ground.step(redo) {
            return;
        }
        if self.planner.drawing {
            let p = &mut self.planner;
            let (src, dst) = if redo {
                (&mut p.future, &mut p.points)
            } else {
                (&mut p.points, &mut p.future)
            };
            if let Some(point) = src.pop() {
                dst.push(point);
            }
            return;
        }
        let next = if redo {
            self.history.redo.last()
        } else {
            self.history.undo.back()
        };
        let Some(next) = next else { return };
        let current_view = next.view.is_some().then(|| project::View::capture(self));
        let next = &next.park;
        let same_site = next.site == self.park.site;
        let keep_brush = same_site
            && self.brush.is_some()
            && (next.items.starts_with(&self.park.items)
                || self.park.items.starts_with(&next.items));
        let selected = self.selected.filter(|&i| {
            same_site
                && self.park.items.len() == next.items.len()
                && self.park.items[i].seed == next.items[i].seed
        });
        let patch = self.planner.selected.filter(|&i| {
            same_site && next.patches.len() == self.park.patches.len() && i < next.patches.len()
        });
        let old = self.park.site;
        let old_care = self.park.care;
        if let Some(view) = self.history.step(&mut self.park, redo, current_view) {
            view.restore(self);
            return;
        }
        if old_care != self.park.care {
            self.care.remember(Some(old_care));
            self.apply_care();
        }
        if self.park.site != old {
            self.scale = Default::default();
            self.planner.previous_view = None;
            if self.ground.active {
                self.ground.previous = Some(Camera::fit(self.park.site));
            }
            self.god = Camera::fit(self.park.site);
            self.person = Camera::walker();
        }
        self.ground.after_history(&self.park);
        self.choose_patch(patch);
        self.planner.fit = self.park.site != old;
        if keep_brush {
            self.last_placed = None;
        } else {
            self.cancel();
            self.selected = selected;
        }
        self.dirty = true;
    }
    fn unfinished_patch(&mut self, ctx: &Context) -> bool {
        if self.ground.unfinished() {
            self.notify(
                ctx,
                "Finish drawing first, or choose Cancel to discard the points.",
            );
            return true;
        }
        if self.planner.drawing && !self.planner.points.is_empty() {
            self.notify(
                ctx,
                "Finish the patch first, or choose Cancel to discard its corners.",
            );
            return true;
        }
        false
    }
    fn replace(&mut self, p: Park) {
        self.history
            .push(&self.park, Some(project::View::capture(self)));
        self.park = p;
        self.care.remember(None);
        self.scale = Default::default();
        self.apply_care();
        self.change_view(false);
        self.god = Camera::fit(self.park.site);
        self.person = Camera::walker();
        self.playing = false;
        self.project = None;
    }
    fn save_file(&mut self, ctx: &Context) {
        if self.unfinished_patch(ctx) {
            return;
        }
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("Park design", &["json"])
            .set_file_name(format!("{}.json", files::file_stem(&self.park.name)))
            .save_file()
        {
            let result = serde_json::to_string_pretty(&Design {
                park: self.park.clone(),
                view: Some(self.design_view()),
                season: self.season,
                year: Some(self.year),
            })
            .map_err(|e| e.to_string())
            .and_then(|data| files::write_bytes(&path, data.as_bytes()).map_err(|e| e.to_string()));
            self.notify(ctx, result.err().unwrap_or_else(|| "Design saved".into()));
        }
    }
    fn design_view(&self) -> DesignView {
        let camera = self
            .planner
            .previous_view
            .or(self.ground.previous)
            .unwrap_or(self.god);
        DesignView {
            yaw: camera.yaw,
            tilt: camera.tilt,
            people: self.scale.people().is_some(),
            people_pose: self
                .scale
                .people()
                .map(|(at, yaw)| crate::park::PeoplePose {
                    position: at.to_array(),
                    yaw,
                }),
        }
    }
    fn open_design(&mut self, design: Design) {
        self.replace(design.park);
        self.season = design.season;
        self.set_year(design.year.unwrap_or(6.));
        self.god = self.fitted_camera(self.year);
        if let Some(view) = design.view {
            self.restore_view(view);
        }
        self.grid = false;
        self.care.tab = care::editor::Tab::Plan;
    }
    fn open_file(&mut self, ctx: &Context) {
        if self.unfinished_patch(ctx) {
            return;
        }
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("Park design", &["json"])
            .pick_file()
        {
            let result = std::fs::read_to_string(path)
                .map_err(|e| e.to_string())
                .and_then(|s| {
                    serde_json::from_str::<Design>(s.trim_start_matches('\u{feff}'))
                        .map_err(|e| e.to_string())
                })
                .and_then(|p| p.park.validate(&self.catalog).map(|_| p));
            match result {
                Ok(p) => {
                    self.open_design(p);
                }
                Err(e) => self.notify(ctx, e),
            }
        }
    }
    fn reload(&mut self, ctx: &Context) {
        match Catalog::load().and_then(|c| {
            self.park.validate(&c)?;
            let templates = crate::planting::templates(&c)?;
            Ok((c, templates, crate::establishment::Model::load()?))
        }) {
            Err(e) => self.notify(ctx, e),
            Ok((c, templates, model)) => {
                self.care.reference = c;
                self.clear_stem();
                self.care.model = model;
                self.care.remember(None);
                self.apply_care();
                self.plan = Plan::default();
                self.scene_builder = Default::default();
                self.planner.reload(templates, &self.catalog);

                if let Some(compare) = &mut self.comparison {
                    if compare.ids.iter().all(|id| self.catalog.get(id).is_some()) {
                        compare.invalidate();
                    } else {
                        self.comparison = None;
                    }
                }
                self.thumbnails(ctx);
                self.history
                    .undo
                    .retain(|p| p.park.validate(&self.catalog).is_ok());
                self.history
                    .redo
                    .retain(|p| p.park.validate(&self.catalog).is_ok());
                if self
                    .brush
                    .as_ref()
                    .is_some_and(|id| self.catalog.get(id).is_none())
                {
                    self.brush = None;
                    self.last_placed = None;
                }
                self.dirty = true;
                self.notify(ctx, format!("Loaded {} plants", self.catalog.plants.len()));
            }
        }
    }
    fn fitted_camera(&self, year: f32) -> Camera {
        let mut camera = Camera::fit(self.park.site);
        if year > 10. {
            let ids = self.park.items.iter().map(|p| &p.id).chain(
                self.park
                    .patches
                    .iter()
                    .flat_map(|b| b.recipe.mix.iter().map(|(id, _)| id)),
            );
            let height = ids
                .filter_map(|id| self.catalog.get(id))
                .map(|s| s.size(year).0)
                .fold(0., f32::max);
            let extra = (height - 5.).max(0.) * ((year - 10.) / 6.).min(1.);
            camera.focus.y += extra * 0.42;
            camera.zoom /= 1. + extra * camera.zoom * 0.033;
        }
        camera
    }

    fn set_year(&mut self, y: f32) {
        let year = y.clamp(0., LAST_YEAR as f32);
        // Follow taller crowns only while the overview is still fitted.
        if self.year != year
            && self.year.max(year) > 10.
            && !self.planner.active
            && !self.ground.active
        {
            let before = self.fitted_camera(self.year);
            if self.god.focus == before.focus && self.god.zoom == before.zoom {
                let after = self.fitted_camera(year);
                self.god.focus = after.focus;
                self.god.zoom = after.zoom;
            }
        }
        self.dirty |= self.year != year;
        self.year = year;
    }
    fn play(&mut self) {
        if self.year >= LAST_YEAR as f32 {
            self.set_year(0.);
        }
        self.playing = !self.playing;
    }
    fn clean_capture(&self) -> bool {
        (self.capture.is_some() || self.frames > 0)
            && (self.export_plan || std::env::var_os("MIYAWAKI_CLEAN").is_some())
    }
    fn capture(&mut self, ctx: &Context) {
        if self.capture.is_some() {
            self.frames += 1;
            ctx.request_repaint();
            if self.frames == 5 {
                let path = self.capture.take().unwrap();
                let thumb = std::env::var_os("MIYAWAKI_THUMB").is_some();
                ctx.request_screenshot(move |img| {
                    if thumb {
                        let buf = image::RgbaImage::from_raw(
                            img.width() as u32,
                            img.height() as u32,
                            bytemuck::cast_slice(&img.pixels).to_vec(),
                        )
                        .unwrap();
                        image::imageops::thumbnail(&buf, 480, 360)
                            .save(path)
                            .unwrap();
                        return;
                    }
                    image::save_buffer(
                        path,
                        bytemuck::cast_slice(&img.pixels),
                        img.width() as u32,
                        img.height() as u32,
                        image::ColorType::Rgba8,
                    )
                    .unwrap();
                });
                ctx.send_viewport_cmd(ViewportCommand::Close);
            }
        }
    }
}

impl eframe::App for Gui {
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        if self.frames == 0 && self.capture.is_none() && self.profile.is_none() {
            self.recovery.save(storage);
            self.save_drawing(storage);
            self.save_ground_draft(storage);
            self.graphics.save(storage);
            eframe::set_value(storage, "design_view", &self.design_view());
            // A typed field can still have focus when the window closes.
            let mut pending = None;
            if let Some(i) = self.planner.selected
                && self.park.patches[i].recipe != self.planner.recipe
            {
                let mut park = self.park.clone();
                park.patches[i].recipe = self.planner.recipe.clone();
                if park.validate(&self.catalog).is_ok() {
                    pending = Some(park);
                }
            }
            eframe::set_value(storage, "park", pending.as_ref().unwrap_or(&self.park));
            eframe::set_value(storage, "custom", &self.planner.custom);
            eframe::set_value(storage, "preview", &(self.season, self.year));
        }
    }
    fn on_exit(&mut self, gl: Option<&eframe::glow::Context>) {
        if let Some(gl) = gl {
            self.renderer.destroy(gl);
        }
    }
    fn ui(&mut self, ui: &mut Ui, _: &mut eframe::Frame) {
        if self.profile.is_some() {
            self.profile_frame(ui);
        } else {
            self.show(ui);
        }
    }
}

impl Gui {
    fn show(&mut self, ui: &mut Ui) {
        self.preview.begin(ui.ctx());
        let ctx = ui.ctx().clone();
        if self.study.is_some() {
            self.playing = false;
            self.field_guide(ui);
            self.show_message(ui, ui.max_rect());
            self.capture(&ctx);
            return;
        }
        if self.playing && self.profile.is_none() {
            self.set_year(self.year + ctx.input(|i| i.stable_dt.min(0.1)) * 0.84);
            self.playing = self.year < LAST_YEAR as f32;
            ctx.request_repaint();
        }
        if self.gallery {
            if ctx.input(|i| i.key_pressed(Key::Escape)) {
                self.gallery = false;
                ctx.request_repaint();
            }
            self.gallery_view(ui, ui.max_rect());
            self.show_message(ui, ui.max_rect());
            self.capture(&ctx);
            return;
        }
        if self.export.is_none() && self.export_result.is_none() {
            if self.planner.active
                && !self.care.open
                && ctx.input(|i| {
                    i.pointer.any_click() || i.modifiers.command && i.key_pressed(Key::S)
                })
                && !self.commit_pending_recipe(&ctx)
            {
                ui.disable();
            } else {
                self.shortcuts(&ctx);
            }
        }
        let full = ui.max_rect();
        if let Some(rx) = &self.export_result
            && let Ok(status) = rx.try_recv()
        {
            self.export_result = None;
            self.export_plan = false;
            self.notify(&ctx, status);
        }
        // The GL backend can read pixels on a later pass. Keep overlays hidden
        // until it has actually delivered the requested frame.
        let clean_capture = self.clean_capture();
        if self.export.is_some() || self.export_result.is_some() || clean_capture {
            let original = self.god;
            if self.export_plan {
                self.god = plan_sheet::camera(full, self.park.site);
            }
            let camera = if self.walking { self.person } else { self.god };
            self.build_scene(full);
            self.god = original;
            ui.painter().add(self.renderer.callback(
                full,
                self.scene.clone(),
                crate::render::View {
                    camera,
                    water_time: 0.,
                    grid: false,
                    selected: None,
                    ghost: None,
                    preview: mesh::Mesh::default(),
                },
            ));
            if self.export_plan {
                self.plan_sheet(ui.painter(), full, camera);
            }
            if clean_capture {
                self.capture(&ctx);
                return;
            }
            let Some(path) = self.export.take() else {
                ctx.request_repaint();
                return;
            };
            let (send, recv) = std::sync::mpsc::channel();
            self.export_result = Some(recv);
            ctx.request_screenshot(move |img| {
                let result = files::write_atomic(&path, |out| {
                    use image::ImageEncoder;
                    image::codecs::png::PngEncoder::new(out)
                        .write_image(
                            bytemuck::cast_slice(&img.pixels),
                            img.width() as u32,
                            img.height() as u32,
                            image::ExtendedColorType::Rgba8,
                        )
                        .map_err(std::io::Error::other)
                });
                let _ = send
                    .send(result.map_or_else(|e| e.to_string(), |_| "Park view exported".into()));
            });
            ctx.request_repaint();
            return;
        }
        let w = full.width();
        let h = full.height();
        ui.painter().rect_filled(full, 0, WHITE);
        self.header(ui, w);
        let sidebar = if self.walking && !self.care.open {
            0.
        } else {
            (w * 0.225).clamp(276., 316.)
        };
        if sidebar > 0. {
            let bar = rect(0., 66., sidebar, h - 66.);
            if self.care.open {
                self.plan.sync(&self.park, &self.catalog);
                self.care_panel(ui, bar);
            } else if self.ground.active {
                self.ground_panel(ui, bar);
            } else if self.planner.active {
                self.planner_panel(ui, bar)
            } else if self.swap.is_some() {
                self.swap_picker(ui, bar);
            } else {
                self.library(ui, bar)
            }
        }
        let view = rect(sidebar, 66., w - sidebar, h - 162.);
        self.timeline(ui, rect(sidebar, h - 96., w - sidebar, 96.));
        if self.comparison.is_some() {
            self.comparison_view(ui, view);
        } else {
            self.viewport(ui, view);
        }
        self.dialogs(&ctx);
        self.show_message(ui, view);
        self.capture(&ctx);
    }

    fn show_message(&self, ui: &mut Ui, view: Rect) {
        if let Some((text, until)) = &self.message
            && ui.input(|i| i.time) < *until
        {
            let r = Rect::from_center_size(
                view.center_top() + vec2(0., 78.),
                vec2(view.width().min(560.), 60.),
            );
            panel(ui.painter(), r);
            ui.place(r.shrink(8.), Label::new(text).wrap());
        }
    }
}
