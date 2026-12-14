//! Editable project rates. Zero leaves a line unpriced or a limit open.
//! No default prices, savings assumptions or inferred local tariffs.
use crate::{
    catalog::LAST_YEAR,
    establishment::{Care, Model},
};
use serde::{Deserialize, Serialize};
use std::fmt::Write;

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Pricing {
    pub water: u64,
    pub earthwork: u64,
    pub compost: u64,
    pub leaves: u64,
    pub humus: u64,
    pub mulch: u64,
    pub round: u64,
    pub weeding: u64,
    pub budget_clp: u64,
    pub annual_m3: f64,
}
impl Pricing {
    pub fn empty(&self) -> bool {
        *self == Self::default()
    }
    pub fn validate(&self) -> Result<(), String> {
        if !(0.0..=1e12).contains(&self.annual_m3) {
            return Err("Annual irrigation limit must be between 0 and 1 trillion m³".into());
        }
        Ok(())
    }
    pub fn rates(&mut self) -> [&mut u64; 8] {
        [
            &mut self.water,
            &mut self.earthwork,
            &mut self.compost,
            &mut self.leaves,
            &mut self.humus,
            &mut self.mulch,
            &mut self.round,
            &mut self.weeding,
        ]
    }
}

pub struct Line {
    pub name: &'static str,
    pub unit: &'static str,
    pub qty: f64,
    pub rate: u64,
}
impl Line {
    pub(crate) fn cost(&self) -> f64 {
        (self.qty * self.rate as f64).round()
    }
}
pub struct Estimate {
    pub lines: [Line; 8],
    pub annual: [f64; LAST_YEAR],
    pub total: f64,
    pub missing: usize,
    pub peak: usize,
}

impl Estimate {
    pub fn over_limit(&self, p: Pricing) -> bool {
        (p.budget_clp > 0 && self.total > p.budget_clp as f64)
            || (p.annual_m3 > 0. && self.annual[self.peak] > p.annual_m3 + 1e-8)
    }
    pub fn new(model: &Model, care: Care, woody: usize, area: f32, mut prices: Pricing) -> Self {
        let q = model.inputs(care, woody, area);
        let annual = model
            .schedule(care)
            .map(|s| f64::from(s.delivered()) * woody as f64 / 1000.);
        let peak = (1..LAST_YEAR).fold(0, |p, i| if annual[i] > annual[p] { i } else { p });
        let rows = [
            ("Water", "m³", q.water_l / 1000.),
            ("Earthwork", "m³", q.soil_m3 as f64),
            ("Compost", "m³", q.compost_m3 as f64),
            ("Tierra de hojas", "m³", q.leaves_m3 as f64),
            ("Humus", "m³", q.humus_m3 as f64),
            ("Wood mulch", "m³", q.mulch_m3 as f64),
            (
                "Watering visits",
                "visit",
                q.weeks as f64 * f64::from(woody > 0),
            ),
            (
                "Weeding",
                "m²·yr",
                f64::from(area) * f64::from(care.weed_years),
            ),
        ];
        let rates = prices.rates();
        let lines = std::array::from_fn(|i| {
            let (name, unit, qty) = rows[i];
            Line {
                name,
                unit,
                qty,
                rate: *rates[i],
            }
        });
        let total = lines.iter().map(Line::cost).sum();
        let missing = lines.iter().filter(|l| l.qty > 0. && l.rate == 0).count();
        Self {
            lines,
            annual,
            total,
            missing,
            peak,
        }
    }
    pub fn csv(&self, pricing: Pricing, area: f32, woody: usize) -> String {
        let mut out = String::from("\u{feff}Item,Unit,Quantity,CLP per unit,Cost CLP\n");
        for line in &self.lines {
            let _ = write!(out, "{},{},{:.6},", line.name, line.unit, line.qty);
            if line.rate > 0 {
                let _ = writeln!(out, "{},{:.0}", line.rate, line.cost());
            } else {
                out.push_str(",\n");
            }
        }
        let _ = writeln!(
            out,
            "Priced subtotal,,,,{:.0}\nUnpriced active items,,{}\nArea,m²,{area}\nTrees and shrubs,count,{woody}",
            self.total, self.missing
        );
        if pricing.budget_clp > 0 {
            let _ = writeln!(out, "Budget,CLP,{}", pricing.budget_clp);
        }
        out.push_str("\nYear,Water m³,Annual limit m³,Over limit m³\n");
        for (i, &m3) in self.annual.iter().enumerate() {
            let _ = write!(out, "{},{m3:.6},", i + 1);
            if pricing.annual_m3 > 0. {
                let _ = writeln!(
                    out,
                    "{},{:.6}",
                    pricing.annual_m3,
                    (m3 - pricing.annual_m3).max(0.)
                );
            } else {
                out.push_str(",\n");
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::establishment::Soil;
    #[test]
    fn rates_and_peak_demand_use_the_programme_not_the_timeline() {
        let model = Model::bundled().unwrap();
        let c = model.dry_site(Care::default(), Soil::Compacted, 2);
        let mut p = Pricing {
            water: 1000,
            annual_m3: 3.,
            budget_clp: 800_000,
            ..Default::default()
        };
        let e = Estimate::new(&model, c, 64, 432., p);
        assert_eq!(e.missing, 1);
        assert_eq!((e.total, e.peak, e.annual[e.peak]), (6016., 1, 3.84));
        assert!(e.over_limit(p));
        p.round = 15_000;
        let e = Estimate::new(&model, c, 64, 432., p);
        assert_eq!((e.missing, e.total), (0, 711016.));
        let csv = e.csv(p, 432., 64);
        assert!(csv.contains("Water,m³,6.016000,1000,6016"));
        assert!(csv.contains("2,3.840000,3,0.840000"));
        assert_eq!(csv.lines().last().unwrap(), "10,0.000000,3,0.000000");
        p.annual_m3 = 3.84;
        assert!(!e.over_limit(p));
        p.budget_clp = 711015;
        assert!(e.over_limit(p));
        let empty = Estimate::new(&model, c, 0, 432., p);
        assert_eq!((empty.total, empty.missing), (0., 0));
        assert!(
            Pricing {
                annual_m3: -3.,
                ..p
            }
            .validate()
            .is_err()
        );
    }
    #[test]
    fn changing_soil_area_only_scales_area_based_costs() {
        let m = Model::bundled().unwrap();
        let mut c = m.method(Care::default());
        let l = c.layers.as_mut().unwrap();
        l.compost_cm = 5.;
        l.leaves_cm = 5.;
        l.humus_cm = 1.;
        let p = Pricing {
            water: 1000,
            round: 100,
            earthwork: 10,
            compost: 20,
            leaves: 30,
            humus: 40,
            mulch: 50,
            weeding: 1,
            ..Default::default()
        };
        let e = Estimate::new(&m, c, 60, 20., p);
        assert_eq!(e.missing, 0);
        let area_cost = 120. + 20. + 30. + 8. + 76. + 60.;
        assert_eq!(e.total, 8280. + 6900. + area_cost);
        assert_eq!(Estimate::new(&m, c, 60, 40., p).total, e.total + area_cost);
        assert_eq!(Estimate::new(&m, c, 60, 40., Pricing::default()).missing, 8);
    }
}
