//! Site-wide establishment scenarios. Source tables and transfer assumptions
//! live in docs/establishment.md. The original catalogue always stays immutable.
use crate::catalog::{Catalog, Group, LAST_YEAR, Species};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Clone, Copy, Default, PartialEq, Eq, Hash, Debug, Deserialize, Serialize)]
pub enum Soil {
    #[default]
    Intact,
    Compacted,
    Tilled,
    Rebuilt,
}
impl Soil {
    pub const ALL: [Self; 4] = [Self::Intact, Self::Compacted, Self::Tilled, Self::Rebuilt];
}

#[derive(Clone, Copy, Default, PartialEq, Debug, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct Care {
    pub soil: Soil,
    pub dry: bool,
    pub silty: bool,
    pub summers: u8,
    pub bed_m2: Option<f32>,
}
impl Care {
    pub fn validate(self, area: f32) -> Result<(), String> {
        if self.summers > 2 || self.bed_m2.is_some_and(|a| !(0.01..=area).contains(&a)) {
            return Err("Check treatment area and irrigation years".into());
        }
        Ok(())
    }
    pub fn reference(self) -> bool {
        self.soil == Soil::Intact && !self.dry && self.summers == 0
    }
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Profile {
    pub spread_ratio: f32,
    pub bulk_density: f32,
    pub work_cm: f32,
    pub compost_cm: f32,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Response {
    dry: [Option<f32>; 2],
    source: String,
}
#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Model {
    pub soils: HashMap<Soil, Profile>,
    soil_years: usize,
    compacted_silt_height_ratio: f32,
    pub litres_per_plant_week: f32,
    pub dry_weeks: [u8; 2],
    dry_increment_ratio: f32,
    species: HashMap<String, Response>,
}

pub struct Inputs {
    pub water_l: f64,
    pub weeks: usize,
    pub compost_m3: f32,
    pub soil_m3: f32,
}

const DATA: &str = include_str!("../data/establishment.json");
impl Model {
    pub fn load() -> Result<Self, String> {
        crate::catalog::load_data("data/establishment.json", DATA, Self::parse)
    }
    pub fn bundled() -> Result<Self, String> {
        Self::parse(DATA)
    }
    fn parse(json: &str) -> Result<Self, String> {
        let model: Self =
            serde_json::from_str(json.trim_start_matches('\u{feff}')).map_err(|e| e.to_string())?;
        if !(1..=LAST_YEAR).contains(&model.soil_years)
            || !(0.01..=1.).contains(&model.compacted_silt_height_ratio)
            || !(0.0..=1.).contains(&model.dry_increment_ratio)
            || !(0.01..=1000.).contains(&model.litres_per_plant_week)
            || model.dry_weeks.iter().any(|n| !(1..=52).contains(n))
            || model.species.iter().any(|(id, r)| {
                id.is_empty()
                    || r.source.trim().is_empty()
                    || r.dry.iter().flatten().any(|x| !(0.0..=1.).contains(x))
            })
        {
            return Err("Invalid establishment duration, dose or dry growth response".into());
        }
        for soil in Soil::ALL {
            let Some(p) = model.soils.get(&soil) else {
                return Err(format!("Missing {soil:?} soil"));
            };
            if !(0.01..=3.).contains(&p.spread_ratio)
                || !(0.1..=2.65).contains(&p.bulk_density)
                || !(0.0..=200.).contains(&p.work_cm)
                || !(0.0..=p.work_cm).contains(&p.compost_cm)
                || (soil == Soil::Intact && p.spread_ratio != 1.)
            {
                return Err(format!("Check {soil:?} profile and depths"));
            }
        }
        Ok(model)
    }
    pub fn inputs(&self, care: Care, woody: usize, area: f32) -> Inputs {
        let soil = &self.soils[&care.soil];
        let weeks = self
            .dry_weeks
            .iter()
            .take(care.summers as usize)
            .map(|&w| w as usize)
            .sum();
        Inputs {
            water_l: f64::from(self.litres_per_plant_week) * woody as f64 * weeks as f64,
            weeks,
            compost_m3: area * soil.compost_cm / 100.,
            soil_m3: area * soil.work_cm / 100.,
        }
    }

    /// Propagate only differences in annual extension. No change to nursery
    /// size, no compounding, and no new benefit beyond the study horizon.
    fn apply(&self, s: &mut Species, care: Care) {
        if s.group == Group::Flower || care.reference() || self.soils.is_empty() {
            return;
        }
        let soil = self.soils[&care.soil].spread_ratio;
        let response = self.species.get(&s.id);
        // Ampoorter et al. report a ratio of total heights. Convert it
        // to extension relative to each species' original planting stock.
        let end = s.height_m[self.soil_years];
        let start = s.height_m[0];
        let silt = if care.silty
            && s.group == Group::Tree
            && matches!(care.soil, Soil::Compacted | Soil::Tilled)
            && end > start
        {
            ((end * self.compacted_silt_height_ratio - start) / (end - start)).max(0.)
        } else {
            1.
        };
        let mut dh = 0.;
        let mut dw = 0.;
        let (mut h, mut w) = s.size(0.);
        for year in 1..=LAST_YEAR {
            let water = if care.dry && year > care.summers as usize && year <= self.dry_weeks.len()
            {
                response
                    .and_then(|r| r.dry[year - 1])
                    .unwrap_or(self.dry_increment_ratio)
            } else {
                1.
            };
            let spread = if s.group == Group::Tree && year <= self.soil_years {
                soil
            } else {
                1.
            };
            let rooting = if year <= self.soil_years { silt } else { 1. };
            dh += (s.height_m[year] - h).max(0.) * (water * rooting - 1.);
            dw += (s.spread_m[year] - w).max(0.) * (water * spread - 1.);
            h = s.height_m[year];
            w = s.spread_m[year];
            s.height_m[year] = (h + dh).max(0.001);
            s.spread_m[year] = (w + dw).max(0.001);
        }
        if dh != 0. || dw != 0. {
            let source = s.growth_source.as_deref().unwrap_or("Illustrative curve");
            let evidence = response.map_or("Transferred drought response", |r| r.source.as_str());
            s.growth_source = Some(format!(
                "Site scenario. Base: {source}\nWater: {evidence}. Soil: tree spread and optional silt height proxy. See docs/establishment.md"
            ));
        }
    }
    pub fn scenario(&self, base: &Catalog, care: Care) -> Catalog {
        let mut result = base.clone();
        for s in &mut result.plants {
            self.apply(s, care);
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn curves_preserve_stock_and_resume_reference_increments() {
        let model = Model::bundled().unwrap();
        let base = Catalog::embedded();
        for soil in Soil::ALL {
            for summers in 0..=2 {
                for silty in [false, true] {
                    let choice = Care {
                        soil,
                        summers,
                        silty,
                        dry: true,
                        bed_m2: None,
                    };
                    let scenario = model.scenario(&base, choice);
                    for (s, t) in base.plants.iter().zip(scenario.plants) {
                        assert_eq!(s.size(0.), t.size(0.));
                        for y in 1..=LAST_YEAR {
                            let (h, d) = t.size(y as f32);
                            assert!(h.is_finite() && d.is_finite() && h > 0. && d > 0.);
                            if s.group == Group::Flower {
                                assert_eq!(s.size(y as f32), (h, d));
                            }
                            if y > model.soil_years {
                                assert!(
                                    (h - t.height_m[y - 1] - (s.height_m[y] - s.height_m[y - 1]))
                                        .abs()
                                        < 1e-5
                                );
                                assert!(
                                    (d - t.spread_m[y - 1] - (s.spread_m[y] - s.spread_m[y - 1]))
                                        .abs()
                                        < 1e-5
                                );
                            }
                        }
                    }
                }
            }
        }
        for id in model.species.keys() {
            assert!(base.get(id).is_some(), "{id}");
        }
    }
    #[test]
    fn water_and_compaction_are_separate_contrasts() {
        let m = Model::bundled().unwrap();
        let base = Catalog::embedded();
        let dry = Care {
            dry: true,
            ..Default::default()
        };
        let size = |c, id: &str| m.scenario(&base, c).get(id).unwrap().size(6.);
        let first = Care { summers: 1, ..dry };
        let both = Care { summers: 2, ..dry };
        let intact = Care::default();
        assert_eq!(size(dry, "quillay"), size(both, "quillay"));
        assert!(size(dry, "peumo").0 < size(first, "peumo").0);
        assert!(size(first, "peumo").0 < size(both, "peumo").0);
        assert_eq!(size(both, "arrayan"), size(intact, "arrayan"));
        assert_eq!(
            size(Care { dry: false, ..both }, "arrayan"),
            size(intact, "arrayan")
        );
        let compact = Care {
            soil: Soil::Compacted,
            ..intact
        };
        assert_eq!(size(compact, "arrayan").0, size(intact, "arrayan").0);
        let silt = Care {
            silty: true,
            ..compact
        };
        assert!((size(silt, "arrayan").0 / size(compact, "arrayan").0 - 0.87).abs() < 1e-5);
        let rebuilt = Care {
            soil: Soil::Rebuilt,
            ..compact
        };
        assert!(size(compact, "arrayan").1 < size(rebuilt, "arrayan").1);
        assert_eq!(size(compact, "colliguay"), size(rebuilt, "colliguay"));
    }
    #[test]
    fn resource_arithmetic_and_validation() {
        let m = Model::bundled().unwrap();
        let c = Care {
            soil: Soil::Rebuilt,
            summers: 2,
            ..Default::default()
        };
        let i = m.inputs(c, 60, 20.);
        assert_eq!(
            (i.water_l, i.weeks, i.compost_m3, i.soil_m3),
            (5640., 47, 2., 12.)
        );
        assert_eq!(m.inputs(c, 600_000, 200_000.).water_l, 56_400_000.);
        assert!(Care { summers: 3, ..c }.validate(20.).is_err());
        assert!(
            Care {
                bed_m2: Some(21.),
                ..c
            }
            .validate(20.)
            .is_err()
        );
        assert!(Model::parse(&DATA.replace("0.4993", "-1")).is_err());
        assert!(Model::parse(&DATA.replace("0.9000", "-1")).is_err());
    }
}
