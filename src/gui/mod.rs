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
mod review;
mod sample;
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
    mesh::{self, Daylight, Scene},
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
    review: Option<review::Review>,
    catalog: Catalog,
    care: care::Panel,
    thumbs: HashMap<String, TextureHandle>,
    tab: Option<Group>,
    search: String,
    library_search: library::Search,
    year: f32,
    season: Season,
    daylight: Daylight,
    comparison: Option<compare::Comparison>,
    study: Option<study::Study>,
    export: Option<std::path::PathBuf>,
    export_plan: bool,
    export_result: Option<std::sync::mpsc::Receiver<String>>,
    playing: bool,
    god: Camera,
    person: Camera,
    walking: bool,
    hide_controls: bool,
    focus_metres: Option<f32>,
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
    trial: Option<graphics::Trial>,
    profile: Option<profile::Profile>,

    gallery: bool,
    previews: Vec<TextureHandle>,
    help: bool,
    message: Option<(String, f64)>,
    capture: Option<String>,
    recovery: recovery::Recovery,
}

impl Gui {
    pub fn run() -> eframe::Result {
        let scripted = profile::enabled() || std::env::var_os("MIYAWAKI_CAPTURE").is_some();
        let compact = scripted && std::env::var_os("MIYAWAKI_COMPACT").is_some();
        // A scripted render may need a larger surface than the current
        // monitor. Keep the editor and compact driver check within bounds.
        let size = match std::env::var("MIYAWAKI_SIZE").as_deref() {
            Ok("1080p") if scripted && !compact => Some([1920., 1080.]),
            Ok("1440p") if scripted && !compact => Some([2560., 1440.]),
            Ok("4k") if scripted && !compact => Some([3840., 2160.]),
            _ => None,
        };
        let default_size = if compact { [980., 650.] } else { [1400., 880.] };
        // A multisampled window charges even Minimum for resolving every UI
        // pixel. Request extra samples only inside the park's render target.
        let mut opts = eframe::NativeOptions {
            viewport: ViewportBuilder::default()
                .with_inner_size(size.unwrap_or(default_size))
                .with_clamp_size_to_monitor_size(size.is_none())
                .with_min_inner_size([970., 640.]),
            depth_buffer: 24,
            renderer: eframe::Renderer::Glow,
            persist_window: std::env::var_os("MIYAWAKI_CAPTURE").is_none() && !profile::enabled(),

            ..Default::default()
        };
        opts.glow_options.vsync = !profile::enabled();
        eframe::run_native(
            "Miyawaki",
            opts,
            Box::new(|cc| {
                let gl = cc.gl.as_ref().ok_or("Missing OpenGL context")?;
                let mut app = Self::new(&cc.egui_ctx, cc.storage);
                if app.capture.is_some() || app.profile.is_some() {
                    let view = std::env::var("MIYAWAKI_VIEW").unwrap_or_default();
                    app.prepare_sample(&view)?;
                }
                if !scripted {
                    app.graphics.attach(Renderer::adapter(gl));
                }
                app.renderer
                    .initialize(gl, app.graphics.start_light(), compact)?;
                Ok(Box::new(app))
            }),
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
        let planner = planner::Planner::new(&catalog, storage, &mut message);
        let care = care::Panel::new(catalog, &mut message);
        let catalog = care.model.scenario(&care.reference, park.care);
        if recovery.has_new() {
            message = Some((
                "An autosave could not be opened. See Park settings → Recover autosaves.".into(),
                30.,
            ));
        }
        let mut app = Self {
            care,
            planner,
            ground: Default::default(),
            plan: Plan::default(),
            project: None,
            review: None,
            park,
            history: History::default(),
            catalog,
            thumbs: HashMap::new(),
            tab: Some(Group::Tree),
            search: String::new(),
            library_search: Default::default(),
            season: restored.0,
            daylight: Daylight::default(),
            comparison: None,
            study: None,
            export: None,
            export_plan: false,
            export_result: None,
            year: restored.1.clamp(0., LAST_YEAR as f32),
            playing: false,
            god: Camera::default(),
            person: Camera::walker(),
            walking: false,
            hide_controls: false,
            focus_metres: None,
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
            trial: None,
            profile,
            renderer: Renderer::default(),

            gallery: false,
            previews: Vec::new(),
            help: false,
            message,
            capture,
            recovery,
        };
        app.god = app.fitted_camera(app.year);
        if let Some(view) = storage
            .filter(|_| has_saved_park)
            .and_then(|s| eframe::get_value(s, "design_view"))
        {
            app.restore_view(view);
        }
        if let Some(storage) = storage.filter(|_| has_saved_park) {
            app.resume_drawing(storage);
            app.resume_ground_draft(storage);
        }
        app.thumbnails(ctx);
        app
    }
    fn thumbnails(&mut self, ctx: &Context) {
        use rayon::prelude::*;
        self.library_search = Default::default();
        self.thumbs.clear();
        let options = TextureOptions::LINEAR;
        // Generate the reference portraits in parallel, then register textures
        // in catalog order on the UI thread.
        let plants = &self.care.reference.plants;
        let portraits: Vec<_> = plants
            .par_iter()
            .map(|s| {
                mesh::portrait::<160>(
                    Some(s),
                    s.bloom.first().copied().unwrap_or_default(),
                    10.,
                    -0.47,
                )
            })
            .collect();
        for (s, portrait) in plants.iter().zip(portraits) {
            self.thumbs
                .insert(s.id.clone(), ctx.load_texture(&s.id, portrait, options));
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
        self.hide_controls = false;
        self.focus_metres = None;
        self.person.zoom = 1.;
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
        self.daylight = Daylight::default();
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
            daylight: self.daylight,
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
        self.capture.is_some() && (self.export_plan || std::env::var_os("MIYAWAKI_CLEAN").is_some())
    }

    const REQUEST_FRAME: u64 = 2;

    fn park_shape(
        &self,
        ctx: &Context,
        r: Rect,
        scene: Arc<Scene>,
        view: crate::render::View,
    ) -> Shape {
        // Glow handles the screenshot command after presenting the requesting
        // frame, then reads the NEXT paint. Let egui settle its layout and
        // process Close without rasterizing the entire forest on those frames.
        if self.capture.is_some() && ctx.cumulative_frame_nr() != Self::REQUEST_FRAME + 1 {
            return Shape::Noop;
        }
        Shape::Callback(self.renderer.callback(r, scene, view))
    }

    fn capture(&self, ctx: &Context) {
        let Some(path) = &self.capture else { return };
        // Layout can run multiple passes before the first frame is painted.
        if ctx.cumulative_frame_nr() < Self::REQUEST_FRAME {
            ctx.request_repaint();
            return;
        }
        if ctx.cumulative_frame_nr() != Self::REQUEST_FRAME || ctx.current_pass_index() != 0 {
            return;
        }
        let path = path.clone();
        let thumb = std::env::var_os("MIYAWAKI_THUMB").is_some();
        let viewport = ctx.clone();
        ctx.request_screenshot(move |img| {
            let (w, h) = (img.width() as u32, img.height() as u32);
            let pixels = bytemuck::cast_slice(&img.pixels);
            let result = if thumb {
                let buf = image::RgbaImage::from_raw(w, h, pixels.to_vec())
                    .expect("egui supplies one RGBA pixel per point in the screenshot");
                image::imageops::thumbnail(&buf, 480, 360).save(&path)
            } else {
                image::save_buffer(&path, pixels, w, h, image::ColorType::Rgba8)
            };
            if let Err(error) = result {
                eprintln!("Could not save {path}: {error}");
            }
            // Closing with the original request can cancel readback on Windows.
            viewport.send_viewport_cmd(ViewportCommand::Close);
        });
    }
}

impl eframe::App for Gui {
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        if self.capture.is_none() && self.profile.is_none() {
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
    fn ui(&mut self, ui: &mut Ui, frame: &mut eframe::Frame) {
        if self.profile.is_some() {
            self.profile_frame(ui);
            return;
        }
        if self.capture.is_none() {
            self.graphics.refresh_display(ui.input(|i| i.time), || {
                frame
                    .winit_window()?
                    .current_monitor()?
                    .refresh_rate_millihertz()
            });
            if self.setup_graphics(ui, frame) {
                return;
            }
        }
        self.show(ui);
    }
}

impl Gui {
    fn show(&mut self, ui: &mut Ui) {
        if let Some(review) = &mut self.review {
            if review.show(ui) {
                self.review = None;
                ui.ctx().request_repaint();
            }
            self.capture(ui.ctx());
            return;
        }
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
        let walk_start = self.person.focus;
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
        if let Some(rx) = &self.export_result {
            let status = match rx.try_recv() {
                Ok(status) => status,
                Err(std::sync::mpsc::TryRecvError::Empty) => {
                    // Keep drawing the clean view until the screenshot arrives.
                    return self.draw_export(ui);
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    "Image export interrupted. Please try again.".into()
                }
            };
            self.export_result = None;
            self.export_plan = false;
            self.notify(&ctx, status);
        }
        if self.export.is_some() || self.clean_capture() {
            return self.draw_export(ui);
        }
        self.draw_editor(ui, self.walking && self.person.focus != walk_start);
    }

    fn draw_export(&mut self, ui: &Ui) {
        let ctx = ui.ctx();
        let full = ui.max_rect();
        let original = self.god;
        if self.export_plan {
            self.god = plan_sheet::camera(full, self.park.site);
        }
        let camera = if self.walking { self.person } else { self.god };
        self.build_scene(full);
        self.god = original;
        let (water_time, breeze) = if self.capture.is_some() {
            sample::motion_times()
        } else {
            (0., 0.)
        };
        ui.painter().add(self.park_shape(
            ctx,
            full,
            self.scene.clone(),
            crate::render::View {
                lod_eye: None,
                camera,
                options: crate::render::Options::detail(),
                // Compact driver checks exercise the live projection, including
                // Detail lighting and focus, without four still-image samples.
                still: self.capture.is_none() || std::env::var_os("MIYAWAKI_COMPACT").is_none(),
                focus_metres: self.focus_metres,
                daylight: if self.export_plan {
                    Daylight::Day
                } else {
                    self.daylight
                },
                water_visible: camera.sees_water(full, &self.park.surfaces),
                breeze,
                water_time,
                grid: false,
                selected: None,
                ghost: None,
                preview: mesh::Mesh::default(),
            },
        ));
        if self.export_plan {
            self.plan_sheet(ui.painter(), full, camera);
        }
        if self.clean_capture() {
            self.capture(ctx);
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
            let _ =
                send.send(result.map_or_else(|e| e.to_string(), |_| "Park view exported".into()));
        });
        ctx.request_repaint();
    }

    fn draw_editor(&mut self, ui: &mut Ui, walked: bool) {
        let full = ui.max_rect();
        let ctx = ui.ctx().clone();
        if self.walking && self.hide_controls {
            self.viewport(ui, full, walked);
            self.show_message(ui, full);
            self.capture(&ctx);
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
            self.viewport(ui, view, walked);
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
