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

struct Choice<'a> {
    ui: &'a Ui,
    active: Care,
    hovered: Option<Care>,
    click: Option<Care>,
    demo: bool,
}
impl Choice<'_> {
    fn button(&mut self, b: Rect, name: &str, tip: &str, choice: Care) {
        let p = self.ui.painter();
        let resp = hit(self.ui, b, ("site", name)).on_hover_text(tip);
        let active = choice == self.active;
        let over = (resp.hovered() || (self.demo && name == "Water")) && !active;
        p.rect_filled(
            b,
            7,
            if active {
                TINT
            } else if over {
                SKY
            } else {
                PALE
            },
        );
        center(
            p,
            b.center() - vec2(0., 1.),
            name,
            12.6,
            if active {
                GREEN
            } else if over {
                BLUE
            } else {
                INK
            },
            true,
        );
        if over {
            self.hovered = Some(choice);
        }
        if resp.clicked() {
            self.click = Some(choice);
        }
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
        let choice = |soil, summers| Care {
            soil,
            dry: true,
            summers,
            ..care
        };
        let row = |dy: f32, i: usize, n: usize| {
            let col = (w + 4.) / n as f32;
            rect(x + i as f32 * col, y + dy, col - 4., 30.)
        };
        let mut controls = Choice {
            ui,
            active: care,
            hovered: None,
            click: None,
            demo: self.care.demo,
        };
        left(&p, at(55.), "Dry site presets", 13., MUTED, true);
        let reset = hit(ui, rect(x + w - 80., y + 43., 80., 24.), "reference")
            .on_hover_text("Original catalog sizes, intact soil and sufficient rain");
        right(55., "Reset".into(), GREEN);
        if reset.clicked() {
            controls.click = Some(Care {
                bed_m2: care.bed_m2,
                ..Default::default()
            });
        }
        for (i, (name, tip, soil, summers)) in [
            (
                "No care",
                "Compacted ground, no added water",
                Soil::Compacted,
                0,
            ),
            (
                "Water",
                "Same compacted soil, two irrigated summers",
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
            controls.button(row(70., i, 3), name, tip, choice(soil, summers));
        }

        left(&p, at(122.), "Rooting conditions", 13., INK, true);
        let b = rect(x + w - 92., y + 108., 92., 25.);
        let silty=hit(ui,b,"silt")
            .on_hover_text("Use only for silt or silt loam. Compaction may limit tree height even after shallow tilling.");
        let alt = Care {
            silty: !care.silty,
            ..care
        };
        if silty.hovered() {
            controls.hovered = Some(alt);
        }
        if silty.clicked() {
            controls.click = Some(alt);
        }
        p.rect_filled(
            b,
            6,
            if care.silty {
                TINT
            } else if silty.hovered() {
                SKY
            } else {
                PALE
            },
        );
        let mark = b.left_center() + vec2(12., 0.);
        p.circle_stroke(
            mark,
            5.,
            Stroke::new(1.3, if care.silty { GREEN } else { MUTED }),
        );
        if care.silty {
            p.circle_filled(mark, 3., GREEN);
        }
        left(
            &p,
            mark + vec2(11., -0.8),
            "Silty soil",
            12.5,
            if care.silty { GREEN } else { MUTED },
            true,
        );
        for (i, (soil, name, tip)) in [
            (
                Soil::Intact,
                "Intact",
                "Undisturbed reference. No earthwork.",
            ),
            (
                Soil::Compacted,
                "Compacted",
                "Compacted subsoil below replaced topsoil.",
            ),
            (
                Soil::Tilled,
                "Shallow till",
                "Loosen the topsoil interface. No compost.",
            ),
            (
                Soil::Rebuilt,
                "Deep + compost",
                "Loosen subsoil with compost, replace topsoil and till. Tree spread proxy only.",
            ),
        ]
        .into_iter()
        .enumerate()
        {
            controls.button(
                row(136. + (i / 2) as f32 * 34., i % 2, 2),
                name,
                tip,
                Care { soil, ..care },
            );
        }
        left(&p, at(221.), "First two summers", 13., INK, true);
        for (i, (name, tip)) in [
            (
                "Enough rain",
                "No drought penalty or height gain from added water",
            ),
            ("Dry", "Test an establishment drought in both years"),
        ]
        .into_iter()
        .enumerate()
        {
            controls.button(
                row(235., i, 2),
                name,
                tip,
                Care {
                    dry: i == 1,
                    ..care
                },
            );
        }
        left(&p, at(285.), "Supplemental irrigation", 13., INK, true);
        for (i, name) in ["None", "Year 1", "Years 1–2"].into_iter().enumerate() {
            controls.button(
                row(299., i, 3),
                name,
                "Assumes watering relieves drought for each covered summer",
                Care {
                    summers: i as u8,
                    ..care
                },
            );
        }

        if let Some(next) = controls.click
            && next != care
        {
            self.edit();
            self.park.care = next;
            self.apply_care();
            controls.hovered = None;
            ui.ctx().request_repaint();
        }
        let care = self.park.care;
        self.care.preview(controls.hovered);
        let (next, alt) = self
            .care
            .alternative
            .as_ref()
            .map_or((care, &self.catalog), |(c, a)| (*c, a));
        let comparing = next != care;
        let col = if comparing { BLUE } else { GREEN };
        let counts = &mut self.care.counts;
        counts.clear();
        counts.resize(self.catalog.plants.len(), 0usize);
        for item in &self.park.items {
            if let Some(i) = self.catalog.plants.iter().position(|s| s.id == item.id) {
                counts[i] += 1;
            }
        }
        let mut beds = 0.;
        for (patch, nums) in self.park.patches.iter().zip(&self.plan.counts) {
            for (count, n) in counts.iter_mut().zip(nums) {
                *count += n;
            }
            if patch.recipe.density > 0. {
                beds += nums.iter().sum::<usize>() as f32 / patch.recipe.density;
            }
        }
        let woody = counts
            .iter()
            .zip(&self.catalog.plants)
            .filter_map(|(n, s)| (s.group != Group::Flower).then_some(*n))
            .sum();
        let selected = self
            .selected
            .and_then(|i| self.park.items.get(i))
            .and_then(|item| self.catalog.get(&item.id))
            .filter(|s| s.group != Group::Flower);
        let trees = counts
            .iter()
            .zip(&self.catalog.plants)
            .any(|(n, s)| *n > 0 && s.group == Group::Tree);
        let measure = |cat: &Catalog| {
            if let Some(s) = selected {
                return cat.get(&s.id).unwrap().size(self.year);
            }
            let (mut h, mut d, mut total) = (0., 0., 0.);
            for (s, &n) in cat.plants.iter().zip(counts.iter()) {
                if n > 0 && (s.group == Group::Tree || (!trees && s.group == Group::Shrub)) {
                    let size = s.size(self.year);
                    total += n as f32;
                    h += size.0 * n as f32;
                    d += size.1 * n as f32;
                }
            }
            (h / total.max(1.), d / total.max(1.))
        };
        let (h, d) = measure(&self.catalog);
        let (hh, dd) = measure(alt);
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
        let area = self.park.site.area();
        let auto = if beds > 0. { beds.min(area) } else { area };
        let mut bed = care.bed_m2.unwrap_or(auto);
        let area_label = if care.bed_m2.is_some() {
            "Custom m²"
        } else if beds > 0. {
            "Est. beds m²"
        } else {
            "Site m²"
        };
        left(&p, at(479.), area_label, 12.5, INK, true);
        let input = DragValue::new(&mut bed)
            .speed(1.)
            .range(0.01..=area)
            .max_decimals(2);
        let drag=ui.place(rect(x+w-151.,y+466.,103.,26.),input)
            .on_hover_text("Edit treated area for earthwork. Automatic area uses patch counts / density or the entire site, including paths.");
        let auto_button = hit(ui, rect(x + w - 45., y + 466., 45., 26.), "auto_area");
        right(479., "Auto".into(), GREEN);
        let inputs = self.care.model.inputs(next, woody, bed);
        let soil = &self.care.model.soils[&next.soil];
        let vol = |v: f64| {
            if v < 1. {
                format!("{:.0} L", v * 1000.)
            } else {
                format!("{v:.2} m³")
            }
        };
        for (i, (name, v)) in [
            (
                format!("Water · {} weeks", inputs.weeks),
                vol(inputs.water_l / 1000.),
            ),
            (
                format!("Soil worked · {} cm", soil.work_cm),
                vol(inputs.soil_m3 as f64),
            ),
            (
                format!("Compost · {} cm", soil.compost_cm),
                vol(inputs.compost_m3 as f64),
            ),
        ]
        .into_iter()
        .enumerate()
        {
            let dy = 507. + 20. * i as f32;
            left(&p, at(dy), name, 12.4, MUTED, false);
            right(dy, v, col);
        }
        let note = format!(
            "{} woody plants × {} L/week. Full program, independent of preview year.\nTrial bulk density at 15–20 cm after five years: {} g/cm³.\nSoil affects tree spread and compacted silt can reduce height.\nDrought affects trees and shrubs. Survival is omitted.\nSources and assumptions in docs/establishment.md.",
            planner::quantity(woody),
            self.care.model.litres_per_plant_week,
            soil.bulk_density
        );
        ui.interact(
            rect(x, y + 495., w, 76.),
            ui.scope_id().with("care_notes"),
            Sense::hover(),
        )
        .on_hover_text(note);
        left(
            &p,
            at(565.),
            "Scenario estimates  ·  hover for basis",
            11.6,
            MUTED,
            false,
        );
        if bar.height() > 638. {
            p.line_segment([at(585.), at(585.) + vec2(w, 0.)], Stroke::new(1., LINE));
            left(
                &p,
                at(605.),
                format!(
                    "{} woody plants   ·   {} L / plant / week",
                    planner::quantity(woody),
                    self.care.model.litres_per_plant_week
                ),
                12.,
                INK,
                true,
            );
            left(
                &p,
                at(625.),
                "Survival and competition omitted",
                12.,
                MUTED,
                false,
            );
        }
        if drag.changed() || (auto_button.clicked() && care.bed_m2.is_some()) {
            if !drag.dragged() || drag.drag_started() {
                self.edit();
            }
            self.park.care.bed_m2 = if auto_button.clicked() {
                None
            } else {
                Some(bed)
            };
            self.dirty = true;
            ui.ctx().request_repaint();
        }
    }
}
