use super::*;
use crate::establishment::{Layers, Summer};

#[derive(Clone, Copy, Hash, PartialEq, Eq, Debug)]
pub(in crate::gui) enum Tab {
    Plan,
    Soil,
    Water,
    Changes,
    Evidence,
    Budget,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub(in crate::gui) enum Action {
    None,
    ViewSummer(usize),
    Care(Care, bool),
    Pricing(crate::budget::Pricing, bool),
    Export,
    Reset,
    Toggle,
    Accept,
    Density(Option<f32>),
    Draw,
}
pub(super) fn volume(v: f64) -> String {
    if v > 0. && v < 0.001 {
        "<1 L".into()
    } else if v < 1. {
        format!("{:.0} L", v * 1000.)
    } else if v >= 1000. {
        format!("{} m³", planner::quantity(v.round() as usize))
    } else {
        format!("{v:.2} m³")
    }
}
#[test]
fn sub_litre_amounts_stay_distinct_from_no_water() {
    assert_eq!(volume(0.), "0 L");
    assert_eq!(volume(0.0001), "<1 L");
    assert_eq!(volume(0.001), "1 L");
    assert_eq!(volume(1.), "1.00 m³");
}

pub(super) fn note(ui: &mut Ui, msg: impl Into<String>) {
    ui.add(Label::new(RichText::new(msg).size(12.).color(MUTED)).wrap());
}
pub(super) fn row(ui: &mut Ui, h: f32) -> Rect {
    ui.allocate_space(vec2(ui.available_width(), h)).1
}
pub(super) fn heading(ui: &mut Ui, text: impl ToString) {
    let b = row(ui, 19.);
    left(ui.painter(), b.left_center(), text, 13., INK, true);
}
pub(super) fn value(ui: &mut Ui, name: &str, v: impl ToString, col: Color32) {
    let b = row(ui, 17.);
    left(ui.painter(), b.left_center(), name, 12.4, MUTED, false);
    label(
        ui.painter(),
        b.right_center(),
        v,
        12.4,
        col,
        true,
        Align2::RIGHT_CENTER,
    );
}
fn cell(r: Rect, i: usize, n: usize) -> Rect {
    let w = (r.width() + 4.) / n as f32;
    rect(r.left() + w * i as f32, r.top(), w - 4., r.height())
}
fn chip(ui: &Ui, b: Rect, text: &str, on: bool, watered: bool) -> Response {
    let resp = hit(ui, b, (ui.next_auto_id(), text));
    // Blue is a saved irrigation state in the year grid. A pointer alone
    // must not make an unwatered summer look irrigated.
    let (fg, bg) = if on {
        (GREEN, TINT)
    } else if watered {
        (BLUE, SKY)
    } else if resp.hovered() {
        (INK, LINE)
    } else {
        (INK, PALE)
    };
    ui.painter().rect_filled(b, 7, bg);
    center(
        ui.painter(),
        b.center() - vec2(0., 0.6),
        text,
        12.6,
        fg,
        true,
    );
    resp
}
pub(super) fn with_schedule(mut c: Care, s: [Summer; LAST_YEAR]) -> Care {
    c.summers = s.iter().take_while(|r| r.irrigate).count() as u8;
    c.dry = s.iter().any(|r| r.dry);
    c.schedule = Some(s);
    c
}
fn layer_care(mut c: Care, l: Layers) -> Care {
    c.layers = Some(l);
    c
}
pub(super) struct Editor<'a> {
    pub model: &'a Model,
    pub(super) park: &'a Park,
    pub(super) area: f32,
    pub(super) woody: usize,
    pub action: Action,
    pub hovered: Option<Care>,
    pub proposed: Option<Change>,
}
impl<'a> Editor<'a> {
    pub fn new(model: &'a Model, park: &'a Park, area: f32, woody: usize) -> Self {
        Self {
            model,
            park,
            area,
            woody,
            action: Action::None,
            hovered: None,
            proposed: None,
        }
    }
    fn option(&mut self, resp: Response, action: Action) {
        if resp.clicked() {
            self.action = action;
        } else if resp.hovered() {
            match action {
                Action::Care(c, _) => self.hovered = Some(c),
                Action::ViewSummer(i) => self.proposed = Some(Change::Year((i + 1) as f32)),
                _ => self.proposed = Some(Change::Treatment(action)),
            }
        }
    }
    pub fn choice(&mut self, ui: &Ui, b: Rect, name: &str, tip: &str, choice: Care, active: bool) {
        let resp = chip(ui, b, name, active, false).on_hover_text(tip);
        if !active {
            self.option(resp, Action::Care(choice, false));
        }
    }
    fn edit(&mut self, resp: &Response, c: Care) {
        if resp.changed() {
            self.action = Action::Care(c, resp.dragged());
        }
    }
    pub fn home(&mut self, ui: &Ui, body: Rect) -> Option<Tab> {
        let c = self.park.care;
        let (x, y, w) = (body.left(), body.top(), body.width());
        let p = ui.painter();
        let mut next = None;
        let schedule = self.model.schedule(c);
        let b = rect(x, y + 59., w, 44.);
        let resp = hit(ui, b, "open_ground");
        p.rect(
            b,
            8,
            if resp.hovered() { TINT } else { WHITE },
            Stroke::new(1., LINE),
            StrokeKind::Inside,
        );
        left(p, b.left_center() + vec2(12., 0.), "Soil", 14., INK, true);
        let layers = self.model.layers(c);
        let default_layers = self.model.layers(Care { layers: None, ..c });
        let soil = if layers.work_cm != default_layers.work_cm
            || layers.compost_cm != default_layers.compost_cm
            || layers.leaves_cm > 0.
        {
            "Custom mix"
        } else {
            match c.soil {
                Soil::Intact => "Intact",
                Soil::Compacted => "Compacted",
                Soil::Tilled => "Shallow till",
                Soil::Rebuilt => "Deep + compost",
            }
        };
        label(
            p,
            b.right_center() - vec2(32., 0.),
            soil,
            13.4,
            MUTED,
            false,
            Align2::RIGHT_CENTER,
        );
        center(p, b.right_center() - vec2(15., 1.), "›", 21., GREEN, true);
        if resp.clicked() {
            next = Some(Tab::Soil);
        }
        let rainy = schedule.iter().all(|s| !s.dry);
        let dry = schedule.iter().enumerate().all(|(i, s)| s.dry == (i < 3));
        left(
            p,
            pos2(x, y + 128.),
            if rainy || dry {
                "Summer rain"
            } else {
                "Summer rain · custom"
            },
            14.,
            INK,
            true,
        );
        for (i, name) in ["Enough rain", "Dry years 1–3"].into_iter().enumerate() {
            let mut seasons = schedule;
            for (j, s) in seasons.iter_mut().enumerate() {
                s.dry = i == 1 && j < 3;
            }
            self.choice(
                ui,
                cell(rect(x, y + 143., w, 34.), i, 2),
                name,
                "Set rainfall for the site. By year lets you choose individual dry summers.",
                with_schedule(c, seasons),
                seasons == schedule,
            );
        }
        let count = schedule.iter().take_while(|s| s.irrigate).count();
        let custom = count > 3 || schedule[count..].iter().any(|s| s.irrigate);
        left(
            p,
            pos2(x, y + 203.),
            if custom {
                "Watering · custom"
            } else {
                "Water from planting"
            },
            14.,
            INK,
            true,
        );
        let years = rect(x + w - 78., y + 189., 78., 29.);
        let resp = hit(ui, years, "open_water");
        label(
            p,
            years.right_center(),
            "By year  ›",
            13.,
            if resp.hovered() { INK } else { GREEN },
            true,
            Align2::RIGHT_CENTER,
        );
        if resp.clicked() {
            next = Some(Tab::Water);
        }
        for (i, name) in ["None", "1 yr", "2 yrs", "3 yrs"].into_iter().enumerate() {
            let mut seasons = schedule;
            for (j, s) in seasons.iter_mut().enumerate() {
                s.irrigate = j < i;
            }
            self.choice(
                ui,
                cell(rect(x, y + 219., w, 34.), i, 4),
                name,
                "Set consecutive irrigation years. Existing doses are kept.",
                with_schedule(c, seasons),
                seasons == schedule,
            );
        }
        for (i, (page, name)) in [
            (
                Tab::Changes,
                if self.park.prior_care.is_some() {
                    "Miyawaki on  ›"
                } else {
                    "Miyawaki  ›"
                },
            ),
            (Tab::Budget, "Costs & limits  ›"),
        ]
        .into_iter()
        .enumerate()
        {
            let b = cell(rect(x, y + 269., w, 32.), i, 2);
            let resp = hit(ui, b, ("more", page));
            if resp.hovered() {
                p.rect_filled(b, 7, PALE);
            }
            let prices = self.park.pricing;
            if page == Tab::Budget
                && (prices.budget_clp > 0 || prices.annual_m3 > 0.)
                && self.estimate().over_limit(prices)
            {
                center(
                    p,
                    b.center(),
                    "Costs · over limit ›",
                    13.,
                    Color32::from_rgb(157, 76, 28),
                    true,
                );
                resp.clone()
                    .on_hover_text("Open Costs & limits to see which limit is exceeded.");
            } else {
                center(p, b.center(), name, 13., GREEN, true);
            }
            if resp.clicked() {
                next = Some(page);
            }
        }
        if !c.reference() || c.silty || self.park.prior_care.is_some() {
            let b = rect(x + w - 94., y + 11., 57., 34.);
            let resp = hit(ui, b, "reset_care")
                .on_hover_text("Restore catalog growth and original spacing");
            center(
                p,
                b.center(),
                "Reset",
                12.6,
                if resp.hovered() { INK } else { MUTED },
                true,
            );
            self.option(resp, Action::Reset);
        }
        next
    }

    fn presets(&mut self, ui: &mut Ui) {
        heading(ui, "Quick tests · three dry summers");
        let b = row(ui, 29.);
        for (i, (name, tip, soil, n)) in [
            (
                "No care",
                "Compacted soil without irrigation.",
                Soil::Compacted,
                0,
            ),
            (
                "Water",
                "Compacted soil. Water years 1 and 2.",
                Soil::Compacted,
                2,
            ),
            (
                "Full prep",
                "Deep loosening and compost. Water years 1 and 2.",
                Soil::Rebuilt,
                2,
            ),
        ]
        .into_iter()
        .enumerate()
        {
            let choice = self.model.dry_site(self.park.care, soil, n);
            self.choice(
                ui,
                cell(b, i, 3),
                name,
                tip,
                choice,
                choice == self.park.care,
            );
        }
        note(
            ui,
            "Replaces soil and watering settings. Water and Full prep irrigate the first two summers.",
        );
    }

    pub fn area(&mut self, ui: &mut Ui, area: f32) {
        let c = self.park.care;
        let mut bed = self.area;
        let b = row(ui, 28.);
        left(ui.painter(), b.left_center(), "Treated m²", 12.5, INK, true);
        let drag = ui.place(
            rect(b.right() - 147., b.top(), 96., 28.),
            DragValue::new(&mut bed)
                .speed(1.)
                .range(0.01..=area)
                .max_decimals(2),
        );
        self.edit(
            &drag,
            Care {
                bed_m2: Some(bed),
                ..c
            },
        );
        if chip(
            ui,
            rect(b.right() - 47., b.top(), 47., 28.),
            "Auto",
            c.bed_m2.is_none(),
            false,
        )
        .clicked()
            && c.bed_m2.is_some()
        {
            self.action = Action::Care(Care { bed_m2: None, ..c }, false);
        }
        note(
            ui,
            "Area sets materials and weeding. Auto uses the estimated planted area or the entire site without patches.",
        );
    }

    pub fn soil(&mut self, ui: &mut Ui) {
        let c = self.park.care;
        heading(ui, "Ground profile");
        let s = row(ui, 28.);
        let t = row(ui, 28.);
        for (i, (soil, name, tip)) in [
            (Soil::Intact, "Intact", "Undisturbed soil. No added stress."),
            (
                Soil::Compacted,
                "Compacted",
                "Disturbed subsoil below replaced topsoil.",
            ),
            (
                Soil::Tilled,
                "Shallow till",
                "Loosen topsoil without compost.",
            ),
            (
                Soil::Rebuilt,
                "Deep + compost",
                "Deep loosening with leaf compost.",
            ),
        ]
        .into_iter()
        .enumerate()
        {
            let mut next = Care {
                soil,
                layers: None,
                ..c
            };
            let mut l = self.model.layers(next);
            l.mulch_cm = self.model.layers(c).mulch_cm;
            l.humus_cm = self.model.layers(c).humus_cm;
            if l.mulch_cm > 0. || l.humus_cm > 0. {
                next.layers = Some(l);
            }
            self.choice(
                ui,
                cell(if i < 2 { s } else { t }, i % 2, 2),
                name,
                tip,
                next,
                c.soil == soil && self.model.layers(c) == l,
            );
        }
        let b = row(ui, 28.);
        for (i, name) in ["Other texture", "Silty soil"].into_iter().enumerate() {
            self.choice(
                ui,
                cell(b, i, 2),
                name,
                "Height stress applies to compacted silt or silt loam.",
                Care { silty: i == 1, ..c },
                c.silty == (i == 1),
            );
        }
        self.materials(ui);
    }
    fn weather(&mut self, ui: &mut Ui) {
        let c = self.park.care;
        heading(ui, "Dry summers");
        let schedule = self.model.schedule(c);
        let b = row(ui, 28.);
        for (i, n) in [0, 2, 3, LAST_YEAR].into_iter().enumerate() {
            let mut seasons = schedule;
            for (j, s) in seasons.iter_mut().enumerate() {
                s.dry = j < n;
            }
            self.choice(
                ui,
                cell(b, i, 4),
                ["None", "1–2", "1–3", "All 20"][i],
                "Choose which summers have a water deficit.",
                with_schedule(c, seasons),
                seasons == schedule,
            );
        }
    }
    fn materials(&mut self, ui: &mut Ui) {
        let c = self.park.care;
        let mut l = self.model.layers(c);
        let q = self.model.inputs(c, self.woody, self.area);
        heading(ui, "Depth in cm   ·   Material volume");
        let rows = [
            (
                "Loosening",
                "Working depth between trial profiles.",
                q.soil_m3,
            ),
            (
                "Compost",
                "Finished compost. The trial used composted leaf litter.",
                q.compost_m3,
            ),
            (
                "Tierra de hojas",
                "Use cultivated leaf mould from collected leaves. Leave forest topsoil in place.",
                q.leaves_m3,
            ),
            (
                "Humus de lombriz",
                "Vermicompost volume only. No local growth coefficient is assumed.",
                q.humus_m3,
            ),
            (
                "Wood mulch",
                "Surface cover. Volume only. No automatic height or irrigation credit.",
                q.mulch_m3,
            ),
        ];
        for (i, (name, tip, v)) in rows.into_iter().enumerate() {
            let b = row(ui, 29.);
            let val = match i {
                0 => &mut l.work_cm,
                1 => &mut l.compost_cm,
                2 => &mut l.leaves_cm,
                3 => &mut l.humus_cm,
                _ => &mut l.mulch_cm,
            };
            let mid = b.right() - 121.;
            let depth = DragValue::new(val)
                .range(0.0..=200.)
                .speed(if i == 0 { 1. } else { 0.1 })
                .max_decimals(1);
            let resp = ui
                .place(rect(mid, b.top(), 58., b.height()), depth)
                .on_hover_text(tip);
            left(ui.painter(), b.left_center(), name, 12., INK, true);
            let title = rect(b.left(), b.top(), mid - b.left(), b.height());
            ui.interact(title, ui.scope_id().with(name), Sense::hover())
                .on_hover_text(tip);
            label(
                ui.painter(),
                b.right_center(),
                volume(v as f64),
                11.7,
                GREEN,
                true,
                Align2::RIGHT_CENTER,
            );
            self.edit(&resp, layer_care(c, l));
        }
        let b = row(ui, 27.);
        let full = &self.model.soils[&Soil::Rebuilt];
        for (i, (name, fraction, leaf_share)) in [
            ("Half prep", 0.5, 0.),
            ("Leaf mix", 1., 0.5),
            ("Full depth", 1., 0.),
        ]
        .into_iter()
        .enumerate()
        {
            let layers = Layers {
                work_cm: full.work_cm * fraction,
                compost_cm: full.compost_cm * fraction * (1. - leaf_share),
                leaves_cm: full.compost_cm * fraction * leaf_share,
                ..l
            };
            let next = layer_care(
                Care {
                    soil: Soil::Rebuilt,
                    ..c
                },
                layers,
            );
            let tip = format!(
                "Disturbed ground · {} cm work + {} cm compost + {} cm leaf mould. Keep mulch and humus.",
                layers.work_cm, layers.compost_cm, layers.leaves_cm
            );
            self.choice(
                ui,
                cell(b, i, 3),
                name,
                &tip,
                next,
                c.soil == Soil::Rebuilt && self.model.layers(c) == layers,
            );
        }
        note(
            ui,
            if c.soil == Soil::Intact {
                "Intact soil. Depths affect quantities only. Choose a preparation to model disturbed ground."
            } else {
                "Deep work with compost or leaf mould can change tree width. Mulch and humus only affect quantities."
            },
        );
        let b = row(ui, 28.);
        left(
            ui.painter(),
            b.left_center(),
            "Weed control · years",
            12.5,
            INK,
            true,
        );
        let mut weed = c.weed_years;
        let resp = ui.place(
            rect(b.right() - 65., b.top(), 65., 28.),
            DragValue::new(&mut weed).range(0..=LAST_YEAR as u8),
        );
        self.edit(
            &resp,
            Care {
                weed_years: weed,
                ..c
            },
        );
        note(
            ui,
            "Use leaf mould from collected leaves. Leave forest topsoil in place.",
        );
    }
    pub fn water(
        &mut self,
        ui: &mut Ui,
        index: &mut usize,
        gain: impl FnOnce(usize) -> Option<(f32, bool)>,
    ) {
        let c = self.park.care;
        let mut plan = self.model.schedule(c);
        self.weather(ui);
        let legend = row(ui, 19.);
        left(
            ui.painter(),
            legend.left_center(),
            "Edit a year",
            13.,
            INK,
            true,
        );
        let dry = Color32::from_rgb(180, 103, 23);
        let key = legend.right_center() - vec2(108., 0.);
        ui.painter()
            .rect_filled(Rect::from_center_size(key, vec2(10., 3.)), 1, dry);
        left(ui.painter(), key + vec2(10., 0.), "Dry", 12., INK, false);
        let water = Rect::from_center_size(legend.right_center() - vec2(33., 0.), vec2(66., 19.));
        ui.painter().rect_filled(water, 6, SKY);
        center(ui.painter(), water.center(), "Irrigated", 12., BLUE, true);
        for group in 0..2 {
            let b = row(ui, 25.);
            for j in 0..10 {
                let i = group * 10 + j;
                let r = cell(b, j, 10);
                let resp = chip(ui, r, &(i + 1).to_string(), false, plan[i].irrigate)
                    .on_hover_text(format!(
                        "Year {} · {} · {}\nClick to edit and view this year.",
                        i + 1,
                        if plan[i].dry {
                            "Dry summer"
                        } else {
                            "Enough rain"
                        },
                        if plan[i].irrigate {
                            "Irrigated"
                        } else {
                            "No irrigation"
                        }
                    ));
                if resp.clicked() {
                    *index = i;
                }
                self.option(resp, Action::ViewSummer(i));
                if plan[i].dry {
                    let mark = r.center_bottom() - vec2(0., 4.);
                    ui.painter()
                        .rect_filled(Rect::from_center_size(mark, vec2(9., 2.)), 1, dry);
                }
                if *index == i {
                    ui.painter()
                        .rect_stroke(r, 7, Stroke::new(1.7, GREEN), StrokeKind::Inside);
                }
            }
        }
        let i = *index;
        let mut s = plan[i];
        heading(ui, format!("Editing year {}", i + 1));
        let b = row(ui, 27.);
        for (j, name) in ["Enough rain", "Dry summer"].into_iter().enumerate() {
            let mut next = plan;
            next[i].dry = j == 1;
            self.choice(
                ui,
                cell(b, j, 2),
                name,
                "Change drought exposure for this year only.",
                with_schedule(c, next),
                next == plan,
            );
        }
        let b = row(ui, 27.);
        for (j, name) in ["No irrigation", "Irrigate"].into_iter().enumerate() {
            let mut next = plan;
            next[i].irrigate = j == 1;
            self.choice(
                ui,
                cell(b, j, 2),
                name,
                "Compare this summer alone. Earlier growth stays fixed.",
                with_schedule(c, next),
                next == plan,
            );
        }
        if s.irrigate {
            for dose in [true, false] {
                let b = row(ui, 25.);
                left(
                    ui.painter(),
                    b.left_center(),
                    if dose {
                        "L per tree or shrub / week"
                    } else {
                        "Weeks watered"
                    },
                    12.,
                    INK,
                    true,
                );
                let d = rect(b.right() - 62., b.top(), 62., b.height());
                let resp = if dose {
                    ui.place(
                        d,
                        DragValue::new(&mut s.litres)
                            .speed(0.1)
                            .range(0.01..=1000.)
                            .max_decimals(2),
                    )
                } else {
                    ui.place(d, DragValue::new(&mut s.weeks).range(1..=52))
                };
                plan[i] = s;
                self.edit(&resp, with_schedule(c, plan));
            }
        } else if self.woody > 0 {
            note(
                ui,
                format!(
                    "If irrigated, each tree or shrub gets {} L per week for {} weeks.",
                    s.litres, s.weeks
                ),
            );
        }
        let delivered = s.delivered() as f64 * self.woody as f64;
        value(
            ui,
            &format!("Site water · year {}", i + 1),
            volume(delivered / 1000.),
            BLUE,
        );
        let response = gain(i).filter(|_| self.woody > 0);
        value(
            ui,
            if s.irrigate {
                "Height gain vs no irrigation"
            } else {
                "Potential height gain"
            },
            match response {
                Some((gain, _)) if gain > 0. && gain < 0.001 => "<0.1 cm".into(),
                Some((gain, _)) if gain > 0. => format!("+{:.1} cm", gain * 100.),
                Some(_) => "0 cm".into(),
                None => "—".into(),
            },
            BLUE,
        );
        if self.woody == 0 {
            note(ui, "Plant a tree or shrub to estimate irrigation.");
        } else if response.is_none() {
            note(
                ui,
                "Select a tree or shrub to see its response. Water totals cover all trees and shrubs.",
            );
        } else if !s.dry {
            note(ui, "Rain covers demand. Water changes the budget only.");
        } else if let Some((_, extrapolated)) = response {
            let percent = 100.
                * self.model.relief(
                    i,
                    Summer {
                        irrigate: true,
                        ..s
                    },
                );
            let coverage = if s.irrigate {
                format!("Covers {percent:.0}% of the assumed deficit.")
            } else {
                format!("Would cover {percent:.0}% of the assumed deficit.")
            };
            let basis = if extrapolated {
                "Includes extrapolation."
            } else {
                "Uses species proxies."
            };
            note(ui, format!("{coverage} {basis}"));
            if percent < 100. {
                note(
                    ui,
                    format!(
                        "Full coverage assumes {} L per week for {} weeks.",
                        self.model.litres_per_plant_week, self.model.dry_weeks[i]
                    ),
                );
            }
        }
    }

    pub fn changes(&mut self, ui: &mut Ui, catalog: &Catalog) {
        let active = self.park.prior_care.is_some();
        if !active {
            let b = row(ui, 34.);
            let resp = hit(ui, b, "apply_method");
            ui.painter()
                .rect_filled(b, 8, if resp.hovered() { INK } else { GREEN });
            center(
                ui.painter(),
                b.center(),
                "Apply Miyawaki method",
                14.,
                WHITE,
                true,
            );
            self.option(resp, Action::Toggle);
        }
        let old = self.park.prior_care.unwrap_or(self.park.care);
        let new = if active {
            self.park.care
        } else {
            self.model.method(old)
        };
        heading(
            ui,
            if active {
                "Before → current setup"
            } else {
                "Preview · before → Miyawaki"
            },
        );
        let count = self
            .park
            .patches
            .iter()
            .filter(|p| p.prior_spacing.is_some())
            .count();
        if active {
            let b = row(ui, 27.);
            if chip(ui, cell(b, 0, 2), "Keep edits", false, false)
                .on_hover_text("Keep settings and detach the preset.")
                .clicked()
            {
                self.action = Action::Accept;
            }
            self.option(
                chip(ui, cell(b, 1, 2), "Restore", false, false)
                    .on_hover_text("Return to pre-method care and spacing."),
                Action::Toggle,
            );
        }
        let a = self.model.layers(old);
        let b = self.model.layers(new);
        if old.soil != new.soil {
            value(
                ui,
                "Profile",
                format!("{:?} → {:?}", old.soil, new.soil),
                GREEN,
            );
        }
        if old.silty != new.silty {
            value(ui, "Silt", format!("{} → {}", old.silty, new.silty), GREEN);
        }
        for (name, start, end) in [
            ("Loosening", a.work_cm, b.work_cm),
            ("Compost", a.compost_cm, b.compost_cm),
            ("Tierra de hojas", a.leaves_cm, b.leaves_cm),
            ("Humus", a.humus_cm, b.humus_cm),
            ("Mulch", a.mulch_cm, b.mulch_cm),
        ] {
            if start != end {
                value(ui, name, format!("{start} → {end} cm"), GREEN);
            }
        }
        if old.weed_years != new.weed_years {
            value(
                ui,
                "Weed control",
                format!("{} → {} yr", old.weed_years, new.weed_years),
                GREEN,
            );
        }
        if old.bed_m2 != new.bed_m2 {
            let label = |a: Option<f32>| a.map_or("Auto".into(), |v| format!("{v:.1}"));
            value(
                ui,
                "Area m²",
                format!("{} → {}", label(old.bed_m2), label(new.bed_m2)),
                GREEN,
            );
        }
        let label = |s: Summer| {
            let rate = format!("{} L × {}", s.litres, s.weeks);
            if s.irrigate {
                rate
            } else {
                format!("Off ({rate})")
            }
        };
        let mut diff = 0;
        for (i, (a, b)) in self
            .model
            .schedule(old)
            .into_iter()
            .zip(self.model.schedule(new))
            .enumerate()
        {
            if a != b {
                if diff == 0 {
                    heading(ui, "Weekly dose × rounds");
                }
                if a.dry != b.dry {
                    value(
                        ui,
                        &format!("Rain Y{}", i + 1),
                        if b.dry {
                            "Enough → dry"
                        } else {
                            "Dry → enough"
                        },
                        BLUE,
                    );
                }
                if a.litres != b.litres || a.weeks != b.weeks || a.irrigate != b.irrigate {
                    let from = if !a.irrigate && a.litres == b.litres && a.weeks == b.weeks {
                        "Off".into()
                    } else {
                        label(a)
                    };
                    note(ui, format!("Y{}    {} → {}", i + 1, from, label(b)));
                }
                diff += 1;
            }
        }
        if diff == 0 {
            note(ui, "Water schedule unchanged.");
        }
        let eligible = if active {
            count > 0
        } else {
            self.park
                .patches
                .iter()
                .any(|p| p.recipe.woody_patch(catalog))
        };
        heading(
            ui,
            if eligible {
                "Woody patches"
            } else {
                "Manual placements stay fixed"
            },
        );
        let density = self.model.miyawaki.density;
        if active && count > 0 {
            let r = row(ui, 27.);
            let preset = format!("{density}/m²");
            for (i, (name, n)) in [
                ("Prior", None),
                ("1/m²", Some(1.)),
                ("2/m²", Some(2.)),
                (preset.as_str(), Some(density)),
            ]
            .into_iter()
            .enumerate()
            {
                let current = self.park.patches.iter().all(|p| {
                    p.prior_spacing.is_none_or(|old| {
                        [p.recipe.density, p.recipe.cluster_m] == n.map_or(old, |d| [d, 0.])
                    })
                });
                let resp = chip(ui, cell(r, i, 4), name, current, false);
                if !current {
                    self.option(resp, Action::Density(n));
                }
            }
        }
        for (i, p) in self.park.patches.iter().enumerate() {
            let r = &p.recipe;
            let current = [r.density, r.cluster_m];
            let ([d, k], [new_d, new_k]) = if active {
                let Some(before) = p.prior_spacing else {
                    continue;
                };
                (before, current)
            } else if r.woody_patch(catalog) {
                (current, [density, 0.])
            } else {
                continue;
            };
            note(
                ui,
                format!(
                    "{} · {}\n{d} → {new_d}/m²   ·   Clump {k} → {new_k} m",
                    i + 1,
                    r.name
                ),
            );
        }
        if eligible {
            note(
                ui,
                "Species weights, boundaries, flower beds and manual placements stay fixed.",
            );
        }
        let b = row(ui, 30.);
        if chip(ui, b, "Draw a Miyawaki grove", false, false).clicked() {
            self.action = Action::Draw;
        }
        if !eligible {
            note(
                ui,
                "Only care changes here. Draw a patch to use dense planting.",
            );
        }
        note(
            ui,
            "Check local species and layers. Drawn beds are separate layout edits. Density changes regenerate stems. No density growth bonus.",
        );
        if !active {
            self.presets(ui);
        }
    }
}
