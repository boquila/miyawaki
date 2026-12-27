use super::*;

// Exercise the actual egui hit targets, projection and state transitions without an OS window.
pub(super) struct Harness {
    pub(super) ctx: Context,
    pub(super) gui: Gui,
    pub(super) modifiers: Modifiers,
}

impl Harness {
    pub(super) fn new() -> Self {
        let ctx = Context::default();
        let mut gui = Gui::new(&ctx, None);
        gui.capture = None;
        gui.replace(Park::empty());
        let mut t = Self {
            ctx,
            gui,
            modifiers: Modifiers::NONE,
        };
        t.frame(vec![]);
        t.frame(vec![]);
        t
    }
    pub(super) fn frame(&mut self, events: Vec<Event>) {
        self.output(events);
    }
    fn output(&mut self, events: Vec<Event>) -> PlatformOutput {
        let input = RawInput {
            screen_rect: Some(rect(0., 0., 1024., 768.)),
            events: std::iter::once(Event::ModifiersChanged(self.modifiers))
                .chain(events)
                .collect(),
            ..Default::default()
        };
        self.ctx
            .run_ui(input, |ui| self.gui.show(ui))
            .platform_output
    }
    pub(super) fn pointer(&mut self, x: f32, y: f32, pressed: bool) {
        let pos = pos2(x, y);
        self.frame(vec![
            Event::PointerMoved(pos),
            Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                modifiers: self.modifiers,
            },
        ]);
    }
    pub(super) fn click(&mut self, x: f32, y: f32) {
        self.pointer(x, y, true);
        self.pointer(x, y, false);
        self.frame(vec![]);
    }
    pub(super) fn hover_preview(&mut self, x: f32, y: f32) -> Arc<Scene> {
        self.frame(vec![Event::PointerMoved(pos2(x, y))]);
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(8);
        loop {
            let g = &self.gui;
            if let Some(scene) = g.preview.displayed(&g.scene) {
                return scene.clone();
            }
            assert!(g.preview.request.is_some(), "No preview at ({x}, {y})");
            assert!(
                std::time::Instant::now() < deadline,
                "Preview timed out at ({x}, {y})"
            );
            std::thread::sleep(std::time::Duration::from_millis(2));
            self.frame(vec![]);
        }
    }

    pub(super) fn key(&mut self, key: Key, pressed: bool) {
        self.frame(vec![Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: Modifiers::NONE,
        }]);
    }
}

#[test]
fn scripted_park_draws_on_the_paint_after_the_screenshot_request() {
    for plan in [false, true] {
        let ctx = Context::default();
        let mut gui = Gui::new(&ctx, None);
        gui.replace(Park::empty());
        gui.capture = Some("unused.png".into());
        gui.export_plan = plan;
        let mut requested = false;
        let mut draws = 0;
        for _ in 0..5 {
            let input = RawInput {
                screen_rect: Some(rect(0., 0., 980., 650.)),
                ..Default::default()
            };
            let output = ctx.run_ui(input, |ui| gui.show(ui));
            let drawn = output
                .shapes
                .iter()
                .any(|s| matches!(s.shape, Shape::Callback(_)));
            assert_eq!(drawn, requested, "plan = {plan}");
            draws += u32::from(drawn);
            requested = output.viewport_output[&ViewportId::ROOT]
                .commands
                .iter()
                .any(|c| matches!(c, ViewportCommand::Screenshot(_)));
        }
        assert_eq!(draws, 1);
    }
}

#[test]
fn daylight_previews_do_not_edit_the_park_or_rebuild_geometry() {
    let mut t = Harness::new();
    let scene = t.gui.scene.clone();
    let park = t.gui.park.clone();
    let history = t.gui.history.undo.len();
    t.frame(vec![Event::PointerMoved(pos2(897., 148.))]);
    assert_eq!(t.gui.daylight, Daylight::Day);
    t.click(897., 148.);
    assert_eq!(t.gui.daylight, Daylight::Golden);
    assert_eq!(t.gui.history.undo.len(), history);
    assert_eq!(t.gui.park, park);
    assert!(Arc::ptr_eq(&scene, &t.gui.scene));
    let view = serde_json::to_string(&t.gui.design_view()).unwrap();
    t.click(728., 148.);
    assert_eq!(t.gui.daylight, Daylight::Morning);
    t.gui.restore_view(serde_json::from_str(&view).unwrap());
    assert_eq!(t.gui.daylight, Daylight::Golden);
    t.gui.scenario(scenarios::Example::Native).unwrap();
    assert_eq!(t.gui.daylight, Daylight::Day);
    t.click(730., 32.);
    assert_eq!(t.gui.daylight, Daylight::Golden);
}

#[test]
fn walk_can_hide_controls_and_relight_without_losing_navigation() {
    let mut t = Harness::new();
    let tap = |t: &mut Harness, key| {
        t.key(key, true);
        t.key(key, false);
    };
    tap(&mut t, Key::H);
    assert!(!t.gui.hide_controls);
    t.click(478., 32.);
    tap(&mut t, Key::H);
    assert!(t.gui.walking && t.gui.hide_controls);
    for light in [Daylight::Golden, Daylight::Morning, Daylight::Day] {
        tap(&mut t, Key::L);
        assert_eq!(t.gui.daylight, light);
    }
    let at = t.gui.person.focus;
    tap(&mut t, Key::W);
    assert!(at.distance(t.gui.person.focus) > 0.);
    tap(&mut t, Key::Escape);
    assert!(!t.gui.walking && !t.gui.hide_controls);
    t.click(478., 32.);
    assert!(t.gui.walking && !t.gui.hide_controls);
}

#[test]
fn walk_lens_focus_uses_view_depth_and_resets_on_exit() {
    let mut t = Harness::new();
    t.gui.change_view(true);
    t.gui.person.tilt = 0.48;
    let view = rect(0., 66., 1024., 606.);
    let cursor = pos2(714., 410.);
    t.frame(vec![Event::PointerMoved(cursor)]);
    let scene = t.gui.scene.clone();
    let camera = t.gui.person;
    let hit = camera.ground(view, cursor);
    let expected = (camera.matrix(view) * hit.extend(1.)).w;
    t.key(Key::F, true);
    t.key(Key::F, false);
    let locked = t.gui.focus_metres.unwrap();
    assert!((locked - expected).abs() < 0.001);
    assert!(Arc::ptr_eq(&scene, &t.gui.scene));
    t.key(Key::H, true);
    t.key(Key::H, false);
    assert!(t.gui.hide_controls);
    assert_eq!(t.gui.focus_metres, Some(locked));
    t.key(Key::F, true);
    t.key(Key::F, false);
    assert_eq!(t.gui.focus_metres, None);
    t.key(Key::F, true);
    t.key(Key::F, false);
    t.gui.person.zoom = 2.;
    t.key(Key::Escape, true);
    assert_eq!(t.gui.focus_metres, None);
    assert_eq!(t.gui.person.zoom, 1.);
}

#[test]
fn interrupted_plan_export_returns_to_the_editor() {
    let mut t = Harness::new();
    let (sender, receiver) = std::sync::mpsc::channel();
    t.gui.export_plan = true;
    t.gui.export_result = Some(receiver);
    t.frame(vec![]);
    assert!(t.gui.export_plan);
    drop(sender);
    t.frame(vec![]);
    assert!(t.gui.export_result.is_none());
    assert!(!t.gui.export_plan);
    assert!(t.gui.message.as_ref().unwrap().0.contains("interrupted"));
    t.click(65., 267.);
    assert_eq!(t.gui.brush.as_deref(), Some("arrayan"));
}

#[test]
fn edit_then_walk() {
    let mut t = Harness::new();
    t.click(65., 267.);
    assert_eq!(t.gui.brush.as_deref(), Some("arrayan"));
    t.click(650., 380.);
    assert_eq!(t.gui.park.items.len(), 1);
    t.key(Key::Escape, true);
    t.key(Key::Escape, false);
    assert!(t.gui.brush.is_none());
    t.click(650., 352.);
    assert_eq!(t.gui.selected, Some(0));
    let before = t.gui.park.items[0].center();
    t.pointer(650., 352., true);
    t.frame(vec![Event::PointerMoved(pos2(698., 352.))]);
    t.pointer(698., 352., false);
    assert!(t.gui.park.items[0].center().distance(before) > 1.);
    t.key(Key::R, true);
    assert!(t.gui.park.items[0].yaw > 0.);
    t.key(Key::Delete, true);
    assert!(t.gui.park.items.is_empty());
    t.click(730., 32.);
    assert_eq!(t.gui.park.items.len(), 1);
    t.click(478., 32.);
    assert!(t.gui.walking);
    let at = t.gui.person.focus;
    t.key(Key::W, true);
    assert!(at.distance(t.gui.person.focus) > 0.);
    t.key(Key::Escape, true);
    assert!(!t.gui.walking);
}

#[test]
fn compare_and_change_season_without_editing_the_park() {
    let mut t = Harness::new();
    t.click(900., 106.);
    assert_eq!(t.gui.season, Season::Winter);
    t.click(208., 97.);
    assert!(t.gui.comparison.is_some());
    t.click(167., 186.);
    t.click(70., 262.);
    assert_eq!(t.gui.comparison.as_ref().unwrap().ids[1], "amancay");
    t.click(715., 105.);
    assert_eq!(t.gui.season, Season::Summer);
    t.click(401., 33.);
    assert!(t.gui.comparison.is_none());
    assert_eq!(t.gui.year, 6.);
    assert!(t.gui.park.items.is_empty());
}

#[test]
fn objects_patch_and_timeline() {
    let mut t = Harness::new();
    t.click(227., 187.);
    t.click(71., 270.);
    assert_eq!(t.gui.brush.as_deref(), Some(BENCH));
    t.click(620., 390.);
    t.click(120., 736.);
    t.click(740., 365.);
    assert_eq!(t.gui.park.items.len(), 13);
    t.click(494., 712.);
    assert_eq!(t.gui.year, 0.);
    t.click(976., 712.);
    assert_eq!(t.gui.year, 20.);
    t.click(324., 720.);
    assert!(t.gui.playing && t.gui.year < 1.);
    t.click(982., 312.);
    assert!(t.gui.god.zoom > 1.);
    assert_eq!(t.gui.park.items.len(), 13);
}

#[test]
fn patch_drawing_rules_history_and_study() {
    let mut t = Harness::new();
    t.click(545., 32.);
    assert!(t.gui.planner.active);
    t.click(86., 698.);
    assert!(t.gui.planner.drawing);
    t.pointer(430., 215., true);
    t.frame(vec![Event::PointerMoved(pos2(615., 418.))]);
    t.pointer(615., 418., false);
    t.frame(vec![]);
    assert_eq!(t.gui.park.patches.len(), 1);
    assert!(!t.gui.plan.plants.is_empty());
    let original = t.gui.park.clone();
    t.pointer(430., 215., true);
    t.frame(vec![Event::PointerMoved(pos2(475., 241.))]);
    t.pointer(475., 241., false);
    assert_ne!(original.patches, t.gui.park.patches);
    t.click(730., 32.);
    assert_eq!(t.gui.park, original);
    t.click(480., 340.);
    let undo = t.gui.history.undo.len();
    t.pointer(105., 324., true);
    for x in [113., 124., 136.] {
        t.frame(vec![Event::PointerMoved(pos2(x, 324.))]);
    }
    t.pointer(136., 324., false);
    t.frame(vec![]);
    assert_ne!(
        t.gui.park.patches[0].recipe.density,
        original.patches[0].recipe.density
    );
    assert_eq!(undo + 1, t.gui.history.undo.len());
    t.click(31., 412.);
    assert!(t.gui.study.is_some());
    t.click(325., 35.);
    assert!(t.gui.study.as_ref().unwrap().blind);
    t.key(Key::ArrowRight, true);
    t.key(Key::Space, true);
    t.key(Key::Escape, true);
    assert!(t.gui.study.is_none());
    t.frame(vec![]);
    t.click(86., 698.);
    t.click(700., 221.);
    t.click(816., 322.);
    t.click(683., 484.);
    t.key(Key::Enter, true);
    assert_eq!(t.gui.park.patches.len(), 2);
    t.key(Key::Delete, true);
    assert_eq!(t.gui.park.patches.len(), 1);
}

#[test]
fn example_and_fill_site() {
    let mut t = Harness::new();
    t.gui.scenario(scenarios::Example::Reserve).unwrap();
    t.click(545., 32.);
    assert_eq!(t.gui.park.site, Site::LARGE);
    assert_eq!(t.gui.park.patches.len(), 5);
    let n = t.gui.plan.plants.len();
    assert!(n > 65000);
    t.click(198., 694.);
    assert_eq!(t.gui.park.patches.len(), 6);
    assert!(t.gui.plan.plants.iter().all(|plant| plant.patch == 5));
    t.click(730., 32.);
    assert_eq!(t.gui.plan.plants.len(), n);
    t.click(482., 292.);
    t.click(482., 292.);
    assert!(!t.gui.planner.active);
    assert_eq!(t.gui.god.zoom, 1.);
    t.click(478., 32.);
    assert!(t.gui.walking);
    assert_eq!(t.gui.person.focus.x, t.gui.god.focus.x);
}

#[test]
fn comparison_expands_and_returns() {
    let mut t = Harness::new();
    t.click(204., 97.);
    t.click(600., 174.);
    assert!(t.gui.study.is_some());
    t.key(Key::Escape, true);
    assert!(t.gui.study.is_none() && t.gui.comparison.is_some());
}

#[derive(Default)]
pub(super) struct Memory(HashMap<String, String>);
impl eframe::Storage for Memory {
    fn get_string(&self, k: &str) -> Option<String> {
        self.0.get(k).cloned()
    }
    fn set_string(&mut self, k: &str, v: String) {
        self.0.insert(k.into(), v);
    }
    fn remove_string(&mut self, k: &str) {
        self.0.remove(k);
    }
    fn flush(&mut self) {}
}
#[test]
fn patch_move_copy_and_persistence() {
    let mut t = Harness::new();
    t.click(545., 32.);
    t.click(86., 698.);
    let drag = |t: &mut Harness, a: Pos2, b: Pos2| {
        t.pointer(a.x, a.y, true);
        t.frame(vec![Event::PointerMoved(b)]);
        t.pointer(b.x, b.y, false);
        t.frame(vec![]);
    };
    drag(&mut t, pos2(440., 235.), pos2(612., 355.));
    let original = t.gui.park.patches[0].clone();
    drag(&mut t, pos2(526., 295.), pos2(526., 479.));
    let moved = t.gui.park.patches[0].clone();
    assert_ne!(original.points, moved.points);
    assert_eq!(original.seed, moved.seed);
    t.modifiers = Modifiers::COMMAND;
    drag(&mut t, pos2(526., 479.), pos2(732., 479.));
    t.modifiers = Modifiers::NONE;
    assert_eq!(t.gui.park.patches.len(), 2);
    assert_eq!(t.gui.park.patches[0], moved);
    assert_eq!(t.gui.park.patches[1].recipe, original.recipe);
    t.gui.planner.custom.push(Recipe {
        name: "Espinal".into(),
        ..original.recipe.clone()
    });
    let mut store = Memory::default();
    eframe::App::save(&mut t.gui, &mut store);
    let ctx = Context::default();
    let restored = Gui::new(&ctx, Some(&store));
    assert_eq!(restored.park, t.gui.park);
    assert_eq!(restored.planner.custom, t.gui.planner.custom);
}

#[test]
fn patch_template_and_weight_controls() {
    let mut t = Harness::new();
    t.click(545., 32.);
    t.click(211., 699.);
    assert_eq!(t.gui.park.patches[0].recipe.mix.len(), 9);
    t.click(240., 413.);
    assert_eq!(t.gui.park.patches[0].recipe.mix.len(), 8);
    t.click(121., 284.);
    t.frame(vec![]);
    t.click(109., 340.);
    t.frame(vec![]);
    assert_eq!(t.gui.park.patches[0].recipe.name, "Miyawaki grove");
    assert_eq!(t.gui.plan.plants.len(), 1296);
}

#[test]
fn find_regional_mixes_by_unaccented_name() {
    let mut t = Harness::new();
    t.gui.search = "dry valley".into();
    t.frame(vec![]);
    t.click(65., 267.);
    let first = t.gui.brush.take().unwrap();
    assert!(
        t.gui.planner.templates.iter().any(
            |mix| mix.name.contains("dry valley") && mix.mix.iter().any(|(id, _)| id == &first)
        )
    );
    t.gui.search = "esclerofilo".into();
    t.frame(vec![]);
    t.click(65., 267.);
    let first = t.gui.brush.take().unwrap();
    assert!(t.gui.planner.templates.iter().any(
        |mix| mix.name.starts_with("Esclerófilo") && mix.mix.iter().any(|(id, _)| id == &first)
    ));
}

#[test]
fn habitat_links_follow_the_specimen_and_wait_for_reveal() {
    let mut t = Harness::new();
    t.gui.study = Some(study::Study::new("ampe", 87));
    t.frame(vec![]);
    let open = |t: &mut Harness| {
        t.pointer(932., 112., true);
        t.output(vec![Event::PointerButton {
            pos: pos2(932., 112.),
            button: PointerButton::Primary,
            pressed: false,
            modifiers: Modifiers::NONE,
        }])
        .commands
        .into_iter()
        .find_map(|command| match command {
            OutputCommand::OpenUrl(url) => Some(url.url),
            _ => None,
        })
    };
    let ampe = t
        .gui
        .catalog
        .get("ampe")
        .unwrap()
        .habitat_url
        .clone()
        .unwrap();
    assert_eq!(open(&mut t).as_ref(), Some(&ampe));
    t.click(306., 32.);
    assert!(t.gui.study.as_ref().unwrap().blind);
    assert_eq!(open(&mut t), None);
    t.key(Key::Space, true);
    t.key(Key::Space, false);
    assert_ne!(open(&mut t).unwrap(), ampe);
}

#[test]
fn study_pauses_growth_and_reloads_the_selected_plant() {
    let mut t = Harness::new();
    t.gui.year = 4.;
    t.gui.playing = true;
    t.gui.season = Season::Autumn;
    t.gui.study = Some(study::Study::new("arrayan", 87));
    t.frame(vec![]);
    assert_eq!(t.gui.year, 4.);
    assert!(!t.gui.playing);
    t.gui.catalog.plants.retain(|p| p.id != "patagua");
    t.key(Key::F5, true);
    assert!(t.gui.catalog.get("patagua").is_some());
    assert!(t.gui.study.is_some());
}

#[test]
fn study_scrubs_age_and_exposes_a_fixed_woody_scaffold() {
    let mut t = Harness::new();
    t.gui.study = Some(study::Study::new("quillay", 87));
    t.frame(vec![]);
    t.click(65., 736.);
    assert!(t.gui.study.as_ref().unwrap().mode.wood_only);
    t.click(510., 736.);
    assert!(t.gui.study.as_ref().unwrap().mode.fixed);
    t.click(606., 650.);
    assert_eq!(t.gui.year, 0.);
    t.click(992., 645.);
    assert_eq!(t.gui.year, 20.);
    t.click(318., 32.);
    let study = t.gui.study.as_ref().unwrap();
    assert!(study.blind && !study.mode.wood_only && !study.mode.fixed);
}

#[test]
fn preview_then_apply_water_without_moving_or_replanting() {
    let mut t = Harness::new();
    let mut p = Park::empty();
    p.add("arrayan", 1., 2., 0.);
    p.add(BENCH, 0., 0., 0.);
    t.gui.replace(p.clone());
    t.gui.set_year(5.);
    t.click(399., 738.);
    assert!(t.gui.care.open);
    t.click(192., 226.);
    let dry = t.gui.park.clone();
    assert!(dry.care.dry && dry.care.summers == 0);
    let height = t.gui.catalog.get("arrayan").unwrap().size(5.).0;
    let undo = t.gui.history.undo.len();
    let ghost = |g: &mut Gui| g.care.overlay(&g.scene, &g.park, &g.catalog);
    t.frame(vec![Event::PointerMoved(pos2(165., 302.))]);
    let first = ghost(&mut t.gui).unwrap();
    assert_eq!(first.len(), t.gui.scene.items[0].len());
    assert!(
        first
            .iter()
            .zip(&t.gui.scene.mesh.vertices[t.gui.scene.items[0].clone()])
            .any(|(a, b)| a[1] > b[1])
    );
    assert!(Arc::ptr_eq(&first, &ghost(&mut t.gui).unwrap()));
    t.frame(vec![Event::PointerMoved(pos2(270., 300.))]);
    assert!(ghost(&mut t.gui).is_none());
    assert_eq!(t.gui.history.undo.len(), undo);
    assert_eq!(t.gui.park, dry);
    t.click(165., 302.);
    assert_eq!(t.gui.park.care.summers, 2);
    assert!(t.gui.catalog.get("arrayan").unwrap().size(5.).0 > height);
    t.gui.step(false);
    assert_eq!(t.gui.park, dry);
    t.gui.reload(&t.ctx);
    assert_eq!(t.gui.catalog.get("arrayan").unwrap().size(5.).0, height);
    t.gui.step(true);
    assert_eq!(t.gui.park.items, p.items);
    let mut store = Memory::default();
    eframe::App::save(&mut t.gui, &mut store);
    let restored = Gui::new(&Context::default(), Some(&store));
    assert_eq!(restored.park, t.gui.park);
    assert_eq!(
        restored.catalog.get("arrayan").unwrap().size(5.),
        t.gui.catalog.get("arrayan").unwrap().size(5.)
    );
    t.click(150., 146.);
    t.click(195., 223.);
    assert_eq!(t.gui.park.care.soil, crate::establishment::Soil::Rebuilt);
    t.click(90., 94.);
    t.click(192., 94.);
    assert_eq!(t.gui.park, p);
}

#[test]
fn scale_tools_snap_and_never_edit_the_design() {
    let mut t = Harness::new();
    let mut p = Park::empty();
    p.add("arrayan", -1., 0., 0.);
    p.add(BENCH, 2., 4., 0.);
    t.gui.replace(p.clone());
    t.frame(vec![]);
    let edits = t.gui.history.undo.len();
    assert!(!t.gui.scale.dimensions && t.gui.scale.people().is_none());
    t.click(349., 147.);
    t.click(462., 147.);
    assert!(t.gui.scale.dimensions && t.gui.scale.people().is_some());
    let r = rect(276., 66., 748., 606.);
    t.gui.build_scene(r);
    assert_eq!(t.gui.scene.items.len(), 2);
    assert!(t.gui.scene.items[0].start > t.gui.scene.ground_end);
    t.modifiers = Modifiers::ALT;
    for i in &p.items {
        let q = t.gui.god.screen(r, i.center());
        t.click(q.x + 2., q.y - 3.);
    }
    let (a, b) = t.gui.scale.ruler.unwrap();
    assert_eq!(a.distance(b.unwrap()), 5.);
    t.modifiers = Modifiers::NONE;
    t.key(Key::Escape, true);
    t.key(Key::Escape, false);
    assert!(t.gui.scale.ruler.is_none());
    t.click(478., 32.);
    assert!(t.gui.walking && t.gui.scale.people().is_some());
    t.click(177., 99.);
    assert!(t.gui.scale.people().is_none());
    assert_eq!(t.gui.history.undo.len(), edits);
    assert_eq!(t.gui.park, p);
}

#[test]
fn people_have_one_world_pose_across_modes_exports_and_reopening() {
    let mut t = Harness::new();
    t.gui.scenario(scenarios::Example::Family).unwrap();
    t.frame(vec![]);
    let pose = t.gui.scale.people().unwrap();
    let figure_mesh =
        |scene: &Scene| scene.mesh.vertices[scene.ground_end..scene.items[0].start].to_vec();
    let figures = figure_mesh(&t.gui.scene);
    assert!(!figures.is_empty());
    t.gui.person.focus = glam::vec3(11., 1.63, -8.);
    t.gui.person.yaw = 2.7;
    for x in [478., 392., 545., 478., 630., 392.] {
        t.click(x, 32.);
        t.gui.build_scene(rect(276., 66., 748., 606.));
        assert_eq!(t.gui.scale.people(), Some(pose));
        assert_eq!(t.gui.scene.scope.people, Some(pose));
        assert!(figure_mesh(&t.gui.scene) == figures);
    }
    t.gui.export_plan = true;
    t.gui.build_scene(rect(276., 66., 748., 606.));
    assert!(t.gui.scene.scope.people.is_none());
    assert_eq!(t.gui.scale.people(), Some(pose));
    t.gui.export_plan = false;
    t.click(462., 147.);
    assert!(t.gui.scale.people().is_none());
    t.gui.god.focus = glam::vec3(6., 1., -5.);
    t.click(462., 147.);
    let moved = t.gui.scale.people().unwrap();
    assert_ne!(moved, pose);
    t.click(478., 32.);
    assert_eq!(t.gui.scale.people(), Some(moved));
    let design = Design {
        park: t.gui.park.clone(),
        view: Some(t.gui.design_view()),
        year: None,
        season: t.gui.season,
    };
    t.gui
        .open_design(serde_json::from_str(&serde_json::to_string(&design).unwrap()).unwrap());
    assert_eq!(t.gui.scale.people(), Some(moved));
    let mut store = Memory::default();
    eframe::App::save(&mut t.gui, &mut store);
    assert_eq!(
        Gui::new(&Context::default(), Some(&store)).scale.people(),
        Some(moved)
    );
}

#[test]
fn patch_preview_uses_the_same_generated_stems() {
    let mut t = Harness::new();
    let mut p = Park::empty();
    p.patches.push(Patch {
        prior_spacing: None,
        swaps: Default::default(),
        points: p.site.corners(),
        recipe: Recipe {
            name: "Trial".into(),
            density: 0.1,
            cluster_m: 0.,
            mix: vec![("arrayan".into(), 1)],
        },
        seed: 57,
    });
    t.gui.replace(p);
    t.gui.set_year(5.);
    t.frame(vec![]);
    let plants = t.gui.plan.plants.clone();
    t.click(399., 738.);
    t.click(192., 226.);
    t.frame(vec![Event::PointerMoved(pos2(165., 302.))]);
    let g = &mut t.gui;
    assert!(Arc::ptr_eq(&plants, &g.plan.plants));
    let ghost = g.care.overlay(&g.scene, &g.park, &g.catalog).unwrap();
    assert_eq!(
        ghost.len(),
        g.scene.items.iter().map(|r| r.len()).sum::<usize>()
    );
    assert!(!ghost.is_empty());
    assert!(ghost.iter().flatten().all(|v| v.is_finite()));
    g.set_year(0.);
    g.build_scene(rect(276., 66., 748., 606.));
    assert!(
        g.care
            .overlay(&g.scene, &g.park, &g.catalog)
            .unwrap()
            .is_empty()
    );
}

#[test]
fn gallery_walk_button_opens_a_boardwalk_and_keeps_undo() {
    let mut t = Harness::new();
    let park = t.gui.park.clone();
    t.click(237., 46.);
    t.click(561., 617.);
    assert!(!t.gui.gallery && t.gui.walking);
    assert_eq!(t.gui.park.name, "Sendero del Tineo");
    assert_eq!(t.gui.daylight, Daylight::Golden);
    t.gui.step(false);
    assert!(!t.gui.walking);
    assert_eq!(t.gui.park, park);
}

#[test]
fn gallery_opens_every_design_in_the_same_editor() {
    let mut t = Harness::new();
    t.click(237., 46.);
    assert!(t.gui.gallery);
    t.key(Key::Escape, true);
    t.key(Key::Escape, false);
    assert!(!t.gui.gallery);
    assert_eq!(t.gui.park, Park::empty());
    for idx in [1, 2, 3, 4, 6, 7, 8, 9, 5, 0] {
        let (example, _, title, _) = scenarios::EXAMPLES[idx];
        t.click(237., 46.);
        assert!(t.gui.gallery);
        t.click(
            123. + (idx % 5) as f32 * 194.4,
            248. + (idx / 5) as f32 * 257.,
        );
        let g = &t.gui;
        assert!(!g.gallery);
        let park = &g.park;
        assert_eq!(park.name, title);
        assert!(!g.walking && !g.planner.active && !g.ground.active);
        park.validate(&g.catalog).unwrap();
        let data = serde_json::to_string(park).unwrap();
        assert_eq!(&serde_json::from_str::<Park>(&data).unwrap(), park);
        match example {
            scenarios::Example::Family => {
                assert!(g.scale.people().is_some());
                assert_eq!(g.person.focus, Camera::walker().focus);
                assert_eq!(park.items, Park::demo().items);
                assert_eq!(g.year, 6.);
            }
            scenarios::Example::Native => {
                assert!(!g.walking && g.scale.people().is_none() && !g.planner.active);
                assert_eq!(park, &Park::demo());
            }
            scenarios::Example::Reserve => assert_eq!(park.patches.len(), 5),
            _ => {
                let dry = matches!(
                    example,
                    scenarios::Example::Quisco | scenarios::Example::Chanar
                );
                assert_eq!(
                    g.scale.people().is_some(),
                    !dry && example != scenarios::Example::Tineo
                );
                if example == scenarios::Example::Arrayanes {
                    assert!(park.site.area() >= 4. * Site::LARGE.area());
                    let total = g.plan.plants.len();
                    let arrayanes = g
                        .plan
                        .plants
                        .iter()
                        .filter(|p| g.catalog.plants[p.species].id == "arrayan")
                        .count();
                    assert!(total > 20000 && (total / 3..total / 2).contains(&arrayanes));
                } else if example == scenarios::Example::Tineo {
                    assert_eq!(g.daylight, Daylight::Golden);
                    assert_eq!(park.ground_cover, crate::park::GroundCover::Woodland);
                    assert_eq!(g.year, 14.);
                    assert_eq!(park.patches.len(), 4);
                    assert!(g.plan.plants.len() > 200);
                    for id in ["tineo", "tepa", "ampe", "costilla-de-vaca", "tiaca"] {
                        assert!(park.items.iter().any(|item| item.id == id));
                    }
                } else if dry {
                    assert_eq!(park.ground_cover, crate::park::GroundCover::Dry);
                    assert_eq!(park.patches.len(), 3);
                    assert!(g.plan.plants.len() > 50);
                    let id = if example == scenarios::Example::Quisco {
                        "quisco"
                    } else {
                        "chanar"
                    };
                    assert!(park.items.iter().any(|item| item.id == id));
                } else {
                    assert!(park.items.len() > 100);
                }
                let layout = crate::terrain::garden::Layout::new(&park.surfaces);
                let clear = |[x, z]: [f32; 2]| !layout.excludes(x, z);
                assert!(
                    park.items
                        .iter()
                        .filter(|o| o.id != BENCH)
                        .all(|o| clear([o.x, o.z]))
                );
                let mut repeated = Plan::default();
                repeated.sync(park, &g.catalog);
                assert_eq!(repeated.plants, g.plan.plants);
                assert!(repeated.plants.iter().all(|o| clear(o.at)));
                if dry
                    || matches!(
                        example,
                        scenarios::Example::Arrayanes | scenarios::Example::Tineo
                    )
                {
                    use crate::terrain::garden::Kind;
                    for seat in park.items.iter().filter(|o| o.id == BENCH) {
                        assert_ne!(
                            layout.material(seat.x, seat.z),
                            Some(Kind::Water),
                            "{seat:?}"
                        );
                    }
                    t.gui.change_view(true);
                    let eye = t.gui.person.focus;
                    let expected = if dry { Kind::Gravel } else { Kind::Timber };
                    assert_eq!(layout.material(eye.x, eye.z), Some(expected));
                    t.gui.change_view(false);
                } else if example == scenarios::Example::Pocket {
                    assert_eq!(park.patches.len(), 6);
                    assert!(g.plan.plants.len() > 100);
                }
            }
        }
    }
    t.gui.step(false);
    assert_eq!(t.gui.park.site.area(), 200_000.);
}

#[test]
fn annual_water_clicks_and_depth_drags_are_undoable() {
    let mut t = Harness::new();
    let mut p = Park::empty();
    p.add("arrayan", 1., 2., 0.);
    t.gui.replace(p);
    t.click(399., 738.);
    t.click(192., 226.);
    t.click(165., 302.);
    t.click(225., 269.);
    let before = t.gui.park.clone();
    let sizes = |g: &Gui| g.catalog.get("arrayan").unwrap().height_m;
    let h = sizes(&t.gui);
    t.click(243., 247.);
    assert_eq!(t.gui.year, 10.);
    t.click(76., 247.);
    assert_eq!(t.gui.year, 3.);
    t.click(192., 368.);
    let watered = sizes(&t.gui);
    assert_eq!(watered[2], h[2]);
    assert!(watered[3] > h[3]);
    assert_eq!(t.gui.park.care.summers, 3);
    t.click(58., 334.);
    t.click(58., 368.);
    assert_eq!(sizes(&t.gui), watered);
    t.gui.step(false);
    t.gui.step(false);
    t.gui.step(false);
    assert_eq!(t.gui.park, before);
    t.click(90., 94.);
    t.click(155., 145.);
    t.click(136., 490.);
    let leaf = t.gui.park.clone();
    assert_eq!(leaf.care.layers.unwrap().leaves_cm, 5.);
    t.pointer(156., 388., true);
    for x in [157., 164., 186., 197.] {
        t.frame(vec![Event::PointerMoved(pos2(x, 388.))]);
    }
    t.pointer(197., 388., false);
    assert!(t.gui.park.care.layers.unwrap().leaves_cm > 5.);
    t.gui.step(false);
    assert_eq!(t.gui.park, leaf);
}

#[test]
fn method_is_reversible_through_customisation_save_and_history() {
    let mut t = Harness::new();
    t.gui.scenario(scenarios::Example::Pocket).unwrap();
    t.frame(vec![]);
    let full = t.gui.park.clone();
    let n = t.gui.plan.plants.len();
    t.click(399., 738.);
    t.click(72., 350.);
    t.click(190., 189.);
    let old = t.gui.park.clone();
    assert!(old.prior_care.is_none());
    assert!(
        old.patches
            .iter()
            .all(|p| p.recipe.density == 0.45 && p.recipe.cluster_m == 1.5)
    );
    assert!(t.gui.plan.plants.len() < n);
    t.click(72., 350.);
    let proposal = t.hover_preview(110., 167.);
    assert_eq!(t.gui.park, old);
    t.click(110., 167.);
    assert_eq!(t.gui.scene.generated, proposal.generated);
    assert_eq!(t.gui.park, full);
    assert_eq!(t.gui.care.tab, care::editor::Tab::Changes);
    t.click(164., 453.);
    assert!(t.gui.park.patches.iter().all(|p| p.recipe.density == 2.));
    assert!(t.gui.plan.plants.len() < n);
    t.click(90., 94.);
    t.click(155., 145.);
    t.click(49., 490.);
    assert_eq!(t.gui.park.care.layers.unwrap().work_cm, 30.);
    let custom = t.gui.park.clone();
    let mut store = Memory::default();
    eframe::App::save(&mut t.gui, &mut store);
    let mut restored = Gui::new(&Context::default(), Some(&store));
    assert_eq!(restored.park, custom);
    restored.park.finish_method(true);
    assert_eq!(restored.park, old);
    t.click(90., 94.);
    t.click(72., 350.);
    t.click(190., 189.);
    assert_eq!(t.gui.park, old);
    t.gui.step(false);
    assert_eq!(t.gui.park, custom);
    t.gui.step(true);
    assert_eq!(t.gui.park, old);
    t.click(72., 350.);
    t.click(110., 167.);
    t.click(70., 189.);
    assert!(t.gui.park.prior_care.is_none());
    assert_eq!(t.gui.park.care, full.care);
    assert!(t.gui.park.patches.iter().all(|p| p.prior_spacing.is_none()));
}

#[test]
fn manual_garden_can_start_a_grove_from_the_method_panel() {
    let mut t = Harness::new();
    t.gui.scenario(scenarios::Example::Native).unwrap();
    t.frame(vec![]);
    let previous = t.gui.park.clone();
    t.click(399., 738.);
    t.click(72., 350.);
    t.click(110., 167.);
    assert_eq!(t.gui.park.items, previous.items);
    assert!(t.gui.park.patches.is_empty());
    t.click(110., 453.);
    assert!(t.gui.planner.active && t.gui.planner.drawing && !t.gui.care.open);
    assert_eq!(t.gui.planner.recipe.name, "Miyawaki grove");
    for (x, y) in [(550., 300.), (700., 300.), (700., 460.), (550., 460.)] {
        t.click(x, y);
    }
    t.key(Key::Enter, true);
    t.key(Key::Enter, false);
    assert_eq!(t.gui.park.patches.len(), 1);
    assert!(!t.gui.plan.plants.is_empty());
    t.gui.park.finish_method(true);
    assert_eq!(t.gui.park.care, previous.care);
    assert_eq!(t.gui.park.patches.len(), 1);
    assert_eq!(t.gui.park.patches[0].prior_spacing, None);
    assert_eq!(t.gui.park.items, previous.items);
}

#[test]
fn hover_replaces_the_render_only_and_discards_late_results() {
    let mut t = Harness::new();
    let mut park = Park::empty();
    park.add("quillay", 0., 0., 1.24);
    park.add("boldo", 0.9, 0., 0.);
    t.gui.replace(park.clone());
    t.frame(vec![]);
    t.gui.selected = Some(0);
    t.frame(vec![]);
    let edits = t.gui.history.undo.len();
    let original = t.gui.scene.clone();
    t.click(329., 197.); // the name itself
    assert!(t.gui.swap.is_some() && t.gui.preview.request.is_none());
    t.frame(vec![Event::PointerMoved(pos2(112., 453.))]);
    let first = t.hover_preview(112., 398.);
    assert!(
        matches!(t.gui.preview.request,Some(Change::Species(_,i)) if t.gui.catalog.plants[i].id=="arrayan")
    );
    assert!(!first.mesh.vertices.eq(&original.mesh.vertices));
    assert!(Arc::ptr_eq(&first, &t.hover_preview(112., 398.)));
    assert!(Arc::ptr_eq(&original, &t.gui.scene));
    assert_eq!(park, t.gui.park);
    assert_eq!(t.gui.history.undo.len(), edits);
    let mut saved = Memory::default();
    eframe::App::save(&mut t.gui, &mut saved);
    assert_eq!(Gui::new(&Context::default(), Some(&saved)).park, park);
    t.frame(vec![Event::PointerMoved(pos2(135., 332.))]);
    assert!(t.gui.preview.request.is_none());
    t.key(Key::Enter, true);
    t.key(Key::Enter, false);
    assert!(t.gui.swap.is_some());
    assert!(Arc::ptr_eq(&original, &t.gui.scene));
    t.click(112., 398.);
    assert_eq!(t.gui.park.items[0].id, "arrayan");
    assert!(first.mesh.vertices == t.gui.scene.mesh.vertices);
    assert_eq!(t.gui.history.undo.len(), edits + 1);
    let undo = t.hover_preview(730., 32.);
    assert!(undo.mesh.vertices == original.mesh.vertices);
    assert_eq!(t.gui.park.items[0].id, "arrayan");
}

#[test]
fn hover_age_season_orientation_and_deletion_revert_on_leave() {
    let mut t = Harness::new();
    let mut p = Park::empty();
    p.add("quillay", 0., 0., 0.);
    t.gui.replace(p.clone());
    t.frame(vec![]);
    let season = t.gui.season;
    let year = t.gui.year;
    let winter = t.hover_preview(890., 104.);
    assert_eq!(winter.mesh.season, Season::Winter);
    assert_eq!(t.gui.season, season);
    let older = t.hover_preview(975., 711.);
    assert_eq!(older.year, 20.);
    assert_eq!(older.mesh.season, season);
    assert_eq!(t.gui.year, year);
    let people = t.hover_preview(465., 145.);
    assert!(people.scope.people.is_some() && t.gui.scale.people().is_none());
    t.click(650., 360.);
    let rotated = t.hover_preview(335., 459.);
    let deleted = t.hover_preview(489., 459.);
    assert!(deleted.items.is_empty());
    t.frame(vec![Event::PointerGone]);
    assert!(t.gui.preview.request.is_none());
    assert_eq!(t.gui.park, p);
    t.click(335., 459.);
    assert!(rotated.mesh.vertices == t.gui.scene.mesh.vertices);
    assert!(
        t.gui.preview.request.is_none(),
        "keeping the pointer still must not start another rotation"
    );
}

#[test]
fn hover_patch_cover_and_remix_match_the_next_click() {
    let mut t = Harness::new();
    t.click(545., 32.);
    let fill = t.hover_preview(198., 694.);
    assert!(!fill.generated.is_empty());
    assert!(t.gui.park.patches.is_empty());
    t.click(198., 694.);
    assert_eq!(t.gui.scene.generated, fill.generated);
    assert!(t.gui.scene.mesh.vertices == fill.mesh.vertices);
    assert!(t.gui.preview.request.is_none());
    let remix = t.hover_preview(226., 213.);
    assert_ne!(remix.generated, fill.generated);
    t.click(226., 213.);
    assert_eq!(t.gui.scene.generated, remix.generated);
    assert!(t.gui.preview.request.is_none());
}

#[test]
fn swap_single_plant_in_place_and_cancel_without_an_edit() {
    let mut t = Harness::new();
    let mut park = Park::empty();
    park.add("quillay", 0., 0., 1.24);
    park.add("quillay", 4., 0., 0.);
    t.gui.replace(park.clone());
    t.frame(vec![]);
    let edits = t.gui.history.undo.len();
    t.click(650., 360.);
    assert_eq!(t.gui.selected, Some(0));
    t.click(479., 197.);
    assert!(t.gui.swap.is_some());
    t.click(112., 398.);
    let mut changed = park.clone();
    changed.items[0].id = "arrayan".into();
    assert_eq!(t.gui.park, changed);
    assert_eq!(t.gui.selected, Some(0));
    assert!(t.gui.swap.is_none() && t.gui.brush.is_none());
    t.click(479., 197.);
    t.frame(vec![Event::Text("peumo".into())]);
    t.key(Key::Escape, true);
    t.key(Key::Escape, false);
    assert!(t.gui.swap.is_none());
    assert_eq!(t.gui.selected, Some(0));
    assert_eq!(t.gui.park, changed);
    assert_eq!(t.gui.history.undo.len(), edits + 1);
    t.gui.step(false);
    assert_eq!(t.gui.park, park);
    t.gui.step(true);
    assert_eq!(t.gui.park, changed);
}

#[test]
fn swap_by_typing_latin_name_or_unaccented_spanish() {
    let mut t = Harness::new();
    let mut p = Park::empty();
    p.add("quillay", 0., 0., 0.);
    t.gui.replace(p);
    t.frame(vec![]);
    t.click(650., 360.);
    t.click(479., 197.);
    t.frame(vec![Event::Text("missing species".into())]);
    t.key(Key::Enter, true);
    t.key(Key::Enter, false);
    assert!(t.gui.swap.is_some());
    assert_eq!(t.gui.park.items[0].id, "quillay");
    t.click(244., 343.);
    t.key(Key::ArrowDown, true);
    t.key(Key::ArrowDown, false);
    t.key(Key::Enter, true);
    t.key(Key::Enter, false);
    assert_eq!(t.gui.park.items[0].id, "peumo");
    for (name, id) in [
        ("fuchsia magellanica", "chilco"),
        ("ARRAYAN", "arrayan"),
        ("gUnNera", "nalca"),
    ] {
        t.click(479., 197.);
        assert!(t.gui.swap.is_some());
        t.frame(vec![Event::Text(name.into())]);
        t.key(Key::Enter, true);
        t.key(Key::Enter, false);
        assert!(t.gui.swap.is_none());
        assert_eq!(t.gui.park.items[0].id, id);
    }
}

#[test]
fn swap_one_patch_stem_without_changing_the_recipe_or_neighbors() {
    let mut t = Harness::new();
    let mut park = Park::empty();
    park.patches.push(Patch {
        prior_spacing: None,
        swaps: Default::default(),
        seed: 123,
        points: crate::planting::rectangle([-5., -4.], [5., 4.]),
        recipe: Recipe {
            name: "Grove".into(),
            mix: vec![("quillay".into(), 1)],
            density: 0.1,
            cluster_m: 0.,
        },
    });
    t.gui.replace(park.clone());
    t.frame(vec![]);
    t.gui.set_year(0.);
    t.frame(vec![]);
    let before = t.gui.plan.plants.clone();
    let stem = before[0];
    let r = rect(276., 66., 748., 606.);
    let pos = t.gui.god.screen(r, glam::vec3(stem.at[0], 0., stem.at[1]));
    t.click(pos.x, pos.y - 3.);
    assert_eq!(t.gui.selected_stem, Some(stem));
    let (x, y) = if pos.x < r.center().x {
        (698., 135.)
    } else {
        (296., 174.)
    };
    t.click(x + 173., y + 23.);
    let hover = t.hover_preview(112., 398.);
    assert_eq!(t.gui.park, park);
    assert!(Arc::ptr_eq(&before, &t.gui.plan.plants));
    assert_eq!(t.gui.selected_stem, Some(stem));
    t.click(112., 398.);
    assert_eq!(t.gui.scene.generated, hover.generated);
    assert!(t.gui.scene.mesh.vertices == hover.mesh.vertices);
    t.frame(vec![]);
    let g = &mut t.gui;
    assert_eq!(g.park.items.len(), 0);
    assert_eq!(g.park.patches[0].recipe, park.patches[0].recipe);
    let new = g.plan.plants[0];
    assert_eq!(
        new,
        crate::planting::Plant {
            species: new.species,
            ..stem
        }
    );
    assert_eq!(&g.catalog.plants[new.species].id, "arrayan");
    assert_eq!(g.plan.counts[0][new.species], 1);
    assert_eq!(g.plan.counts[0][stem.species], before.len() - 1);
    assert_eq!(&g.plan.plants[1..], &before[1..]);
    let saved = serde_json::to_string(&Design {
        view: None,
        park: g.park.clone(),
        year: Some(g.year),
        season: g.season,
    })
    .unwrap();
    let restored = serde_json::from_str::<Design>(&saved).unwrap().park;
    assert_eq!(restored, g.park);
    let mut store = Memory::default();
    eframe::App::save(g, &mut store);
    let reopened = Gui::new(&Context::default(), Some(&store));
    assert_eq!(reopened.park, g.park);
    let mut plan = Plan::default();
    plan.sync(&restored, &g.catalog);
    assert_eq!(plan.plants, g.plan.plants);
    let mut csv = Vec::new();
    plan.csv(&restored, &g.catalog, &mut csv, true).unwrap();
    assert_eq!(
        String::from_utf8(csv).unwrap().matches(",arrayan,").count(),
        1
    );
    t.click(x + 114., y + 282.);
    assert!(t.gui.planner.active);
    t.gui.step(false);
    assert_eq!(t.gui.park, park);
}

#[test]
fn garden_comparison_holds_previous_geometry_and_keeps_the_applied_plan() {
    let mut t = Harness::new();
    let mut park = Park::empty();
    park.add("arrayan", 0., 0., 0.);
    t.gui.replace(park.clone());
    t.gui.set_year(5.);
    t.click(399., 738.);
    assert_eq!(t.gui.park, park);
    assert_eq!(t.gui.care.tab, care::editor::Tab::Plan);
    t.click(165., 302.);
    assert!(!t.gui.care.visible_change(&t.gui.catalog, t.gui.year));
    t.click(195., 226.);
    let dry = t.gui.scene.clone();
    t.click(227., 302.);
    let after = t.gui.park.clone();
    let scene = t.gui.scene.clone();
    assert_ne!(dry.mesh.vertices, scene.mesh.vertices);
    t.pointer(650., 640., true);
    let g = &mut t.gui;
    assert!(g.care.holding);
    let picture = g.care.displayed(&g.scene, &g.park, &g.plan, g.season);
    assert!(picture.mesh.vertices == dry.mesh.vertices);
    assert!(Arc::ptr_eq(
        &picture,
        &g.care.displayed(&g.scene, &g.park, &g.plan, g.season)
    ));
    t.pointer(650., 640., false);
    assert!(!t.gui.care.holding);
    assert_eq!(t.gui.park, after);
    assert!(Arc::ptr_eq(&scene, &t.gui.scene));
    t.click(57., 600.);
    assert_eq!(t.gui.year, 3.);
    t.click(224., 718.);
    assert_eq!(t.gui.care.tab, care::editor::Tab::Evidence);
    t.key(Key::Escape, true);
    t.key(Key::Escape, false);
    assert!(t.gui.care.open);
    assert_eq!(t.gui.care.tab, care::editor::Tab::Plan);
    t.click(220., 270.);
    assert_eq!(t.gui.care.tab, care::editor::Tab::Water);
    t.click(224., 718.);
    assert_eq!(t.gui.care.tab, care::editor::Tab::Evidence);
    t.click(90., 94.);
    assert_eq!(t.gui.care.tab, care::editor::Tab::Water);
    assert_eq!(t.gui.park, after);
}

#[test]
fn cost_limits_survive_project_save_and_do_not_change_growth() {
    let mut t = Harness::new();
    t.gui.scenario(scenarios::Example::Native).unwrap();
    t.click(399., 738.);
    t.click(195., 226.);
    t.click(165., 302.);
    t.click(190., 350.);
    assert_eq!(t.gui.care.tab, care::editor::Tab::Budget);
    t.frame(vec![]);
    let size = t.gui.catalog.get("arrayan").unwrap().size(6.);
    let original = t.gui.park.clone();
    let undo = t.gui.history.undo.len();
    t.pointer(177., 365., true);
    for x in [188., 199., 211.] {
        t.frame(vec![Event::PointerMoved(pos2(x, 365.))]);
    }
    t.pointer(211., 365., false);
    assert!(
        t.gui.park.pricing.budget_clp > 0,
        "{:?}",
        t.gui.park.pricing
    );
    assert_eq!(t.gui.history.undo.len(), undo + 1);
    assert_eq!(t.gui.catalog.get("arrayan").unwrap().size(6.), size);
    let json = serde_json::to_string(&Design {
        view: None,
        park: t.gui.park.clone(),
        year: Some(6.),
        season: Season::Spring,
    })
    .unwrap();
    let restored = serde_json::from_str::<Design>(&json).unwrap().park;
    assert_eq!(restored, t.gui.park);
    t.gui.step(false);
    assert_eq!(t.gui.park, original);
}

#[test]
fn blank_park_stages_its_name_and_site_before_switching_to_design() {
    let mut t = Harness::new();
    t.gui.scenario(scenarios::Example::Native).unwrap();
    let saved = t.gui.park.clone();
    t.click(316., 48.);
    t.frame(vec![]);
    assert!(t.gui.project.as_ref().unwrap().new);
    t.click(362., 285.);
    t.frame(vec![Event::Text("Parque Los Boldos".into())]);
    t.click(570., 413.);
    t.click(354., 450.);
    let draft = t.gui.project.as_ref().unwrap();
    assert_eq!(draft.site, Site::LARGE);
    assert!(draft.path);
    assert_eq!(draft.name, "Parque Los Boldos");
    assert_eq!(t.gui.park, saved);
    t.click(543., 538.);
    t.frame(vec![]);
    assert!(t.gui.project.is_none());
    assert_eq!(t.gui.year, 0.);
    assert_eq!(t.gui.park.site, Site::LARGE);
    assert_eq!(t.gui.park.surfaces.len(), 1);
    assert_eq!(t.gui.park.name, "Parque Los Boldos");
    assert!(t.gui.planner.active && t.gui.park.items.is_empty());
    t.click(730., 32.);
    assert_eq!(t.gui.park, saved);
    assert_eq!(t.gui.year, 6.);
    assert!(!t.gui.planner.active);
}

#[test]
fn search_place_done_scrub_and_copy() {
    let mut t = Harness::new();
    t.modifiers = Modifiers::COMMAND;
    t.key(Key::F, true);
    t.key(Key::F, false);
    t.modifiers = Modifiers::NONE;
    t.frame(vec![Event::Text("quillaja".into())]);
    assert_eq!(t.gui.search, "quillaja");
    t.key(Key::Enter, true);
    t.key(Key::Enter, false);
    assert_eq!(t.gui.brush.as_deref(), Some("quillay"));
    t.click(655., 380.);
    t.click(754., 420.);
    t.click(730., 32.);
    assert_eq!(t.gui.brush.as_deref(), Some("quillay"));
    t.click(650., 380.);
    t.click(783., 640.);
    assert_eq!(t.gui.selected, Some(1));
    assert!(t.gui.brush.is_none());
    assert_eq!(t.gui.park.items.len(), 2);
    t.click(344., 310.);
    assert_eq!(t.gui.year, 3.);
    t.modifiers = Modifiers::COMMAND;
    t.key(Key::D, true);
    t.key(Key::D, false);
    t.modifiers = Modifiers::NONE;
    assert_eq!(t.gui.brush.as_deref(), Some("quillay"));
    t.click(731., 400.);
    assert_eq!(t.gui.park.items.len(), 3);
}

#[test]
fn draft_undo_and_switching_tools_keep_committed_work() {
    let mut t = Harness::new();
    t.gui.god.yaw = 0.46;
    t.gui.god.zoom = 1.3;
    t.click(545., 32.);
    t.click(75., 695.);
    t.click(482., 229.);
    t.click(740., 251.);
    let points = t.gui.planner.points.clone();
    assert_eq!(points.len(), 2);
    let history = t.gui.history.undo.len();
    t.click(730., 32.);
    assert_eq!(t.gui.planner.points.len(), 1);
    t.click(770., 32.);
    assert_eq!(t.gui.planner.points, points);
    t.click(478., 32.);
    t.click(396., 738.);
    t.click(244., 94.);
    t.click(76., 698.);
    assert_eq!(t.gui.planner.points, points);
    assert_eq!(t.gui.history.undo.len(), history);
    assert!(t.gui.planner.drawing && !t.gui.walking && !t.gui.care.open);
    t.click(746., 466.);
    t.click(75., 695.);
    assert_eq!(t.gui.park.patches.len(), 1);
    t.click(244., 94.);
    assert!(!t.gui.planner.active);
    assert_eq!(t.gui.god.yaw, 0.46);
    assert_eq!(t.gui.god.zoom, 1.3);
}

#[test]
fn care_selection_is_safe_to_inspect() {
    let mut t = Harness::new();
    let mut park = Park::empty();
    park.add("quillay", 0., 0., 0.);
    t.gui.replace(park.clone());
    t.frame(vec![]);
    t.click(399., 738.);
    t.click(650., 360.);
    assert_eq!(t.gui.selected, Some(0));
    t.pointer(650., 360., true);
    t.frame(vec![Event::PointerMoved(pos2(681., 374.))]);
    t.pointer(681., 374., false);
    t.key(Key::R, true);
    t.key(Key::Delete, true);
    assert_eq!(t.gui.park, park);
    assert_eq!(t.gui.selected, Some(0));
}

#[test]
fn insert_and_remove_corners_with_the_mouse() {
    let mut t = Harness::new();
    t.click(545., 32.);
    t.click(75., 695.);
    t.pointer(482., 229., true);
    t.frame(vec![Event::PointerMoved(pos2(740., 466.))]);
    t.pointer(740., 466., false);
    t.frame(vec![]);
    let original = t.gui.park.patches[0].points.clone();
    t.pointer(611., 229., true);
    let pos = pos2(610., 294.);
    t.frame(vec![Event::PointerMoved(pos)]);
    t.pointer(pos.x, pos.y, false);
    assert_eq!(t.gui.park.patches[0].points.len(), 5);
    for pressed in [true, false] {
        t.frame(vec![Event::PointerButton {
            pos,
            button: PointerButton::Secondary,
            pressed,
            modifiers: Modifiers::NONE,
        }]);
    }
    assert_eq!(t.gui.park.patches[0].points, original);
}

#[test]
fn damaged_autosaves_survive_replacement_and_restart() {
    let mut store = Memory::default();
    store.0.insert("park".into(), "not a park".into());
    store.0.insert("custom".into(), "broken recipes".into());
    let mut g = Gui::new(&Context::default(), Some(&store));
    assert!(g.recovery.has_new());
    g.replace(Park::empty());
    eframe::App::save(&mut g, &mut store);
    assert_eq!(store.0["backup-park-0"], "not a park");
    assert_eq!(store.0["backup-custom-0"], "broken recipes");
    let mut restored = Gui::new(&Context::default(), Some(&store));
    assert_eq!(restored.park, Park::empty());
    assert!(!restored.recovery.has_new());
    eframe::App::save(&mut restored, &mut store);
    assert!(!store.0.contains_key("backup-park-1"));

    let mut missing = Park::empty();
    missing.add("missing", 0., 0., 0.);
    eframe::set_value(&mut store, "park", &missing);
    let date = (Season::Autumn, 3.5_f32);
    eframe::set_value(&mut store, "preview", &date);
    let mut g = Gui::new(&Context::default(), Some(&store));
    assert!(g.recovery.has_new());
    eframe::App::save(&mut g, &mut store);
    assert_eq!(store.0["backup-park-0"], "not a park");
    assert_eq!(eframe::get_value(&store, "backup-park-1"), Some(missing));
    assert_eq!(eframe::get_value(&store, "backup-park-1-date"), Some(date));
}

#[test]
fn reopen_unfinished_outline_then_cancel() {
    let mut t = Harness::new();
    t.click(545., 32.);
    t.click(75., 695.);
    t.click(482., 229.);
    t.click(740., 251.);
    assert_eq!(t.gui.planner.points.len(), 2);
    let mut store = Memory::default();
    eframe::App::save(&mut t.gui, &mut store);
    let mut resumed = Gui::new(&Context::default(), Some(&store));
    assert!(resumed.planner.active && resumed.planner.drawing);
    assert_eq!(resumed.planner.points, t.gui.planner.points);
    assert_eq!(resumed.planner.recipe, t.gui.planner.recipe);
    assert!(resumed.park.patches.is_empty());
    resumed.planner.reset();
    eframe::App::save(&mut resumed, &mut store);
    assert!(!store.0.contains_key("drawing"));
}

#[test]
fn undo_and_redo_across_scenarios_restore_the_view() {
    let mut t = Harness::new();
    t.gui.scenario(scenarios::Example::Reserve).unwrap();
    t.gui.open_planner();
    t.frame(vec![]);
    let focus = t.gui.god.focus;
    t.gui.season = Season::Winter;
    t.gui.year = 3.5;
    t.gui.scenario(scenarios::Example::Family).unwrap();
    t.gui.change_view(true);
    let eye = t.gui.person.focus;
    t.gui.step(false);
    assert_eq!(t.gui.season, Season::Winter);
    assert_eq!(t.gui.year, 3.5);
    assert_eq!(t.gui.god.focus, focus);
    assert!(t.gui.planner.active && !t.gui.walking);
    t.gui.step(true);
    assert!(t.gui.walking && !t.gui.planner.active);
    assert_eq!(t.gui.person.focus, eye);
}

#[test]
fn comparison_does_not_edit_the_selected_tree_behind_it() {
    let mut t = Harness::new();
    let mut park = Park::empty();
    park.add("quillay", 0., 0., 0.);
    t.gui.replace(park.clone());
    t.frame(vec![]);
    t.click(650., 360.);
    assert_eq!(t.gui.selected, Some(0));
    t.click(351., 418.);
    assert!(t.gui.comparison.is_some());
    t.key(Key::R, true);
    t.key(Key::Delete, true);
    t.key(Key::Escape, true);
    assert!(t.gui.comparison.is_none());
    assert_eq!(t.gui.park, park);
    assert_eq!(t.gui.selected, Some(0));
}

#[test]
fn edit_every_scenario_with_the_same_controls_and_reopen_it() {
    let mut t = Harness::new();
    for (example, _, _, _) in scenarios::EXAMPLES {
        t.gui.scenario(example).unwrap();
        t.frame(vec![]);
        let original = t.gui.park.clone();
        t.click(635., 32.);
        assert!(t.gui.ground.active);
        t.key(Key::Delete, true);
        t.key(Key::Delete, false);
        assert_eq!(t.gui.park.surfaces.len() + 1, original.surfaces.len());
        let mut store = Memory::default();
        eframe::App::save(&mut t.gui, &mut store);
        let reopened = Gui::new(&Context::default(), Some(&store));
        assert_eq!(reopened.park, t.gui.park);
        assert!(!reopened.recovery.has_new());
        t.click(728., 33.);
        assert_eq!(t.gui.park, original);
        t.key(Key::Escape, true);
        t.key(Key::Escape, false);
        assert!(!t.gui.ground.active);
    }
}

#[test]
fn closing_while_typing_keeps_valid_planting_edits() {
    let mut t = Harness::new();
    t.gui.scenario(scenarios::Example::Reserve).unwrap();
    t.gui.open_planner();
    t.gui.choose_patch(Some(0));
    t.gui.planner.recipe.density = 0.16;
    let mut store = Memory::default();
    eframe::App::save(&mut t.gui, &mut store);
    let restored = Gui::new(&Context::default(), Some(&store));
    assert_eq!(restored.park.patches[0].recipe.density, 0.16);
    assert_ne!(t.gui.park.patches[0].recipe.density, 0.16);
}

#[test]
fn year_twenty_irrigation_and_timeline_survive_reopening() {
    let mut t = Harness::new();
    let mut p = Park::empty();
    p.add("arrayan", 1., 2., 0.);
    t.gui.replace(p);
    t.click(399., 738.);
    t.click(192., 226.);
    t.click(165., 302.);
    t.click(225., 269.);
    t.click(243., 277.);
    assert_eq!(t.gui.year, 20.);
    t.click(687., 712.);
    assert_eq!(t.gui.year, 8.);
    t.click(190., 334.);
    let summers = t.gui.park.care.schedule.unwrap();
    assert!(summers[7].dry && !summers[19].dry);
    t.gui.step(false);
    t.click(976., 712.);
    t.click(190., 334.);
    let sizes = |g: &Gui| g.catalog.get("arrayan").unwrap().height_m;
    let dry = sizes(&t.gui);
    t.click(190., 368.);
    let wet = sizes(&t.gui);
    assert_eq!(wet[..20], dry[..20]);
    assert!(wet[20] > dry[20]);
    t.click(976., 712.);
    assert_eq!(t.gui.year, 20.);
    let mut store = Memory::default();
    eframe::App::save(&mut t.gui, &mut store);
    let restored = Gui::new(&Context::default(), Some(&store));
    assert_eq!(restored.year, 20.);
    assert_eq!(sizes(&restored), wet);
    assert_eq!(restored.park, t.gui.park);
}

#[test]
fn overview_follows_mature_trees_until_the_designer_zooms() {
    let mut t = Harness::new();
    let design: Design =
        serde_json::from_str(include_str!("../../data/quillay-grove.json")).unwrap();
    design.park.validate(&t.gui.catalog).unwrap();
    t.gui.open_design(design);
    assert_eq!(t.gui.year, 20.);
    t.gui.set_year(0.);
    let initial = t.gui.god;
    t.click(976., 712.);
    assert_eq!(t.gui.scene.year, 20.);
    assert!(t.gui.god.zoom < initial.zoom && t.gui.god.focus.y > initial.focus.y);
    assert!(t.gui.scene.crowns.manual(0).crowded());
    t.click(494., 712.);
    assert_eq!(t.gui.god.zoom, initial.zoom);
    assert_eq!(t.gui.god.focus, initial.focus);
    assert!(!t.gui.scene.crowns.manual(0).crowded());
    t.gui.god.zoom = 2.;
    t.click(976., 712.);
    assert_eq!(t.gui.god.zoom, 2.);
    assert_eq!(t.gui.god.focus, initial.focus);
}

impl Harness {
    fn right_drag(&mut self, from: Pos2, to: Pos2) {
        for (pos, pressed) in [(from, true), (to, false)] {
            self.frame(vec![Event::PointerMoved(pos)]);
            self.frame(vec![Event::PointerButton {
                pos,
                button: PointerButton::Secondary,
                pressed,
                modifiers: self.modifiers,
            }]);
        }
        self.frame(vec![]);
    }

    fn copy_drag(&mut self, from: Pos2, to: Pos2) {
        self.modifiers = Modifiers::COMMAND;
        self.pointer(from.x, from.y, true);
        self.frame(vec![Event::PointerMoved(to)]);
        self.pointer(to.x, to.y, false);
        self.modifiers = Modifiers::NONE;
        self.frame(vec![]);
    }
}

#[test]
fn map_shortcuts_swap_in_two_clicks_and_preserve_cancel_and_pan() {
    let mut t = Harness::new();
    let mut park = Park::empty();
    park.add("quillay", 0., 0., 1.24);
    t.gui.replace(park.clone());
    t.frame(vec![]);
    let pos = pos2(650., 360.);
    t.click(65., 267.);
    t.right_drag(pos, pos);
    assert!(t.gui.brush.is_none() && t.gui.swap.is_none());
    t.right_drag(pos, pos);
    assert!(t.gui.swap.is_some());
    assert_eq!(t.gui.park, park);
    t.click(112., 398.);
    assert_eq!(t.gui.park.items[0].id, "arrayan");
    t.gui.step(false);
    assert_eq!(t.gui.park, park);
    let focus = t.gui.god.focus;
    t.right_drag(pos, pos + vec2(90., 20.));
    assert!(t.gui.swap.is_none());
    assert_ne!(t.gui.god.focus, focus);
}

#[test]
fn map_shortcuts_copy_in_one_drag_without_changing_original_or_camera() {
    let mut t = Harness::new();
    let mut park = Park::empty();
    park.add("quillay", 0., 0., 1.24);
    t.gui.replace(park.clone());
    t.frame(vec![]);
    let yaw = t.gui.god.yaw;
    t.copy_drag(pos2(650., 360.), pos2(735., 400.));
    assert_eq!(t.gui.god.yaw, yaw);
    assert_eq!(t.gui.selected, Some(1));
    assert_eq!(t.gui.park.items.len(), 2);
    let copy = &t.gui.park.items[1];
    assert_eq!(copy.id, "quillay");
    assert_eq!(copy.yaw, 1.24);
    assert_ne!(copy.center(), park.items[0].center());
    assert_eq!(t.gui.park.items[0], park.items[0]);
    t.gui.step(false);
    assert_eq!(t.gui.park, park);
}

#[test]
fn map_shortcuts_copy_a_patch_plant_as_an_independent_placement() {
    let mut t = Harness::new();
    let mut park = Park::empty();
    park.patches.push(Patch {
        prior_spacing: None,
        swaps: vec![],
        seed: 123,
        points: crate::planting::rectangle([-5., -4.], [5., 4.]),
        recipe: Recipe {
            name: "Grove".into(),
            mix: vec![("quillay".into(), 1)],
            density: 0.1,
            cluster_m: 0.,
        },
    });
    t.gui.replace(park.clone());
    t.gui.set_year(0.);
    t.frame(vec![]);
    let stem = t.gui.plan.plants[0];
    let r = rect(276., 66., 748., 606.);
    let pos = t.gui.god.screen(r, glam::vec3(stem.at[0], 0., stem.at[1])) - vec2(0., 3.);
    t.right_drag(pos, pos);
    assert!(t.gui.swap.is_some());
    assert_eq!(t.gui.selected_stem, Some(stem));
    t.click(207., 94.);
    t.copy_drag(pos, pos + vec2(-50., 30.));
    assert_eq!(t.gui.selected, Some(0));
    assert!(t.gui.selected_stem.is_none());
    assert_eq!(t.gui.park.patches, park.patches);
    assert_eq!(t.gui.park.items[0].id, "quillay");
    assert_eq!(t.gui.park.items[0].yaw, stem.yaw());
    t.gui.step(false);
    assert_eq!(t.gui.park, park);
}

#[test]
fn map_shortcuts_select_visible_boardwalk_pond_or_patch_without_editing() {
    use crate::terrain::garden::{Kind, Surface};
    let mut t = Harness::new();
    let mut park = Park::empty();
    park.surfaces = vec![
        Surface {
            kind: Kind::Timber,
            points: vec![[-5., 0.], [0., 0.], [5., 0.]],
            width: 1.5,
            closed: false,
            smooth: false,
        },
        Surface {
            kind: Kind::Water,
            points: crate::planting::rectangle([-4., -4.], [4., 4.]),
            width: 2.,
            closed: true,
            smooth: false,
        },
    ];
    park.patches.push(Patch {
        prior_spacing: None,
        swaps: vec![],
        seed: 42,
        points: park.site.corners(),
        recipe: Recipe {
            name: "Clearing".into(),
            mix: vec![],
            density: 0.,
            cluster_m: 0.,
        },
    });
    t.gui.replace(park.clone());
    t.frame(vec![]);
    let r = rect(276., 66., 748., 606.);
    let camera = t.gui.god;
    for (x, z, expected) in [(0., 0., Some(0)), (0., 2.5, Some(1)), (7., 0., None)] {
        let pos = camera.screen(r, glam::vec3(x, 0., z));
        t.right_drag(pos, pos);
        assert_eq!(t.gui.ground.selected, expected);
        assert_eq!(t.gui.ground.active, expected.is_some());
        assert_eq!(t.gui.planner.selected, expected.is_none().then_some(0));
        assert_eq!(t.gui.park, park);
        t.click(244., 94.);
        assert!(!t.gui.ground.active && !t.gui.planner.active);
        assert_eq!(t.gui.god.tilt, camera.tilt);
    }
}

#[test]
fn mode_tabs_restore_camera_and_clear_a_live_ruler() {
    let mut t = Harness::new();
    t.gui.god.yaw = 0.32;
    t.gui.god.zoom = 1.63;
    t.click(349., 147.);
    t.modifiers = Modifiers::ALT;
    t.click(600., 390.);
    t.modifiers = Modifiers::NONE;
    assert!(t.gui.scale.ruler.is_some());
    t.click(478., 32.);
    assert!(t.gui.walking && t.gui.scale.ruler.is_none());
    let start = t.gui.person.focus;
    t.key(Key::W, true);
    t.key(Key::W, false);
    assert_ne!(t.gui.person.focus, start);
    t.click(545., 32.);
    assert!(t.gui.planner.active && !t.gui.walking && !t.gui.ground.active);
    t.click(635., 32.);
    assert!(t.gui.ground.active && !t.gui.walking && !t.gui.planner.active);
    t.click(545., 32.);
    assert!(t.gui.planner.active && !t.gui.ground.active);
    t.click(401., 32.);
    assert!(!t.gui.walking && !t.gui.planner.active && !t.gui.ground.active);
    assert_eq!(t.gui.god.yaw, 0.32);
    assert_eq!(t.gui.god.zoom, 1.63);
}

#[test]
fn dimensions_preview_and_pin_track_the_rendered_year() {
    let mut t = Harness::new();
    let mut park = Park::empty();
    park.add("arrayan", 0., 0., 0.);
    park.add("quillay", 5., 0., 0.);
    t.gui.replace(park.clone());
    t.frame(vec![]);
    let r = rect(276., 66., 748., 606.);
    t.click(349., 147.);
    let at = t.gui.god.screen(r, glam::Vec3::ZERO);
    let g = &t.gui;
    assert_eq!(g.height_target(g.god, r, Some(at)).unwrap().1.id, "arrayan");
    assert!(g.selected.is_none());
    t.click(at.x, at.y);
    let g = &t.gui;
    let pinned = |gui: &Gui| {
        gui.height_target(gui.god, r, None)
            .unwrap()
            .1
            .size(gui.scene.year)
            .0
    };
    let first = pinned(g);
    let second = g.god.screen(r, park.items[1].center());
    assert_eq!(
        g.height_target(g.god, r, Some(second)).unwrap().1.id,
        "quillay"
    );
    assert_eq!(g.selected, Some(0));
    t.click(976., 712.);
    assert!(pinned(&t.gui) > first);
    assert_eq!(park, t.gui.park);
}
