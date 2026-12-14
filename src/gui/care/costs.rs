use super::editor::{Editor, heading, note, row, value};
use super::*;
use crate::budget::Estimate;

fn money(total: f64) -> String {
    if total > 1e15 {
        return format!("{total:.2e} CLP");
    }
    format!("$ {}", planner::quantity(total as usize))
}

fn field(ui: &mut Ui, b: Rect, v: &mut u64, unit: &str) -> Response {
    let is_rate = !unit.is_empty();
    let suffix = if !is_rate || *v == 0 || *v >= 10_000_000 {
        String::new()
    } else {
        format!(" / {unit}")
    };
    ui.place(
        b,
        DragValue::new(v)
            .speed(100.)
            .suffix(suffix)
            .custom_formatter(move |n, _| {
                if n == 0. && is_rate {
                    "—".into()
                } else {
                    format!("{n:.0}")
                }
            }),
    )
}

impl Editor<'_> {
    pub(super) fn estimate(&self) -> Estimate {
        Estimate::new(
            self.model,
            self.park.care,
            self.woody,
            self.area,
            self.park.pricing,
        )
    }
    pub(super) fn costs(&mut self, ui: &mut Ui) {
        let cost = self.estimate();
        let mut p = self.park.pricing;
        let limit = p.budget_clp as f64;
        let peak = cost.annual[cost.peak];
        let exceeded = p.annual_m3 > 0. && peak > p.annual_m3 + 1e-8;
        let over = Color32::from_rgb(157, 76, 28);
        heading(ui, "10-year plan · Chilean pesos");
        value(
            ui,
            if cost.missing > 0 {
                "Priced subtotal"
            } else {
                "Care total"
            },
            money(cost.total),
            INK,
        );
        // Keep the summary's height stable while a rate or cap is dragged.
        if limit > 0. && cost.total > limit {
            value(
                ui,
                if cost.missing > 0 {
                    "Over by at least"
                } else {
                    "Over budget"
                },
                money(cost.total - limit),
                over,
            );
        } else if cost.missing > 0 {
            value(
                ui,
                "Missing rates",
                format!("{} unpriced", cost.missing),
                over,
            );
        } else if limit > 0. {
            value(ui, "Remaining", money(limit - cost.total), GREEN);
        } else {
            value(ui, "Budget", "No limit", MUTED);
        }
        value(ui, "10-year irrigation", volume(cost.lines[0].qty), BLUE);
        if peak > 0. {
            value(
                ui,
                &format!("Peak · year {}", cost.peak + 1),
                volume(peak),
                if exceeded { over } else { BLUE },
            );
            if exceeded {
                value(ui, "Over annual limit", volume(peak - p.annual_m3), over);
            } else if p.annual_m3 > 0. {
                value(ui, "Spare in peak year", volume(p.annual_m3 - peak), GREEN);
            } else {
                value(ui, "Annual water", "No limit", MUTED);
            }
        }
        let b = row(ui, 30.);
        if ui
            .place(b, Button::new("Export quantities & costs · CSV"))
            .clicked()
        {
            self.action = Action::Export;
        }
        let mut price_edit = None;
        heading(ui, "Optional limits");
        let b = row(ui, 26.);
        left(
            ui.painter(),
            b.left_center(),
            "Budget · CLP",
            12.5,
            INK,
            false,
        );
        let r = field(
            ui,
            rect(b.right() - 112., b.top(), 112., 26.),
            &mut p.budget_clp,
            "",
        );
        if r.changed() {
            price_edit = Some(r.dragged());
        }
        let b = row(ui, 26.);
        left(
            ui.painter(),
            b.left_center(),
            "Water · m³/year",
            12.5,
            INK,
            false,
        );
        let r = ui.place(
            rect(b.right() - 112., b.top(), 112., 26.),
            DragValue::new(&mut p.annual_m3)
                .range(0.0..=1e12)
                .speed(0.1)
                .max_decimals(3),
        );
        if r.changed() {
            price_edit = Some(r.dragged());
        }
        note(
            ui,
            "Zero means no limit. Warnings leave the plan unchanged.",
        );
        heading(ui, "CLP per unit");
        note(
            ui,
            "Enter local rates. A dash means unpriced. Set a rate to zero to clear it.",
        );
        for (line, rate) in cost.lines.iter().zip(p.rates()) {
            if line.qty == 0. && *rate == 0 {
                continue;
            }
            let b = row(ui, 37.);
            left(
                ui.painter(),
                b.left_center() - vec2(0., 8.),
                line.name,
                12.5,
                INK,
                true,
            );
            let qty = if line.unit == "m³" {
                format!("{:.3} m³", line.qty)
            } else if line.unit == "visit" {
                format!(
                    "{:.0} {}",
                    line.qty,
                    if line.qty == 1. { "visit" } else { "visits" }
                )
            } else {
                format!("{:.1} {}", line.qty, line.unit)
            };
            left(
                ui.painter(),
                b.left_center() + vec2(0., 8.),
                qty,
                12.,
                MUTED,
                false,
            );
            let hint = if *rate == 0 {
                format!("Enter CLP per {}", line.unit)
            } else {
                let subtotal = money(line.cost());
                format!("CLP per {}\n{} subtotal · {subtotal}", line.unit, line.name)
            };
            let resp = field(
                ui,
                rect(b.right() - 108., b.top() + 4., 108., 28.),
                rate,
                line.unit,
            )
            .on_hover_text(hint);
            if resp.changed() {
                price_edit = Some(resp.dragged());
            }
        }
        if let Some(dragging) = price_edit {
            self.action = Action::Pricing(p, dragging);
        }
        if !cost.lines.iter().any(|l| l.qty > 0.) {
            note(
                ui,
                "Choose soil work or irrigation to add quantities and enter rates.",
            );
        }
        heading(
            ui,
            format!("{} trees and shrubs", planner::quantity(self.woody)),
        );
        self.area(ui, self.park.site.area());
        note(
            ui,
            "One visit per weekly round. Weeding uses treated area × years. Plant purchases, replacements and other work are excluded.",
        );
        if peak > 0. {
            heading(ui, "Annual irrigation");
            for (i, &n) in cost.annual.iter().enumerate() {
                value(
                    ui,
                    &format!("Year {}", i + 1),
                    volume(n),
                    if p.annual_m3 > 0. && n > p.annual_m3 + 1e-8 {
                        over
                    } else {
                        BLUE
                    },
                );
            }
        }
    }
}
