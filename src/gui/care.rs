use super::*;
use crate::{
    establishment::{Care, Model, Soil},
    mesh::Vertex,
};
use std::sync::Weak;

const BLUE: Color32 = Color32::from_rgb(0, 104, 151);
const SKY: Color32 = Color32::from_rgb(219, 244, 253);

pub(super) struct Panel {
    pub reference: Catalog,
    pub model: Model,
    pub open: bool,
    alternative: Option<(Care, Catalog)>,
    ghost: Option<(Weak<Scene>, Arc<Vec<Vertex>>)>,
    pub demo: bool,
    pub tab: Tab,
    pub summer: usize,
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
            ghost: None,
            demo: false,
            tab: Tab::Plan,
            summer: 2,
            dragging: false,
            counts: Vec::new(),
        }
    }
    pub fn close(&mut self) {
        self.open = false;
        self.preview(None);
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

pub(super) mod editor;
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
        let x = bar.left() + 17.;
        let y = bar.top();
        let w = bar.width() - 34.;
        let p = ui.painter().clone();
        p.line_segment([bar.right_top(), bar.right_bottom()], Stroke::new(1., LINE));
        let at = |dy| pos2(x, y + dy);
        let right = |dy, text: String, c| {
            label(
                &p,
                at(dy) + vec2(w, 0.),
                text,
                12.4,
                c,
                true,
                Align2::RIGHT_CENTER,
            )
        };
        left(&p, at(28.), "Soil & water", 21., INK, true);
        if tool(
            ui,
            rect(x + w - 30., y + 13., 30., 30.),
            Icon::Close,
            "Return to design",
            false,
        ) {
            self.care.close();
            ui.ctx().request_repaint();
            return;
        }
        if self.care.model.soils.is_empty() {
            left(&p, at(60.), "Site effects disabled", 14., INK, true);
            left(
                &p,
                at(86.),
                "Fix data/establishment.json",
                13.,
                MUTED,
                false,
            );
            left(&p, at(107.), "and press F5 to reload.", 13., MUTED, false);
            return;
        }
        let care = self.park.care;
        if !ui.input(|i| i.pointer.primary_down()) {
            self.care.dragging = false;
        }
        let inv = Inventory::count(&mut self.care.counts, &self.park, &self.plan, &self.catalog);
        let Inventory { woody, trees, beds } = inv;
        let area = self.park.site.area();
        let auto = if beds > 0. { beds.min(area) } else { area };
        let mut bed = care.bed_m2.unwrap_or(auto);
        let selected = self
            .selected
            .and_then(|i| self.park.items.get(i))
            .and_then(|item| self.catalog.get(&item.id))
            .or_else(|| self.selected_stem.map(|s| &self.catalog.plants[s.species]))
            .filter(|s| s.group != Group::Flower);
        let footer = bar.bottom() - 172.;
        let mut edit =
            editor::Editor::new(&self.care.model, self.care.demo, &self.park, bed, woody);
        left(&p, at(55.), "Dry site presets", 13., MUTED, true);
        let reset = hit(ui, rect(x + w - 80., y + 43., 80., 24.), "reference")
            .on_hover_text("Restore catalog settings and original spacing");
        right(55., "Reset".into(), GREEN);
        if reset.clicked() {
            edit.action = Action::Reset;
        }
        for (i, (name, tip, soil, summers)) in [
            (
                "No care",
                "Compacted ground, three dry summers, no added water",
                Soil::Compacted,
                0,
            ),
            (
                "Water",
                "Compacted ground, irrigate the first two of three dry summers",
                Soil::Compacted,
                2,
            ),
            (
                "Full prep",
                "Deep loosening with compost and two irrigated summers",
                Soil::Rebuilt,
                2,
            ),
        ]
        .into_iter()
        .enumerate()
        {
            let c = edit.model.dry_site(care, soil, summers);
            let col = (w + 4.) / 3.;
            edit.choice(
                ui,
                rect(x + col * i as f32, y + 70., col - 4., 30.),
                name,
                tip,
                c,
                c == care,
            );
        }
        let toggle = rect(x, y + 111., w, 37.);
        let resp = hit(ui, toggle, "method_switch")
            .on_hover_text("Switch off to restore previous settings and spacing.");
        let active = self.park.prior_care.is_some();
        let custom = self.park.prior_care.is_some_and(|prior| {
            self.care.model.method(prior) != care
                || self.park.patches.iter().any(|patch| {
                    patch.prior_spacing.is_some()
                        && (patch.recipe.density != self.care.model.miyawaki.density
                            || patch.recipe.cluster_m != 0.)
                })
        });
        p.rect_filled(
            toggle,
            8,
            if active {
                TINT
            } else if resp.hovered() {
                LINE
            } else {
                PALE
            },
        );
        left(
            &p,
            toggle.left_center() + vec2(10., -1.),
            if custom {
                "Miyawaki · custom"
            } else {
                "Miyawaki method"
            },
            14.,
            if active { GREEN } else { INK },
            true,
        );
        let q = toggle.right_center() - vec2(28., 0.);
        p.rect_filled(
            Rect::from_center_size(q, vec2(34., 19.)),
            10,
            if active {
                GREEN
            } else {
                Color32::from_rgb(157, 175, 169)
            },
        );
        p.circle_filled(q + vec2(if active { 7.5 } else { -7.5 }, 0.), 7., WHITE);
        if resp.clicked() {
            edit.action = Action::Toggle;
        }
        let width = (w - 2.) / 4.;
        for (i, (label, t)) in [
            ("Plan", Tab::Plan),
            ("Soil", Tab::Soil),
            ("Water", Tab::Water),
            ("Changes", Tab::Changes),
        ]
        .into_iter()
        .enumerate()
        {
            let b = rect(x + width * i as f32, y + 154., width, 32.);
            let r = hit(ui, b, ("care_tab", i));
            if r.clicked() {
                self.care.tab = t;
                ui.ctx().request_repaint();
            }
            let on = self.care.tab == t;
            center(
                &p,
                b.center(),
                label,
                12.7,
                if on || r.hovered() { GREEN } else { MUTED },
                true,
            );
            p.line_segment(
                [b.left_bottom(), b.right_bottom()],
                Stroke::new(if on { 2.5 } else { 1. }, if on { GREEN } else { LINE }),
            );
        }
        let sub = rect(x, y + 192., w + 6., footer - y - 202.);
        let mut child = ui.new_child(UiBuilder::new().id_salt("care_body").max_rect(sub));
        child.set_clip_rect(sub);
        child.spacing_mut().scroll = egui::style::ScrollStyle::thin();
        child.spacing_mut().item_spacing = vec2(4., 6.);
        child.style_mut().visuals.widgets.inactive.weak_bg_fill = PALE;
        child.style_mut().visuals.widgets.hovered.weak_bg_fill = TINT;
        let mut index = self.care.summer;
        ScrollArea::vertical()
            .id_salt(("care_scroll", self.care.tab, active))
            .scroll_bar_visibility(scroll_area::ScrollBarVisibility::AlwaysVisible)
            .auto_shrink([false, false])
            .show(&mut child, |ui| {
                ui.set_width(ui.available_width() - 5.);
                match self.care.tab {
                    Tab::Plan => edit.overview(ui),
                    Tab::Soil => edit.soil(ui),
                    Tab::Water => {
                        edit.water(ui, &mut index, |i| {
                            inv.water_gain(&self.care, selected, care, i)
                        });
                    }
                    Tab::Changes => edit.changes(ui, &self.catalog),
                }
            });
        self.care.summer = index;
        let (action, hovered) = (edit.action, edit.hovered);
        self.care.preview(hovered);
        let (next, alt) = self
            .care
            .alternative
            .as_ref()
            .map_or((care, &self.catalog), |(c, a)| (*c, a));
        let comparing = next != care;
        let col = if comparing { BLUE } else { GREEN };
        let counts = &self.care.counts;
        let (h, d) = inv.measure(counts, selected, &self.catalog, self.year);
        let (hh, dd) = inv.measure(counts, selected, alt, self.year);
        let y = footer - 342.;
        let at = |dy| pos2(x, y + dy);
        let box_r = rect(x, y + 342., w, 89.);
        p.rect_filled(box_r, 9, if comparing { SKY } else { TINT });
        let title = selected.map_or(if trees { "Mean tree" } else { "Mean shrub" }, |s| &s.name);
        left(
            &p.with_clip_rect(box_r.shrink(5.)),
            at(358.) + vec2(10., 0.),
            if woody == 0 {
                "Plant trees or shrubs to compare".into()
            } else {
                format!("{title}   ·   Year {:.1}", self.year)
            },
            13.,
            col,
            true,
        );
        for (i, (name, a, b)) in [("Height", h, hh), ("Spread", d, dd)]
            .into_iter()
            .enumerate()
        {
            let q = at(382. + 21. * i as f32);
            left(&p, q + vec2(10., 0.), name, 12.8, INK, false);
            let text = if woody == 0 {
                "—".into()
            } else if comparing {
                format!("{a:.2} → {b:.2} m")
            } else {
                format!("{a:.2} m")
            };
            label(
                &p,
                q + vec2(w - 10., 0.),
                text,
                14.,
                col,
                true,
                Align2::RIGHT_CENTER,
            );
        }
        left(
            &p,
            at(449.),
            if comparing
                && !(0..counts.len()).any(|i| {
                    counts[i] > 0
                        && self.catalog.plants[i].size(self.year) != alt.plants[i].size(self.year)
                })
            {
                "No size change at this age"
            } else if comparing {
                "Blue ghost · click to apply"
            } else {
                "Hover an option to preview"
            },
            12.6,
            col,
            true,
        );
        let inputs = self.care.model.inputs(next, woody, bed);
        left(
            &p,
            at(474.),
            format!(
                "{} woody · {} wk · {} water",
                planner::quantity(woody),
                inputs.weeks,
                volume(inputs.water_l / 1000.)
            ),
            12.,
            INK,
            true,
        );
        let area_label = if care.bed_m2.is_some() {
            "Custom m²"
        } else if beds > 0. {
            "Est. bed m²"
        } else {
            "Site m²"
        };
        left(&p, at(498.), area_label, 12.5, INK, true);
        let input = DragValue::new(&mut bed)
            .speed(1.)
            .range(0.01..=area)
            .max_decimals(2);
        let drag = ui.place(rect(x + w - 151., y + 485., 103., 26.), input)
            .on_hover_text("Treated area for material quantities only. Auto estimates patch area from counts / density or uses the gross site.");
        let auto_button = hit(ui, rect(x + w - 45., y + 485., 45., 26.), "auto_area");
        label(
            &p,
            at(498.) + vec2(w, 0.),
            "Auto",
            12.5,
            GREEN,
            true,
            Align2::RIGHT_CENTER,
        );
        if drag.changed() || (auto_button.clicked() && care.bed_m2.is_some()) {
            if !self.care.dragging {
                self.edit();
            }
            self.care.dragging = drag.dragged();
            self.park.care.bed_m2 = if auto_button.clicked() {
                None
            } else {
                Some(bed)
            };
            self.dirty = true;
            ui.ctx().request_repaint();
        }
        if action != Action::None {
            self.care_action(ui.ctx(), action);
            ui.ctx().request_repaint();
        }
    }

    fn care_action(&mut self, ctx: &Context, action: Action) {
        if let Action::Care(c, dragging) = action {
            if let Err(e) = c.validate(self.park.site.area()) {
                self.notify(ctx, e);
                return;
            }
            if !self.care.dragging {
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
        let mut next = self.park.clone();
        match action {
            Action::None => return,
            Action::Care(..) => unreachable!(),
            Action::Reset => {
                next.finish_method(true);
                next.care = Care {
                    bed_m2: next.care.bed_m2,
                    ..Default::default()
                };
                self.care.tab = Tab::Plan;
            }
            Action::Toggle => {
                if next.prior_care.is_some() {
                    next.finish_method(true);
                    self.care.tab = Tab::Plan;
                } else {
                    if let Err(e) = next.enable_method(&self.catalog, &self.care.model) {
                        self.notify(ctx, e);
                        return;
                    }
                    self.care.tab = Tab::Changes;
                }
            }
            Action::Accept => {
                next.finish_method(false);
                self.care.tab = Tab::Plan;
            }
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
            Action::Draw => {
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
        }
        if let Err(e) = next.validate(&self.catalog) {
            self.notify(ctx, e);
            return;
        }
        if next != self.park {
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
}
