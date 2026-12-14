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
#[serde(deny_unknown_fields)]
pub struct Summer {
    pub dry: bool,
    pub irrigate: bool,
    pub weeks: u8,
    pub litres: f32,
}
impl Summer {
    pub fn delivered(self) -> f32 {
        if self.irrigate {
            self.weeks as f32 * self.litres
        } else {
            0.
        }
    }
}
#[derive(Clone, Copy, Default, PartialEq, Debug, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct Layers {
    pub work_cm: f32,
    pub compost_cm: f32,
    pub leaves_cm: f32,
    pub humus_cm: f32,
    pub mulch_cm: f32,
}
#[derive(Clone, Copy, Default, PartialEq, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Method {
    pub density: f32,
    pub summers: u8,
    pub mulch_cm: f32,
    pub weed_years: u8,
}
#[derive(Clone, Copy, Default, PartialEq, Debug, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct Care {
    pub soil: Soil,
    // Legacy files store consecutive watering and two dry establishment summers.
    pub dry: bool,
    pub silty: bool,
    pub summers: u8,
    pub bed_m2: Option<f32>,
    pub layers: Option<Layers>,
    #[serde(default, deserialize_with = "read_schedule")]
    pub schedule: Option<[Summer; LAST_YEAR]>,
    pub weed_years: u8,
}
// RON stores fixed arrays as tuples, JSON uses sequences. Accept the old
// ten summers without repeating the last drought or water order.
fn read_schedule<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<Option<[Summer; LAST_YEAR]>, D::Error> {
    struct Schedule([Summer; LAST_YEAR]);
    impl<'de> Deserialize<'de> for Schedule {
        fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
            struct Summers;
            impl<'de> serde::de::Visitor<'de> for Summers {
                type Value = Schedule;
                fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                    f.write_str("10 or 20 summers")
                }
                fn visit_seq<A: serde::de::SeqAccess<'de>>(
                    self,
                    mut seq: A,
                ) -> Result<Schedule, A::Error> {
                    let mut list = [Summer {
                        weeks: 22,
                        litres: 2.,
                        ..Default::default()
                    }; LAST_YEAR];
                    for (i, s) in list.iter_mut().enumerate() {
                        match seq.next_element()? {
                            Some(value) => *s = value,
                            None if i == 10 => return Ok(Schedule(list)),
                            None => return Err(serde::de::Error::invalid_length(i, &self)),
                        }
                    }
                    Ok(Schedule(list))
                }
            }
            d.deserialize_tuple(LAST_YEAR, Summers)
        }
    }
    Ok(Option::<Schedule>::deserialize(d)?.map(|s| s.0))
}

impl Care {
    pub fn validate(self, area: f32) -> Result<(), String> {
        if self.summers as usize > LAST_YEAR
            || self.weed_years as usize > LAST_YEAR
            || self.bed_m2.is_some_and(|a| !(0.01..=area).contains(&a))
        {
            return Err("Check treatment area and irrigation years".into());
        }
        if let Some(s) = self.schedule
            && s.iter()
                .any(|a| !(1..=52).contains(&a.weeks) || !(0.01..=1000.).contains(&a.litres))
        {
            return Err("Check weekly irrigation and dose".into());
        }
        if let Some(l) = self.layers
            && (!(0.0..=200.).contains(&l.work_cm)
                || [l.compost_cm, l.leaves_cm, l.humus_cm, l.mulch_cm]
                    .iter()
                    .any(|v| !(0.0..=200.).contains(v)))
        {
            return Err("Check soil and mulch depths".into());
        }
        Ok(())
    }
    pub fn reference(self) -> bool {
        self.soil == Soil::Intact
            && !self.dry
            && self.summers == 0
            && self.schedule.is_none()
            && self.layers.is_none()
            && self.weed_years == 0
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
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Response {
    dry: Vec<Option<f32>>,
    source: String,
}
impl Response {
    pub(crate) fn validate(&self, id: &str) -> Result<(), String> {
        if self.source.trim().is_empty()
            || self.dry.is_empty()
            || self.dry.len() > LAST_YEAR
            || self.dry.iter().flatten().any(|x| !(0.0..=1.).contains(x))
        {
            return Err(format!(
                "{id} growth.json: water_response needs a source and 1–20 dry fractions in 0–1 or null"
            ));
        }
        Ok(())
    }
}

impl Species {
    pub(crate) fn dry_retention(&self, i: usize) -> Option<f32> {
        *self.water_response.as_ref()?.dry.get(i)?
    }
    pub(crate) fn water_source(&self) -> Option<&str> {
        self.water_response.as_ref().map(|r| r.source.as_str())
    }
}

#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Model {
    pub soils: HashMap<Soil, Profile>,
    pub(crate) soil_years: usize,
    compacted_silt_height_ratio: f32,
    pub litres_per_plant_week: f32,
    #[serde(deserialize_with = "read_weeks")]
    pub dry_weeks: [u8; LAST_YEAR],
    pub miyawaki: Method,
    pub(crate) dry_increment_ratio: f32,
}

pub struct Inputs {
    pub water_l: f64,
    pub weeks: usize,
    pub compost_m3: f32,
    pub soil_m3: f32,
    pub humus_m3: f32,
    pub leaves_m3: f32,
    pub mulch_m3: f32,
}

const DATA: &str = include_str!("../data/establishment.json");
fn read_weeks<'de, D: serde::Deserializer<'de>>(d: D) -> Result<[u8; LAST_YEAR], D::Error> {
    let mut weeks = Vec::<u8>::deserialize(d)?;
    if weeks.len() == 10 {
        weeks.resize(LAST_YEAR, weeks[9]);
    }
    weeks
        .try_into()
        .map_err(|_| serde::de::Error::custom("Expected 10 or 20 dry_weeks values"))
}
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
        if !(0.01..=4.).contains(&model.miyawaki.density)
            || !(1..=LAST_YEAR as u8).contains(&model.miyawaki.summers)
            || model.miyawaki.weed_years > LAST_YEAR as u8
            || !(0.0..=200.).contains(&model.miyawaki.mulch_cm)
            || !(1..=LAST_YEAR).contains(&model.soil_years)
            || !(0.01..=1.).contains(&model.compacted_silt_height_ratio)
            || !(0.0..=1.).contains(&model.dry_increment_ratio)
            || !(0.01..=1000.).contains(&model.litres_per_plant_week)
            || model.dry_weeks.iter().any(|n| !(1..=52).contains(n))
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
        if model.soils[&Soil::Tilled].work_cm <= 0.
            || model.soils[&Soil::Rebuilt].work_cm <= model.soils[&Soil::Tilled].work_cm
            || model.soils[&Soil::Rebuilt].compost_cm <= 0.
        {
            return Err("Check shallow and deep work depths and leaf compost reference".into());
        }
        Ok(model)
    }
    pub fn schedule(&self, c: Care) -> [Summer; LAST_YEAR] {
        c.schedule.unwrap_or_else(|| {
            std::array::from_fn(|i| Summer {
                dry: c.dry && i < 2,
                irrigate: i < (c.summers as usize),
                weeks: self.dry_weeks[i],
                litres: self.litres_per_plant_week,
            })
        })
    }
    pub fn layers(&self, c: Care) -> Layers {
        let p = &self.soils[&c.soil];
        c.layers.unwrap_or(Layers {
            work_cm: p.work_cm,
            compost_cm: p.compost_cm,
            ..Default::default()
        })
    }
    pub fn inputs(&self, care: Care, woody: usize, area: f32) -> Inputs {
        let l = self.layers(care);
        let schedule = self.schedule(care);
        let weeks = schedule
            .iter()
            .filter(|s| s.irrigate)
            .map(|s| s.weeks as usize)
            .sum();
        Inputs {
            water_l: schedule
                .iter()
                .map(|s| f64::from(s.delivered()))
                .sum::<f64>()
                * woody as f64,
            weeks,
            compost_m3: area * l.compost_cm / 100.,
            soil_m3: area * l.work_cm / 100.,
            humus_m3: area * l.humus_cm / 100.,
            leaves_m3: area * l.leaves_cm / 100.,
            mulch_m3: area * l.mulch_cm / 100.,
        }
    }
    /// Interpolate between tested packages. Shallow work alone cannot
    /// earn the full spread response of deep work with leaf compost.
    pub fn rooting(&self, c: Care) -> (f32, f32) {
        if c.soil == Soil::Intact {
            return (1., 1.);
        }
        let l = self.layers(c);
        let till = &self.soils[&Soil::Tilled];
        let full = &self.soils[&Soil::Rebuilt];
        let compact = &self.soils[&Soil::Compacted];
        let shallow = (l.work_cm / till.work_cm).min(1.);
        let deep = ((l.work_cm - till.work_cm) / (full.work_cm - till.work_cm)).clamp(0., 1.);
        let organic = ((l.compost_cm + l.leaves_cm) / full.compost_cm).min(1.);
        let spread = compact.spread_ratio
            + shallow * (till.spread_ratio - compact.spread_ratio)
            + deep * organic * (full.spread_ratio - till.spread_ratio);
        let height = if c.silty {
            self.compacted_silt_height_ratio + deep * (1. - self.compacted_silt_height_ratio)
        } else {
            1.
        };
        (spread, height)
    }
    pub fn relief(&self, index: usize, summer: Summer) -> f32 {
        (summer.weeks as f32 / self.dry_weeks[index] as f32).min(1.)
            * (summer.litres / self.litres_per_plant_week).min(1.)
            * u8::from(summer.irrigate) as f32
    }
    pub fn dry_site(&self, current: Care, soil: Soil, summers: u8) -> Care {
        let mut c = Care {
            soil,
            dry: true,
            summers,
            bed_m2: current.bed_m2,
            silty: current.silty,
            ..Default::default()
        };
        let mut s = self.schedule(c);
        s[2].dry = true;
        c.schedule = Some(s);
        c
    }
    pub fn method(&self, old: Care) -> Care {
        let mut schedule = self.schedule(old);
        for (i, s) in schedule.iter_mut().enumerate() {
            s.irrigate = i < (self.miyawaki.summers as usize);
            s.litres = self.litres_per_plant_week;
            s.weeks = self.dry_weeks[i];
        }
        let mut c = Care {
            soil: Soil::Rebuilt,
            layers: None,
            summers: self.miyawaki.summers,
            schedule: Some(schedule),
            weed_years: self.miyawaki.weed_years,
            ..old
        };
        c.layers = Some(Layers {
            mulch_cm: self.miyawaki.mulch_cm,
            ..self.layers(c)
        });
        c
    }
    fn height_factor(&self, s: &Species, ratio: f32) -> f32 {
        let end = s.height_m[self.soil_years];
        let start = s.height_m[0];
        if ratio < 1. && s.group == Group::Tree && end > start {
            ((end * ratio - start) / (end - start)).max(0.)
        } else {
            1.
        }
    }

    /// Change in end-of-year height for this dose versus no irrigation.
    /// Use the original nursery curve, even if the timeline is at a different age.
    pub fn water_gain(&self, s: &Species, care: Care, i: usize) -> (f32, bool) {
        let summer = self.schedule(care)[i];
        let retained = s.dry_retention(i);
        if !summer.dry || s.group == Group::Flower {
            return (0., false);
        }
        let factor = if i < self.soil_years {
            self.height_factor(s, self.rooting(care).1)
        } else {
            1.
        };
        let gain = (s.height_m[i + 1] - s.height_m[i]).max(0.)
            * factor
            * (1. - retained.unwrap_or(self.dry_increment_ratio))
            * self.relief(
                i,
                Summer {
                    irrigate: true,
                    ..summer
                },
            );
        (gain, retained.is_none())
    }

    /// Propagate only differences in annual extension. No change to nursery
    /// size or compounding. Soil effects stop after the study horizon.
    fn apply(&self, s: &mut Species, care: Care) {
        if s.group == Group::Flower || care.reference() || self.soils.is_empty() {
            return;
        }
        let (soil, ratio) = self.rooting(care);
        let schedule = self.schedule(care);
        let silt = self.height_factor(s, ratio);
        let mut fallback = false;
        let mut dh = 0.;
        let mut dw = 0.;
        let (mut h, mut w) = s.size(0.);
        for (i, &summer) in schedule.iter().enumerate() {
            let year = i + 1;
            let water = if summer.dry {
                let retained = s.dry_retention(i).unwrap_or_else(|| {
                    fallback = true;
                    self.dry_increment_ratio
                });
                retained + (1. - retained) * self.relief(i, summer)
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
            let evidence = if fallback {
                "Includes extrapolated drought response"
            } else if schedule.iter().any(|a| a.dry) {
                s.water_source().unwrap_or("General estimate")
            } else {
                "Rain covers demand"
            };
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

impl crate::planting::Recipe {
    pub fn woody_patch(&self, c: &Catalog) -> bool {
        self.density > 0.
            && self
                .mix
                .iter()
                .all(|(id, _)| c.get(id).is_some_and(|s| s.group != Group::Flower))
    }
}

impl crate::park::Park {
    pub fn enable_method(&mut self, c: &Catalog, model: &Model) -> Result<(), String> {
        if self.prior_care.is_some() {
            return Ok(());
        }
        if model.soils.is_empty() {
            return Err("Correct establishment.json first".into());
        }
        let mut candidate = self.clone();
        candidate.prior_care = Some(self.care);
        candidate.care = model.method(self.care);
        for p in &mut candidate.patches {
            let r = &mut p.recipe;
            if r.woody_patch(c) {
                p.prior_spacing = Some([r.density, r.cluster_m]);
                r.density = model.miyawaki.density;
                r.cluster_m = 0.;
            }
        }
        candidate.validate(c)?;
        *self = candidate;
        Ok(())
    }
    pub fn finish_method(&mut self, restore: bool) {
        if let Some(old) = self.prior_care.take()
            && restore
        {
            self.care = old;
        }
        for p in &mut self.patches {
            if let Some([density, cluster]) = p.prior_spacing.take()
                && restore
                && p.recipe.density > 0.
            {
                p.recipe.density = density;
                p.recipe.cluster_m = cluster;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ten_summer_designs_load_without_repeating_water_or_drought() {
        let s = Summer {
            dry: true,
            irrigate: true,
            weeks: 21,
            litres: 5.,
        };
        let old = ron::to_string(&[s; 10]).unwrap();
        let autosave: Care = ron::from_str(&format!("(schedule:Some({old}))")).unwrap();
        let json = serde_json::json!({"schedule": vec![s;10]});
        let file: Care = serde_json::from_value(json).unwrap();
        assert_eq!(autosave, file);
        let mut schedule = file.schedule.unwrap();
        assert_eq!(schedule[..10], [s; 10]);
        assert!(schedule[10..].iter().all(|v| !v.dry && !v.irrigate));
        schedule[19] = s;
        let new = Care {
            schedule: Some(schedule),
            ..file
        };
        assert_eq!(
            ron::from_str::<Care>(&ron::to_string(&new).unwrap()).unwrap(),
            new
        );
    }

    #[test]
    fn marginal_irrigation_matches_actual_curves_in_all_twenty_summers() {
        let m = Model::bundled().unwrap();
        let base = Catalog::embedded();
        let mut c = m.dry_site(Care::default(), Soil::Compacted, 0);
        c.silty = true;
        for i in 0..LAST_YEAR {
            let mut off = m.schedule(c);
            off[i] = Summer {
                dry: true,
                irrigate: false,
                weeks: 11,
                litres: 1.,
            };
            let mut on = off;
            on[i].irrigate = true;
            c.schedule = Some(off);
            let unwatered = m.scenario(&base, c);
            c.schedule = Some(on);
            let watered = m.scenario(&base, c);
            for ((s, a), b) in base
                .plants
                .iter()
                .zip(&unwatered.plants)
                .zip(&watered.plants)
            {
                let (gain, _) = m.water_gain(s, c, i);
                assert_eq!(a.size(i as f32), b.size(i as f32));
                assert!(
                    (b.height_m[i + 1] - a.height_m[i + 1] - gain).abs() < 1e-5,
                    "{}",
                    s.id
                );
            }
            if i >= 2 {
                assert_eq!(m.relief(i, on[i]), 0.25);
                assert_eq!(
                    m.relief(
                        i,
                        Summer {
                            litres: 10.,
                            weeks: 44,
                            ..on[i]
                        }
                    ),
                    1.
                );
                let s = base.get("arrayan").unwrap();
                let (gain, estimated) = m.water_gain(s, c, i);
                assert!(estimated && gain > 0.);
                on[i].dry = false;
                c.schedule = Some(on);
                assert_eq!(m.water_gain(s, c, i), (0., false));
            }
        }
    }

    #[test]
    fn old_files_preserve_two_dry_years_and_new_data_accepts_longer_studies() {
        let m = Model::bundled().unwrap();
        let legacy: Care =
            serde_json::from_str(r#"{"soil":"Tilled","dry":true,"summers":1}"#).unwrap();
        assert_eq!(m.schedule(legacy).iter().filter(|s| s.dry).count(), 2);
        assert_eq!(m.inputs(legacy, 1, 1.).water_l, 34.);
        let mut study = Catalog::embedded().get("quillay").unwrap().clone();
        study
            .water_response
            .as_mut()
            .unwrap()
            .dry
            .extend([Some(0.7), None, Some(0.95)]);
        assert_eq!(study.dry_retention(2), Some(0.7));
        assert_eq!(study.dry_retention(3), None);
        assert_eq!(study.dry_retention(4), Some(0.95));
        let response = study.water_response.as_mut().unwrap();
        assert!(response.validate("quillay").is_ok());
        response.dry.resize(21, Some(1.));
        assert!(response.validate("quillay").is_err());
        let mut c = m.method(legacy);
        c.schedule.as_mut().unwrap()[9].weeks = 53;
        assert!(c.validate(20.).is_err());
        c.schedule = None;
        c.layers.as_mut().unwrap().leaves_cm = -0.5;
        assert!(c.validate(20.).is_err());
    }

    #[test]
    fn material_quantities_and_intermediate_soil_response() {
        let m = Model::bundled().unwrap();
        let dry = m.dry_site(Care::default(), Soil::Compacted, 0);
        let full = m.method(dry);
        let mut mixed = full;
        let layers = mixed.layers.as_mut().unwrap();
        layers.compost_cm = 5.;
        layers.leaves_cm = 5.;
        layers.humus_cm = 1.;
        assert_eq!(m.rooting(full), m.rooting(mixed));
        let i = m.inputs(mixed, 60, 20.);
        assert_eq!(
            (
                i.water_l,
                i.weeks,
                i.compost_m3,
                i.leaves_m3,
                i.humus_m3,
                i.mulch_m3
            ),
            (8280., 69, 1., 1., 0.2, 1.52)
        );
        mixed.layers.as_mut().unwrap().work_cm = 30.;
        assert!(m.rooting(dry).0 < m.rooting(mixed).0 && m.rooting(mixed).0 < m.rooting(full).0);
        mixed.layers.as_mut().unwrap().leaves_cm = 0.;
        let half = m.rooting(mixed).0;
        mixed.layers.as_mut().unwrap().leaves_cm = 5.;
        assert!(half < m.rooting(mixed).0);
    }

    #[test]
    fn method_preserves_species_seeds_clearings_and_manual_placements() {
        use crate::planting::{Patch, Recipe};
        let catalog = Catalog::embedded();
        let m = Model::bundled().unwrap();
        let mut p = crate::park::Park::demo();
        let bed = Patch {
            points: p.site.corners(),
            seed: 7,
            prior_spacing: None,
            swaps: Default::default(),
            recipe: Recipe {
                name: "Local".into(),
                density: 0.6,
                cluster_m: 1.5,
                mix: vec![("quillay".into(), 2), ("boldo".into(), 1)],
            },
        };
        p.patches = vec![bed; 3];
        p.patches[1].recipe.density = 0.;
        p.patches[2].recipe.mix.push(("huilli".into(), 1));
        let original = p.clone();
        p.enable_method(&catalog, &m).unwrap();
        assert_eq!(p.patches[0].prior_spacing, Some([0.6, 1.5]));
        assert_eq!(p.patches[0].recipe.density, 3.);
        assert_eq!(p.patches[0].recipe.mix, original.patches[0].recipe.mix);
        assert_eq!(p.patches[1..], original.patches[1..]);
        assert_eq!(p.items, original.items);
        p.enable_method(&catalog, &m).unwrap();
        p.finish_method(true);
        assert_eq!(p, original);
    }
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
                        ..Default::default()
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
        assert!(Care { summers: 21, ..c }.validate(20.).is_err());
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
