//! Compare the last care edit on today's inventory. Hover temporarily compares
//! the current plan with a proposal. Both use the same curves as the renderer.
use super::*;
use editor::{heading, note, value};

struct Basis {
    soil: bool,
    water: bool,
    changed_weather: bool,
    rain: bool,
    generic: usize,
    affected: usize,
    first_future: Option<usize>,
}
impl Basis {
    fn assess(
        panel: &Panel,
        inv: &Inventory,
        selected: Option<&Species>,
        before: Care,
        now: Care,
        year: f32,
    ) -> Self {
        let model = &panel.model;
        let a = model.schedule(before);
        let b = model.schedule(now);
        let trees = selected.map_or(inv.trees, |s| s.group == Group::Tree);
        let group = if trees { Group::Tree } else { Group::Shrub };
        let mut basis = Self {
            soil: trees && model.rooting(before) != model.rooting(now),
            water: false,
            changed_weather: false,
            rain: false,
            generic: 0,
            affected: 0,
            first_future: None,
        };
        let mut changed = [false; LAST_YEAR];
        for i in 0..LAST_YEAR {
            let deficit =
                |s: crate::establishment::Summer| if s.dry { 1. - model.relief(i, s) } else { 0. };
            if a[i] != b[i] && !a[i].dry && !b[i].dry {
                basis.rain = true;
            }
            if a[i].dry != b[i].dry {
                basis.changed_weather = true;
            }
            if deficit(a[i]) != deficit(b[i]) {
                if (i as f32) < year {
                    changed[i] = true;
                    basis.water = true;
                } else {
                    basis.first_future.get_or_insert(i + 1);
                }
            }
        }
        if basis.water {
            for (s, &n) in panel.reference.plants.iter().zip(&panel.counts) {
                let weight = match selected {
                    Some(p) => usize::from(p.id == s.id),
                    None if s.group == group => n,
                    _ => 0,
                };
                if weight == 0 {
                    continue;
                }
                basis.affected += weight;
                if changed
                    .iter()
                    .enumerate()
                    .any(|(i, &diff)| diff && s.dry_retention(i).is_none())
                {
                    basis.generic += weight;
                }
            }
        }
        basis
    }
    fn reason(
        &self,
        year: f32,
        compared: bool,
        h: f32,
        d: f32,
        care: Care,
    ) -> (&'static str, String) {
        if year == 0. {
            return ("Planting year", "All options start at nursery size.".into());
        }
        if !compared {
            return if care.reference() {
                (
                    "Catalog estimate",
                    "Try dry summers, then add watering to compare.".into(),
                )
            } else {
                (
                    "Model estimate",
                    "Change one setting to see its effect.".into(),
                )
            };
        }
        if h.abs() < 0.0001 && d.abs() < 0.0001 {
            let msg = if let Some(y) = self.first_future {
                format!("Move to year {y} to see this change.")
            } else if self.rain {
                "Rain covers demand. Extra water only changes the budget.".into()
            } else if self.water {
                "No growth response for this selection in the model.".into()
            } else {
                "This change has no modelled effect on size.".into()
            };
            return ("No size change", msg);
        }
        let label = if self.generic > 0 {
            "Rough estimate"
        } else if self.soil {
            "Indirect estimate"
        } else {
            "Trial proxy"
        };
        let why = if self.changed_weather {
            "Rainfall changed. Compare watering with the same weather."
        } else if self.generic > 0 {
            "Uses a general drought estimate where species data are missing."
        } else if self.soil && !self.water {
            "Tree response comes from a US soil trial. Local effects may differ."
        } else if self.soil {
            "Combines Chilean water studies with a US soil trial."
        } else {
            "Uses Chilean trial proxies. Actual growth depends on the site."
        };
        (label, why.into())
    }
}

pub(super) fn evidence(
    ui: &mut Ui,
    panel: &Panel,
    inv: &Inventory,
    selected: Option<&Species>,
    care: Care,
    year: f32,
) {
    let model = &panel.model;
    let before = panel.before.as_ref().map_or(care, |a| a.0);
    let basis = Basis::assess(panel, inv, selected, before, care, year);
    heading(ui, "Scenario estimates");
    note(
        ui,
        "Use the difference to compare choices. The centimetres are model output. There is no measured error range for this park.",
    );
    if selected.is_some_and(|s| s.group == Group::Flower) || inv.woody == 0 {
        note(
            ui,
            "Soil and irrigation responses cover trees and shrubs only.",
        );
        return;
    }
    if let Some(s) = selected {
        heading(ui, format!("{} · growth curve", s.name));
        note(
            ui,
            panel
                .reference
                .get(&s.id)
                .unwrap()
                .growth_source
                .as_deref()
                .unwrap_or("Illustrative growth curve."),
        );
    } else {
        note(
            ui,
            "Each planted individual counts once in the mean. Click a tree or shrub to see its own data.",
        );
    }
    if panel.before.is_some() {
        heading(ui, "What changed?");
        if basis.changed_weather {
            note(
                ui,
                "The weather assumption changed. This comparison does not isolate a treatment effect.",
            );
        }
        if basis.soil {
            note(
                ui,
                "The soil treatment can change tree width. Compacted silt can also affect height.",
            );
        }
        if basis.rain {
            note(ui, "Irrigation with adequate rain changes water use only.");
        }
        if basis.water && basis.generic > 0 {
            note(
                ui,
                format!(
                    "{} of {} in this comparison use a general drought estimate for at least one changed year.",
                    basis.generic, basis.affected
                ),
            );
        }
        if let Some(i) = basis.first_future {
            note(ui, format!("A later change starts in year {i}."));
        }
        note(
            ui,
            "Before and now use the same plants. Patch spacing changes appear in the Miyawaki review.",
        );
    }
    heading(ui, "Water evidence");
    note(
        ui,
        format!(
            "When data are missing, the model assumes about {:.0}% of normal growth in a dry year without water. This is a general estimate.",
            model.dry_increment_ratio * 100.
        ),
    );
    if let Some(s) = selected {
        if let Some(source) = s.water_source() {
            note(ui, source);
        }
        for i in 0..LAST_YEAR {
            let label = if s.dry_retention(i).is_some() {
                "Species proxy"
            } else {
                "General estimate"
            };
            value(ui, &format!("Year {}", i + 1), label, MUTED);
        }
    }
    heading(ui, "Soil evidence");
    note(
        ui,
        format!(
            "The first {} years use tree canopy ratios from Layman et al. (2016), Virginia. Intermediate depths and leaf mixes are assumptions. Humus, mulch and weeding affect quantities only.",
            model.soil_years
        ),
    );
    note(
        ui,
        "Sizes assume survival and open space. The park view adjusts tree crowns for neighbors. Sources and calculations are in docs/establishment.md.",
    );
}

fn delta(m: f32) -> String {
    let cm = m * 100.;
    if cm.abs() < 0.01 {
        "—".into()
    } else if cm.abs() < 1. {
        format!("{cm:+.1} cm")
    } else {
        format!("{cm:+.0} cm")
    }
}

// Choose a single metric for the whole comparison, including the planting
// year and any years before the first difference between the two curves.
fn width_only(before: &[(f32, f32)], after: &[(f32, f32)]) -> bool {
    let mut width_changed = false;
    for (&(h, d), &(new_h, new_d)) in before.iter().zip(after) {
        if (h - new_h).abs() >= 0.001 {
            return false;
        }
        width_changed |= (d - new_d).abs() >= 0.001;
    }
    width_changed
}

pub(super) struct Report<'a> {
    pub panel: &'a Panel,
    pub inv: &'a Inventory,
    pub selected: Option<&'a Species>,
    pub catalog: &'a Catalog,
    pub care: Care,
    pub year: f32,
    pub bed: f32,
}

impl Report<'_> {
    pub fn draw(&self, ui: &Ui, r: Rect, projection: &mut preview::Preview) -> (bool, Option<f32>) {
        let mut scrub = None;
        let Self {
            panel,
            inv,
            selected,
            catalog,
            care,
            year,
            bed,
        } = *self;
        let p = ui.painter();
        let x = r.left();
        let y = r.top();
        let w = r.width();
        let preview = panel.alternative.is_some();
        let compared = preview || panel.before.is_some();
        let ((before, a), (now, b)) = if let Some((c, alt)) = &panel.alternative {
            ((care, catalog), (*c, alt))
        } else {
            (
                panel
                    .before
                    .as_ref()
                    .map_or((care, catalog), |(c, alt)| (*c, alt)),
                (care, catalog),
            )
        };
        let measures = |cat: &Catalog, t| inv.measure(&panel.counts, selected, cat, t);
        let (h, d) = measures(a, year);
        let (hh, dd) = measures(b, year);
        let available = inv.woody > 0 && !selected.is_some_and(|s| s.group == Group::Flower);
        let title = selected.map_or(if inv.trees { "Mean tree" } else { "Mean shrub" }, |s| {
            s.name.as_str()
        });
        let color = if preview { BLUE } else { GREEN };
        p.line_segment([r.left_top(), r.right_top()], Stroke::new(1., LINE));
        left(
            &p.with_clip_rect(rect(x, y, w - 64., 42.)),
            pos2(x, y + 21.),
            if available { title } else { "Growth estimate" },
            15.,
            INK,
            true,
        );
        let right = |at: f32, dy: f32, msg: &str, size: f32, col: Color32, bold: bool| {
            label(
                p,
                pos2(x + at, y + dy),
                msg,
                size,
                col,
                bold,
                Align2::RIGHT_CENTER,
            )
        };
        right(w, 21., &format!("Year {year:.1}"), 13., MUTED, true);
        if !available {
            left(p, pos2(x, y + 53.), "Trees and shrubs only", 14., INK, true);
            left(
                p,
                pos2(x, y + 77.),
                if inv.woody == 0 {
                    "Plant a tree or shrub to compare."
                } else {
                    "Click a tree or shrub to compare."
                },
                12.5,
                MUTED,
                false,
            );
        } else {
            let old = w * 0.49;
            let new = w * 0.72;
            if compared {
                right(
                    old,
                    46.,
                    if preview { "Now" } else { "Before" },
                    12.,
                    MUTED,
                    true,
                );
                right(w, 46., "Change", 12., MUTED, true);
            }
            right(
                if compared { new } else { w },
                46.,
                if preview { "Preview" } else { "Now" },
                12.,
                color,
                true,
            );
            let input = |c| panel.model.inputs(c, inv.woody, bed).water_l;
            for (i, (name, v1, v2)) in [("Height", h, hh), ("Open width", d, dd)]
                .into_iter()
                .enumerate()
            {
                let at = 70. + 24. * i as f32;
                left(p, pos2(x, y + at), name, 13., INK, false);
                if compared {
                    right(old, at, &format!("{v1:.2} m"), 12.6, MUTED, false);
                    right(
                        w,
                        at,
                        &delta(if (v2 - v1).abs() >= 0.01 {
                            ((v2 * 100.).round() - (v1 * 100.).round()) / 100.
                        } else {
                            v2 - v1
                        }),
                        13.,
                        if v2 < v1 { RUST } else { color },
                        true,
                    );
                }
                right(
                    if compared { new } else { w },
                    at,
                    &format!("{v2:.2} m"),
                    12.8,
                    INK,
                    true,
                );
            }
            let quantities = panel.model.inputs(now, inv.woody, bed);
            let water = quantities.water_l;
            let water_line = if compared && input(before) != water {
                format!(
                    "{} → {}",
                    volume(input(before) / 1000.),
                    volume(water / 1000.)
                )
            } else {
                volume(water / 1000.)
            };
            let bar = rect(x, y + 108., w, 27.);
            p.rect_filled(bar, 6, PALE);
            ui.interact(bar, ui.scope_id().with("water_total"), Sense::hover())
                .on_hover_text(format!(
                    "{} trees and shrubs · {} weekly rounds over 20 years",
                    inv.woody, quantities.weeks
                ));
            left(
                p,
                bar.left_center() + vec2(7., 0.),
                if water >= 1e8 { "Water" } else { "20-yr water" },
                12.,
                MUTED,
                true,
            );
            right(w - 7., 121., &water_line, 12.5, BLUE, true);
            if r.height() > 289. {
                let sizes = |cat| {
                    std::array::from_fn::<_, { LAST_YEAR + 1 }, _>(|i| measures(cat, i as f32))
                };
                let now = sizes(b);
                let before = if compared { sizes(a) } else { now };
                let width = compared && width_only(&before, &now);
                let metric = |(height, spread)| if width { spread } else { height };
                let prev = before.map(metric);
                let current = now.map(metric);
                let graph = rect(x + 5., y + 167., w - 10., (r.height() - 259.).min(146.));
                let max = current.iter().chain(&prev).copied().fold(0.01, f32::max);
                let point = |i: f32, v: f32| {
                    pos2(
                        graph.left() + i * graph.width() / LAST_YEAR as f32,
                        graph.bottom() - graph.height() * v / max,
                    )
                };
                left(
                    p,
                    pos2(x, y + 151.),
                    if width {
                        "Open width · 20 years"
                    } else {
                        "Height · 20 years"
                    },
                    12.5,
                    MUTED,
                    true,
                );
                right(w, 151., &format!("0–{max:.2} m"), 11.7, MUTED, false);
                for i in [0, 5, 10, 15, 20] {
                    let at = point(i as f32, 0.);
                    p.line_segment([at, point(i as f32, max)], Stroke::new(1., LINE));
                    center(p, at + vec2(0., 10.), i, 11., MUTED, false);
                }
                let line = |v: &[f32], col, stroke| {
                    let pts = v
                        .iter()
                        .enumerate()
                        .map(|(i, h)| point(i as f32, *h))
                        .collect();
                    p.add(Shape::line(pts, Stroke::new(stroke, col)));
                };
                if compared {
                    line(&prev, MUTED, 1.8);
                }
                line(&current, color, 2.5);
                let at = point(year, metric((hh, dd)));
                if compared {
                    let prior = point(year, metric((h, d)));
                    p.line_segment([at, prior], Stroke::new(1., MUTED));
                    p.circle_filled(prior, 3., MUTED);
                }
                p.circle_filled(at, 4., color);
                let resp = ui
                    .interact(
                        graph.expand(4.),
                        ui.scope_id().with("growth_scrub"),
                        Sense::click_and_drag(),
                    )
                    .on_hover_cursor(CursorIcon::PointingHand);
                if let Some(pos) = resp.interact_pointer_pos().or_else(|| resp.hover_pos()) {
                    let t = (((pos.x - graph.left()) / graph.width()).clamp(0., 1.)
                        * LAST_YEAR as f32)
                        .round();
                    if resp.is_pointer_button_down_on() || resp.clicked() {
                        scrub = Some(t);
                    } else if t != year {
                        projection.request = Some(Change::Year(t));
                    }
                    let v = current[t as usize];
                    let at = point(t, v);
                    p.circle_filled(at, 4., color);
                    let readout = if compared {
                        format!("Year {t}   ·   {:.2} → {v:.2} m", prev[t as usize])
                    } else {
                        format!("Year {t}   ·   {v:.2} m")
                    };
                    resp.on_hover_text(readout);
                }
            }
        }
        let info = rect(x, r.bottom() - 64., w, 60.);
        let resp = hit(ui, info, "care_evidence");
        let (label_text, why) = if available {
            Basis::assess(panel, inv, selected, before, now, year).reason(
                year,
                compared,
                hh - h,
                dd - d,
                care,
            )
        } else {
            (
                "Model limits",
                "Herbs and grasses keep their catalog curves.".to_string(),
            )
        };
        let details = panel.tab == Tab::Evidence;
        p.rect_filled(info, 8, if resp.hovered() { LINE } else { PALE });
        left(
            p,
            info.left_top() + vec2(9., 14.),
            label_text,
            12.7,
            INK,
            true,
        );
        label(
            p,
            info.right_top() + vec2(-9., 14.),
            if details { "Back" } else { "Why?" },
            12.7,
            GREEN,
            true,
            Align2::RIGHT_CENTER,
        );
        let galley = p.layout(why, FontId::proportional(12.), MUTED, w - 17.);
        p.galley(info.left_top() + vec2(9., 25.), galley, MUTED);
        (resp.clicked(), scrub)
    }
}
const RUST: Color32 = Color32::from_rgb(157, 76, 28);

#[test]
fn growth_chart_uses_the_entire_comparison() {
    let base = [(0.3, 0.1), (0.6, 0.2), (0.9, 0.3)];
    let mut proposal = base;
    assert!(!width_only(&base, &proposal));
    // Soil preparation changes only spread after planting.
    proposal[1].1 = 0.27;
    assert!(width_only(&base, &proposal));
    // A later height response takes precedence throughout the timeline.
    proposal[2].0 = 1.1;
    assert!(!width_only(&base, &proposal));
}

#[test]
fn confidence_tracks_only_the_years_affected_by_this_edit() {
    let mut panel = Panel::new(Catalog::embedded(), &mut None);
    panel.model = Model::bundled().unwrap();
    let mut park = Park::empty();
    park.add("quillay", 0., 0., 0.);
    park.add("arrayan", 2., 2., 0.);
    let inv = Inventory::count(&mut panel.counts, &park, &Plan::default(), &panel.reference);
    let dry = |n| panel.model.dry_site(Care::default(), Soil::Compacted, n);
    let quillay = panel.reference.get("quillay");
    let first = Basis::assess(&panel, &inv, quillay, dry(0), dry(2), 5.);
    assert_eq!((first.affected, first.generic), (1, 0));
    let whole = Basis::assess(&panel, &inv, None, dry(0), dry(2), 5.);
    assert_eq!((whole.affected, whole.generic), (2, 1));
    let future = Basis::assess(&panel, &inv, quillay, dry(2), dry(3), 2.);
    assert_eq!((future.first_future, future.generic), (Some(3), 0));
    let third = Basis::assess(&panel, &inv, quillay, dry(2), dry(3), 3.);
    assert_eq!((third.affected, third.generic), (1, 1));
}
