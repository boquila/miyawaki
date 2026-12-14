use super::*;
use crate::{
    establishment::{Care, Model, Soil},
    mesh::Vertex,
};
use std::sync::Weak;

#[test]
fn a_summer_click_previews_the_year_without_changing_the_plan() {
    let mut t = super::tests::Harness::new();
    t.gui.set_year(8.);
    t.click(399., 738.);
    t.click(225., 269.);
    assert_eq!(t.gui.year, 8.);
    let original = t.gui.park.clone();
    let steps = t.gui.history.undo.len();
    t.click(243., 277.);
    assert_eq!(t.gui.year, 20.);
    t.gui.set_year(4.);
    t.gui.playing = true;
    t.click(243., 277.);
    assert!(!t.gui.playing);
    assert_eq!(t.gui.year, 20.);
    assert_eq!(t.gui.park, original);
    assert_eq!(t.gui.history.undo.len(), steps);
}

const BLUE: Color32 = Color32::from_rgb(0, 104, 151);
const SKY: Color32 = Color32::from_rgb(219, 244, 253);

pub(super) struct Panel {
    pub reference: Catalog,
    pub model: Model,
    pub open: bool,
    alternative: Option<(Care, Catalog)>,
    before: Option<(Care, Catalog)>,
    before_scene: Option<(Weak<Scene>, Arc<Scene>)>,
    pub holding: bool,
    ghost: Option<(Weak<Scene>, Arc<Vec<Vertex>>)>,
    pub tab: Tab,
    evidence_origin: Tab,
    dragging: bool,
    counts: Vec<usize>,
}
impl Panel {
    pub fn new(reference: Catalog, message: &mut Option<(String, f64)>) -> Self {
        let model = Model::load().unwrap_or_else(|e| {
            *message = Some((format!("Using bundled soil and water data. {e}"), 14.));
            Model::bundled().unwrap_or_else(|_| {
                // A source build can contain the malformed override itself.
                *message = Some((
                    format!("Site effects disabled. Correct the data and press F5. {e}"),
                    60.,
                ));
                Model::default()
            })
        });
        Self {
            reference,
            model,
            open: false,
            alternative: None,
            before: None,
            before_scene: None,
            holding: false,
            ghost: None,
            tab: Tab::Plan,
            evidence_origin: Tab::Plan,
            dragging: false,
            counts: Vec::new(),
        }
    }
    pub fn parent(&self) -> Tab {
        if self.tab == Tab::Evidence {
            self.evidence_origin
        } else {
            Tab::Plan
        }
    }
    pub fn close(&mut self) {
        self.open = false;
        self.tab = Tab::Plan;
        self.holding = false;
        self.before_scene = None;
        self.preview(None);
    }
    pub fn remember(&mut self, care: Option<Care>) {
        self.before = care.map(|c| (c, self.model.scenario(&self.reference, c)));
        self.before_scene = None;
        self.holding = false;
    }
    pub fn visible_change(&self, cat: &Catalog, year: f32) -> bool {
        self.before.as_ref().is_some_and(|(_, old)| {
            self.counts
                .iter()
                .zip(&old.plants)
                .zip(&cat.plants)
                .any(|((&count, s), t)| count > 0 && s.size(year) != t.size(year))
        })
    }
    pub fn previewing(&self) -> bool {
        self.alternative.is_some()
    }
    pub fn showing_ghost(&self) -> bool {
        self.ghost.as_ref().is_some_and(|(_, m)| !m.is_empty())
    }

    // Generate the previous treatment on demand with the same inventory and
    // camera. Never swap the live catalog used for picking, saving or export.
    pub fn displayed(
        &mut self,
        scene: &Arc<Scene>,
        park: &Park,
        plan: &Plan,
        season: Season,
    ) -> Arc<Scene> {
        let Some((_, cat)) = self.before.as_ref().filter(|_| self.open && self.holding) else {
            return scene.clone();
        };
        if let Some((key, prior)) = &self.before_scene
            && key.as_ptr() == Arc::as_ptr(scene)
        {
            return prior.clone();
        }
        let mut prior = Arc::new(Scene::default());
        crate::landscape::Builder::default().update(
            &mut prior,
            park,
            cat,
            plan,
            scene.scope,
            season,
            scene.year,
            None,
        );
        self.before_scene = Some((Arc::downgrade(scene), prior.clone()));
        prior
    }
    fn preview(&mut self, choice: Option<Care>) {
        if self.alternative.as_ref().map(|a| a.0) != choice {
            self.ghost = None;
            self.alternative = choice.map(|c| (c, self.model.scenario(&self.reference, c)));
        }
    }

    // Reuse the actual silhouette at the displayed age, seed and LOD.
    // Re-scale around each root. A stationary hover never streams it twice.
    pub fn overlay(
        &mut self,
        scene: &Arc<Scene>,
        park: &Park,
        cat: &Catalog,
    ) -> Option<Arc<Vec<Vertex>>> {
        let (_, alt) = self.alternative.as_ref()?;
        if let Some((source, mesh)) = &self.ghost
            && source.as_ptr() == Arc::as_ptr(scene)
        {
            return Some(mesh.clone());
        }
        let mut mesh = Vec::new();
        let scale: Vec<_> = cat
            .plants
            .iter()
            .zip(&alt.plants)
            .map(|(s, t)| {
                let (h, d) = s.size(scene.year);
                let (th, td) = t.size(scene.year);
                (td / d, th / h)
            })
            .collect();
        for (i, range) in scene.items.iter().enumerate() {
            let (k, [x, z]) = if let Some(item) = park.items.get(i) {
                let Some(k) = cat.plants.iter().position(|s| s.id == item.id) else {
                    continue;
                };
                (k, [item.x, item.z])
            } else {
                let p = scene.generated[i - park.items.len()];
                (p.species, p.at)
            };
            let (w, h) = scale[k];
            if (w, h) == (1., 1.) {
                continue;
            }
            mesh.extend(
                scene.mesh.vertices[range.clone()]
                    .iter()
                    .map(|&[a, b, c, color]| [x + (a - x) * w, b * h, z + (c - z) * w, color]),
            );
        }
        let mesh = Arc::new(mesh);
        self.ghost = Some((Arc::downgrade(scene), mesh.clone()));
        Some(mesh)
    }
}

mod costs;
pub(super) mod editor;
mod results;
use editor::{Action, Tab, volume};

struct Inventory {
    woody: usize,
    trees: bool,
    beds: f32,
}
impl Inventory {
    fn count(counts: &mut Vec<usize>, park: &Park, plan: &Plan, cat: &Catalog) -> Self {
        counts.clear();
        counts.resize(cat.plants.len(), 0usize);
        for item in &park.items {
            if let Some(i) = cat.plants.iter().position(|s| s.id == item.id) {
                counts[i] += 1;
            }
        }
        let mut beds = 0.;
        for (patch, nums) in park.patches.iter().zip(&plan.counts) {
            for (count, n) in counts.iter_mut().zip(nums) {
                *count += n;
            }
            if patch.recipe.density > 0. {
                beds += nums.iter().sum::<usize>() as f32 / patch.recipe.density;
            }
        }
        let woody = counts
            .iter()
            .zip(&cat.plants)
            .filter_map(|(n, s)| (s.group != Group::Flower).then_some(*n))
            .sum();
        let trees = counts
            .iter()
            .zip(&cat.plants)
            .any(|(n, s)| *n > 0 && s.group == Group::Tree);
        Self { woody, trees, beds }
    }
    fn measure(
        &self,
        counts: &[usize],
        selected: Option<&Species>,
        cat: &Catalog,
        year: f32,
    ) -> (f32, f32) {
        if let Some(s) = selected {
            return cat.get(&s.id).unwrap().size(year);
        }
        let mut totals = [0_f64; 3];
        let group = if self.trees {
            Group::Tree
        } else {
            Group::Shrub
        };
        for (s, &n) in cat.plants.iter().zip(counts) {
            if n > 0 && s.group == group {
                let (h, d) = s.size(year);
                totals[0] += h as f64 * n as f64;
                totals[1] += d as f64 * n as f64;
                totals[2] += n as f64;
            }
        }
        (
            (totals[0] / totals[2].max(1.)) as f32,
            (totals[1] / totals[2].max(1.)) as f32,
        )
    }

    fn water_gain(
        &self,
        panel: &Panel,
        selected: Option<&Species>,
        c: Care,
        index: usize,
    ) -> (f32, bool) {
        let group = if self.trees {
            Group::Tree
        } else {
            Group::Shrub
        };
        let mut sum = 0.;
        let mut count = 0;
        let mut estimated = false;
        for (s, n) in panel.reference.plants.iter().zip(&panel.counts) {
            let weight = match selected {
                Some(plant) => usize::from(s.id == plant.id),
                None if s.group == group => *n,
                None => 0,
            };
            if weight > 0 {
                let (gain, fallback) = panel.model.water_gain(s, c, index);
                sum += gain * weight as f32;
                count += weight;
                estimated |= fallback;
            }
        }
        (sum / count.max(1) as f32, estimated)
    }
}
impl Gui {
    pub(super) fn close_care(&mut self) {
        self.care.close();
        if self.planner.active {
            self.cancel();
        }
    }

    pub(super) fn apply_care(&mut self) {
        self.catalog = self
            .care
            .model
            .scenario(&self.care.reference, self.park.care);
        self.care.preview(None);
        if let Some(c) = &mut self.comparison {
            c.invalidate();
        }
        self.dirty = true;
    }

    pub(super) fn care_panel(&mut self, ui: &mut Ui, bar: Rect) {
        if self.care.before.is_none() && self.park.prior_care.is_some() {
            self.care.remember(self.park.prior_care);
        }
        let x = bar.left() + 17.;
        let y = bar.top();
        let w = bar.width() - 34.;
        let p = ui.painter().clone();
        p.line_segment([bar.right_top(), bar.right_bottom()], Stroke::new(1., LINE));
        let page = self.care.tab;
        let home = page == Tab::Plan;
        let mut next_page = page;
        if tool(
            ui,
            rect(x + w - 30., y + 13., 30., 30.),
            Icon::Close,
            "Return to design",
            false,
        ) {
            self.close_care();
            ui.ctx().request_repaint();
            return;
        }
        if home {
            left(&p, pos2(x, y + 28.), "Soil & water", 21., INK, true);
        } else {
            let back = rect(x, y + 11., 135., 33.);
            let resp = hit(ui, back, "care_back");
            left(
                &p,
                back.left_center(),
                match self.care.parent() {
                    Tab::Soil => "←  Soil & materials",
                    Tab::Water => "←  Water by year",
                    Tab::Changes => "←  Miyawaki",
                    _ => "←  Soil & water",
                },
                14.,
                if resp.hovered() { INK } else { GREEN },
                true,
            );
            if resp.clicked() {
                next_page = self.care.parent();
            }
            let title = match page {
                Tab::Soil => "Soil & materials",
                Tab::Water => "Water by year",
                Tab::Changes => "Miyawaki method",
                Tab::Evidence => "How reliable is this?",
                Tab::Budget => "Costs & limits",
                Tab::Plan => unreachable!(),
            };
            left(&p, pos2(x, y + 62.), title, 19., INK, true);
        }
        if self.care.model.soils.is_empty() {
            left(
                &p,
                pos2(x, y + 92.),
                "Site effects disabled",
                14.,
                INK,
                true,
            );
            left(
                &p,
                pos2(x, y + 117.),
                "Fix data/establishment.json",
                13.,
                MUTED,
                false,
            );
            left(
                &p,
                pos2(x, y + 139.),
                "and press F5 to reload.",
                13.,
                MUTED,
                false,
            );
            return;
        }
        let care = self.park.care;
        if !ui.input(|i| i.pointer.primary_down()) {
            self.care.dragging = false;
        }
        let inv = Inventory::count(&mut self.care.counts, &self.park, &self.plan, &self.catalog);
        let area = self.park.site.area();
        let auto = if inv.beds > 0. {
            inv.beds.min(area)
        } else {
            area
        };
        let bed = care.bed_m2.unwrap_or(auto);
        let selected = self
            .selected
            .and_then(|i| self.park.items.get(i))
            .and_then(|item| self.catalog.get(&item.id))
            .or_else(|| self.selected_stem.map(|s| &self.catalog.plants[s.species]));
        let mut edit = editor::Editor::new(&self.care.model, &self.park, bed, inv.woody);
        let footer = if home {
            y + 313.
        } else if page == Tab::Budget {
            bar.bottom()
        } else {
            bar.bottom() - 201.
        };
        if home {
            if let Some(page) = edit.home(ui, rect(x, y, w, 313.)) {
                next_page = page;
            }
        } else {
            let sub = rect(x, y + 84., w + 6., footer - y - 94.);
            let mut child =
                ui.new_child(UiBuilder::new().id_salt(("care_body", page)).max_rect(sub));
            child.set_clip_rect(sub);
            child.spacing_mut().scroll = egui::style::ScrollStyle::thin();
            child.spacing_mut().item_spacing = vec2(4., 6.);
            child.style_mut().visuals.widgets.inactive.weak_bg_fill = PALE;
            child.style_mut().visuals.widgets.hovered.weak_bg_fill = TINT;
            // Both the main timeline and year buttons edit the displayed
            // growing season. At planting the first summer is still ahead.
            let mut index = (self.year.ceil() as usize).saturating_sub(1);
            ScrollArea::vertical()
                .id_salt(("care_scroll", page, self.park.prior_care.is_some()))
                .auto_shrink([false, false])
                .show(&mut child, |ui| {
                    ui.set_width(ui.available_width() - 5.);
                    match page {
                        Tab::Soil => {
                            edit.soil(ui);
                            edit.area(ui, area);
                        }
                        Tab::Water => edit.water(ui, &mut index, |i| {
                            (!selected.is_some_and(|s| s.group == Group::Flower))
                                .then(|| inv.water_gain(&self.care, selected, care, i))
                        }),
                        Tab::Changes => edit.changes(ui, &self.catalog),
                        Tab::Budget => edit.costs(ui),
                        Tab::Evidence => {
                            results::evidence(ui, &self.care, &inv, selected, care, self.year)
                        }
                        Tab::Plan => unreachable!(),
                    }
                });
        }
        let (action, hovered) = (edit.action, edit.hovered);
        if action == Action::Export {
            if let Some(path) = rfd::FileDialog::new()
                .add_filter("Cost estimate", &["csv"])
                .set_file_name("care-costs.csv")
                .save_file()
            {
                let result = files::write_bytes(
                    &path,
                    edit.estimate()
                        .csv(self.park.pricing, bed, inv.woody)
                        .as_bytes(),
                );
                self.notify(
                    ui.ctx(),
                    result
                        .err()
                        .map_or_else(|| "Estimate saved".to_owned(), |e| e.to_string()),
                );
            }
            return;
        }
        if edit.proposed.is_some() {
            self.preview.request = edit.proposed;
        }
        self.care.preview(hovered);
        let result = rect(x, footer, w, bar.bottom() - footer);
        if page != Tab::Budget {
            let report = results::Report {
                panel: &self.care,
                inv: &inv,
                selected,
                catalog: &self.catalog,
                care,
                year: self.year,
                bed,
            };
            let (why, scrub) = report.draw(ui, result, &mut self.preview);
            if let Some(age) = scrub {
                self.playing = false;
                self.set_year(age);
                ui.ctx().request_repaint();
            }
            if why {
                next_page = if page == Tab::Evidence {
                    self.care.parent()
                } else {
                    self.care.evidence_origin = page;
                    Tab::Evidence
                };
            }
        }
        if next_page != page {
            if next_page == Tab::Water {
                self.playing = false;
            }
            self.care.tab = next_page;
            self.care.preview(None);
            ui.ctx().request_repaint();
        }
        if action != Action::None {
            self.care_action(ui.ctx(), action);
            ui.ctx().request_repaint();
        }
    }

    fn care_action(&mut self, ctx: &Context, action: Action) {
        if let Action::ViewSummer(index) = action {
            self.playing = false;
            self.set_year((index + 1) as f32);
            return;
        }
        if let Action::Pricing(p, dragging) = action {
            if !self.care.dragging {
                self.history.record(&self.park);
            }
            self.care.dragging = dragging;
            self.park.pricing = p;
            return;
        }
        if let Action::Care(c, dragging) = action {
            self.playing = false;
            if let Err(e) = c.validate(self.park.site.area()) {
                self.notify(ctx, e);
                return;
            }
            if !self.care.dragging {
                self.care.remember(Some(self.park.care));
                self.edit();
            }
            self.care.dragging = dragging;
            let model = &self.care.model;
            let old = std::mem::replace(&mut self.park.care, c);
            if model.rooting(old) != model.rooting(c)
                || model
                    .schedule(old)
                    .into_iter()
                    .zip(model.schedule(c))
                    .enumerate()
                    .any(|(i, (a, b))| {
                        a.dry != b.dry || (a.dry && model.relief(i, a) != model.relief(i, b))
                    })
            {
                self.apply_care();
            } else {
                self.care.preview(None);
            }
            return;
        }
        if action == Action::Draw {
            match self.grove_recipe().cloned() {
                Ok(recipe) => {
                    self.care.close();
                    self.change_view(false);
                    self.open_planner();
                    self.choose_patch(None);
                    self.planner.recipe = recipe;
                    self.planner.drawing = true;
                }
                Err(e) => self.notify(ctx, e),
            }

            return;
        }
        let next =
            match Self::propose_treatment(&self.park, &self.catalog, &self.care.model, action) {
                Ok(next) => next,
                Err(e) => {
                    self.notify(ctx, e);
                    return;
                }
            };
        match action {
            Action::Density(_) => {}
            Action::Toggle if next.prior_care.is_some() => self.care.tab = Tab::Changes,
            _ => self.care.tab = Tab::Plan,
        }
        if next != self.park {
            if next.care != self.park.care {
                self.care.remember(Some(self.park.care));
            }
            self.edit();
            let layout = next.patches != self.park.patches;
            self.park = next;
            if layout {
                self.clear_stem();
                self.choose_patch(None);
            }
            self.apply_care();
        }
    }
    // A method can change spacing as well as growth. Use the same candidate
    // for the full scene preview and for the actual edit.
    pub(super) fn propose_treatment(
        park: &Park,
        catalog: &Catalog,
        model: &Model,
        action: Action,
    ) -> Result<Park, String> {
        let mut next = park.clone();
        match action {
            Action::Reset => {
                next.finish_method(true);
                next.care = Care {
                    bed_m2: next.care.bed_m2,
                    ..Default::default()
                };
            }
            Action::Toggle if next.prior_care.is_some() => next.finish_method(true),
            Action::Toggle => next.enable_method(catalog, model)?,
            Action::Accept => next.finish_method(false),
            Action::Density(n) => {
                for patch in &mut next.patches {
                    if let Some([density, cluster]) = patch.prior_spacing
                        && patch.recipe.density > 0.
                    {
                        patch.recipe.density = n.unwrap_or(density);
                        patch.recipe.cluster_m = if n.is_some() { 0. } else { cluster };
                    }
                }
            }
            _ => return Err("Choose a soil or planting treatment.".into()),
        }
        next.validate(catalog)?;
        Ok(next)
    }
}
