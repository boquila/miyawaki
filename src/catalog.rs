//! Plant traits and twenty-year growth profiles. Editing guide in docs/plants.md.
mod document;
mod growth;
mod library;
pub mod review;
use growth::Growth;
pub use library::check_plant;
use serde::Deserialize;
use std::{collections::HashSet, fs, io, path::PathBuf};

pub const LAST_YEAR: usize = 20;

// Existing catalogs contain planting plus ten annual samples. Authors can
// replace any part of the extrapolated tail simply by appending measurements.
fn annual_curve<'de, D: serde::Deserializer<'de>>(d: D) -> Result<[f32; LAST_YEAR + 1], D::Error> {
    let v = Vec::<f32>::deserialize(d)?;
    if !(11..=LAST_YEAR + 1).contains(&v.len()) {
        return Err(serde::de::Error::custom(
            "Invalid growth curve length. Expected 11 to 21 annual sizes, beginning at planting",
        ));
    }
    let mut out = [f32::NAN; LAST_YEAR + 1];
    out[..v.len()].copy_from_slice(&v);
    Ok(out)
}

#[derive(Clone, Copy, Debug, Default, Deserialize, serde::Serialize, Eq, PartialEq, Hash)]
pub enum Season {
    #[default]
    Spring,
    Summer,
    Autumn,
    Winter,
}
impl Season {
    pub const ALL: [Self; 4] = [Self::Spring, Self::Summer, Self::Autumn, Self::Winter];
    pub fn months(self) -> &'static str {
        match self {
            Self::Spring => "Sep–Nov",
            Self::Summer => "Dec–Feb",
            Self::Autumn => "Mar–May",
            Self::Winter => "Jun–Aug",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq)]
pub enum Habit {
    #[default]
    Evergreen,
    Deciduous,
    SemiDeciduous,
    Perennial,
    Grass,
}
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq)]
pub enum Architecture {
    #[default]
    Standard,
    MultiStem,
    Umbrella,
    Open,
    Layered,
}
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq)]
pub enum Bark {
    #[default]
    Smooth,
    Mottled,
    Exfoliating,
    Fissured,
}
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq)]
pub enum LeafMargin {
    #[default]
    Standard,
    Revolute,
    Undulate,
    PairedCrenate,
    Biserrate,
}
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq)]
pub enum Phyllotaxis {
    #[default]
    Alternate,
    Opposite,
    Basal,
    Whorled,
}
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq)]
pub enum LeafShape {
    #[default]
    Oval,
    Lanceolate,
    Linear,
    Round,
    Lobed,
    Compound,
    Scale,
    Needle,
    Strap,
    Heart,
    Spiny,
}
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq)]
pub enum Inflorescence {
    #[default]
    Standard,
    Pendant,
    Raceme,
    Corymb,
    Spike,
    Tube,
    Lily,
    Star,
    Pouch,
    Cup,
    Plume,
    Rush,
    Rosette,
    Capitulum,
    Panicle,
    Orchid,
    Awned,
    Cyme,
    Umbel,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq)]
pub enum FloralDetail {
    #[default]
    Standard,
    Pompon,
    Globe,
    Pea,
    Urn,
    Recurved,
    FreeTepals,
    TwoLipped,
    Stellate,
    LobedBell,
    Trumpet,
}

fn one() -> f32 {
    1.
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq)]
pub enum Group {
    Tree,
    Shrub,
    Flower,
}

/// Visual habit, independent of taxonomic group.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq)]
pub enum Form {
    Round,
    Spreading,
    Column,
    Conifer,
    Palm,
    Whorled,
    Weeping,
    Shrub,
    Grass,
    Flower,
    Fern,
    Cactus,
}

/// Silhouette of the blade and its ultimate divisions.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq)]
pub enum Frond {
    #[default]
    Pinnate,
    Divided,
    Maidenhair,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Fruit {
    pub shape: FruitShape,
    pub color: [u8; 3],
    pub seasons: Vec<Season>,
    /// Length over width, excluding any stem or projecting style.
    pub aspect: Option<f32>,
    #[serde(default = "one")]
    pub scale: f32,
    #[serde(default)]
    pub round: bool,
    #[serde(default)]
    pub calyx: bool,
}
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
pub enum FruitShape {
    Berry,
    Drupe,
    Nut,
    Follicle,
    Follicles,
    Pod,
}
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Species {
    pub id: String,
    order: Option<u32>,
    pub(crate) water_response: Option<crate::establishment::Response>,
    pub name: String,
    pub scientific: String,
    pub group: Group,
    pub form: Form,
    #[serde(default)]
    pub frond: Frond,
    /// Longitudinal ribs on a succulent stem. A columnar cactus also has
    /// a mature stem width, independent of the spread across all its arms.
    pub ribs: Option<u8>,
    pub stem_diameter_cm: Option<f32>,
    pub foliage: [u8; 3],
    pub accent: [u8; 3],
    pub bark: [u8; 3],
    pub twig_bark: Option<[u8; 3]>,
    pub leaf_underside: Option<[u8; 3]>,
    pub leaf_vein: Option<[u8; 3]>,
    pub petiole: Option<[u8; 3]>,
    #[serde(default)]
    pub habit: Habit,
    #[serde(default)]
    pub signature: String,
    /// Short field-guide description, independent of design and water assumptions.
    #[serde(default)]
    pub habitat: String,
    /// Resolved from the habitat claim in sources.json on load.
    #[serde(skip)]
    pub(crate) habitat_url: Option<String>,
    #[serde(default)]
    pub architecture: Architecture,
    #[serde(default)]
    pub growth: Growth,
    #[serde(default)]
    pub bark_pattern: Bark,
    #[serde(default)]
    pub leaf_margin: LeafMargin,
    pub bark_accent: Option<[u8; 3]>,
    #[serde(default)]
    pub phyllotaxis: Phyllotaxis,
    #[serde(default)]
    pub leaf_shape: LeafShape,
    #[serde(default)]
    pub leaf_teeth: u8,
    #[serde(default)]
    pub bipinnate: bool,
    /// Opposing pairs on the primary rachis, and on each secondary rachis.
    pub division_pairs: Option<u8>,
    pub leaflet_pairs: Option<u8>,
    #[serde(default)]
    pub terminal_division: bool,
    /// Number of points per spine cluster on the shoot.
    #[serde(default)]
    pub thorn_count: u8,
    #[serde(default)]
    pub apiculate: bool,
    #[serde(default = "one")]
    pub leaf_scale: f32,
    #[serde(default = "one")]
    pub crown_density: f32,
    #[serde(default)]
    pub inflorescence: Inflorescence,
    #[serde(default)]
    pub floral_detail: FloralDetail,
    #[serde(default)]
    pub bloom: Vec<Season>,
    pub flower: Option<[u8; 3]>,
    pub flower_center: Option<[u8; 3]>,
    pub scape: Option<[u8; 3]>,
    pub anther: Option<[u8; 3]>,
    pub tepal_spot: Option<[u8; 3]>,
    pub lower_tepal_marks: Option<u8>,
    pub first_bloom_year: Option<u16>,
    pub first_fruit_year: Option<u16>,
    #[serde(default = "one")]
    pub flower_scale: f32,
    pub petals: Option<u8>,
    pub stamens: Option<u8>,
    pub flowers_per_cluster: Option<u8>,
    pub autumn: Option<[u8; 3]>,
    pub autumn_retention: Option<f32>,
    pub winter_retention: Option<f32>,
    pub summer_retention: Option<f32>,
    pub rasgos_pollination: Option<String>,
    pub rasgos_fruit: Option<String>,
    pub fruit: Option<Fruit>,
    pub rasgos_leaf_habit: Option<String>,
    pub rasgos_leaf: Option<String>,
    /// Reference trait only. It cannot predict the growth rate.
    pub rasgos_max_height_m: Option<f32>,
    pub increment_retention: Option<f32>,
    #[serde(deserialize_with = "annual_curve")]
    pub height_m: [f32; LAST_YEAR + 1],
    #[serde(deserialize_with = "annual_curve")]
    pub spread_m: [f32; LAST_YEAR + 1],
    #[serde(skip)]
    height_until: usize,
    #[serde(skip)]
    width_until: usize,
    #[serde(default)]
    pub observations: Vec<growth::Observation>,
    pub growth_source: Option<String>,
}

impl Species {
    fn project(&mut self) -> Result<(), String> {
        let factor = self.increment_retention.unwrap_or(match self.group {
            Group::Tree => 0.94,
            Group::Shrub => 0.78,
            Group::Flower => 0.,
        });
        if !(0. ..=1.).contains(&factor) {
            return Err(format!(
                "{} increment_retention must be between 0 and 1",
                self.id
            ));
        }
        for (curve, last) in [
            (&mut self.height_m, &mut self.height_until),
            (&mut self.spread_m, &mut self.width_until),
        ] {
            let n = curve.partition_point(|v| !v.is_nan());
            *last = n - 1;
            let mut growth = (curve[n - 1] - curve[n - 2]).max(0.);
            for i in n..=LAST_YEAR {
                growth *= factor;
                curve[i] = curve[i - 1] + growth;
            }
        }
        Ok(())
    }
    pub fn projection_label(&self, year: f32) -> Option<&'static str> {
        match (
            year > self.height_until as f32,
            year > self.width_until as f32,
        ) {
            (true, true) => Some("Extrapolated"),
            (true, false) => Some("Height projected"),
            (false, true) => Some("Width projected"),
            (false, false) => None,
        }
    }

    pub fn twig_color(&self) -> [u8; 3] {
        self.twig_bark.unwrap_or(self.bark)
    }
    // Uncalibrated tree reproduction is a seasonal illustration. Leave
    // newly installed nursery stock vegetative for the first three years.
    pub fn bloom_start(&self) -> u16 {
        self.first_bloom_year
            .or(self.first_fruit_year)
            .unwrap_or(if self.group == Group::Tree { 3 } else { 0 })
    }
    pub fn blooms(&self, season: Season, year: f32) -> bool {
        year >= self.bloom_start() as f32 && self.bloom.contains(&season)
    }
    pub fn fruit_at(&self, season: Season, year: f32) -> Option<&Fruit> {
        self.fruit_in(season)
            .filter(|_| year >= self.first_fruit_year.unwrap_or_else(|| self.bloom_start()) as f32)
    }
    pub fn fruit_in(&self, season: Season) -> Option<&Fruit> {
        self.fruit.as_ref().filter(|f| f.seasons.contains(&season))
    }
    pub fn status(&self, season: Season, year: f32) -> &'static str {
        if self.fruit_at(season, year).is_some() {
            if self.blooms(season, year) {
                "Bloom & fruit"
            } else {
                "In fruit"
            }
        } else if self.blooms(season, year) {
            if self.form == Form::Grass {
                "Seed heads"
            } else {
                "Flowering"
            }
        } else if self.form == Form::Cactus {
            "Vegetative"
        } else if self.retention(season) == 0. {
            "Leafless"
        } else if self.retention(season) < 0.6 {
            "Reduced foliage"
        } else {
            "In leaf"
        }
    }
    pub fn flower_color(&self) -> Option<[u8; 3]> {
        if self.form == Form::Fern {
            return None;
        }
        self.flower
            .or_else(|| (self.group != Group::Tree).then_some(self.accent))
    }
    pub fn retention(&self, season: Season) -> f32 {
        match season {
            Season::Spring => 1.,
            Season::Summer => self.summer_retention.unwrap_or(1.),
            Season::Autumn => self.autumn_retention.unwrap_or(1.),
            Season::Winter => self.winter_retention.unwrap_or(match self.habit {
                Habit::Deciduous => 0.,
                Habit::SemiDeciduous => 0.42,
                Habit::Perennial => 0.3,
                Habit::Grass => 0.8,
                Habit::Evergreen => 1.,
            }),
        }
    }
    /// Returns total height and full crown or clump diameter, both in metres.
    pub fn size(&self, year: f32) -> (f32, f32) {
        let year = if year.is_nan() {
            0.0
        } else {
            year.clamp(0.0, LAST_YEAR as f32)
        };
        let i = year.floor() as usize;
        let j = year.ceil() as usize;
        let sample = |values: &[f32]| values[i] + year.fract() * (values[j] - values[i]);
        (sample(&self.height_m), sample(&self.spread_m))
    }

    fn validate(&self) -> Result<(), String> {
        self.growth.validate(&self.id)?;
        if self.form == Form::Cactus {
            if self.group != Group::Shrub || !matches!(self.ribs, Some(4..=48)) {
                return Err(format!(
                    "{} cactus needs the Shrub layer and 4–48 ribs",
                    self.id
                ));
            }
            if self
                .stem_diameter_cm
                .is_some_and(|v| !(1.0..=100.0).contains(&v))
            {
                return Err(format!(
                    "{} stem_diameter_cm must be between 1 and 100",
                    self.id
                ));
            }
        } else if self.ribs.is_some() || self.stem_diameter_cm.is_some() {
            return Err(format!(
                "{} ribs and stem_diameter_cm require the Cactus form",
                self.id
            ));
        }
        if self.form == Form::Fern {
            if self.group != Group::Flower
                || !self.bloom.is_empty()
                || self.flower.is_some()
                || self.flower_center.is_some()
                || self.flowers_per_cluster.is_some()
                || self.inflorescence != Inflorescence::Standard
                || self.floral_detail != FloralDetail::Standard
                || self.petals.is_some()
                || self.stamens.is_some()
                || self.fruit.is_some()
                || self.first_bloom_year.is_some()
                || self.first_fruit_year.is_some()
            {
                return Err(format!(
                    "{} fern needs the ground layer (Flower), an empty bloom calendar and no flowers or fruit",
                    self.id
                ));
            }
        } else if self.frond != Frond::Pinnate {
            return Err(format!(
                "{} divided or maidenhair fronds require the Fern form",
                self.id
            ));
        }
        if (self.bipinnate || self.division_pairs.is_some() || self.terminal_division)
            && self.leaf_shape != LeafShape::Compound
            || self.leaflet_pairs.is_some() && !self.bipinnate
            || [self.division_pairs, self.leaflet_pairs]
                .into_iter()
                .flatten()
                .any(|n| !(1..=32).contains(&n))
        {
            return Err(format!(
                "{} needs a Compound leaf with 1–32 division_pairs and leaflet_pairs only on bipinnate leaves",
                self.id
            ));
        }
        if let Some(response) = &self.water_response {
            response.validate(&self.id)?;
        }
        for (i, p) in self.observations.iter().enumerate() {
            if p.survival_pct.is_some_and(|v| !(0. ..=100.).contains(&v)) {
                return Err(format!(
                    "{} observations[{i}].survival_pct must be between 0 and 100",
                    self.id
                ));
            }
            if p.year > LAST_YEAR
                || p.height_m <= 0.
                || !p.height_m.is_finite()
                || p.collar_mm.is_some_and(|v| !(0.2..=1000.).contains(&v))
                || (i > 0 && self.observations[i - 1].year >= p.year)
            {
                return Err(format!(
                    "{} needs positive observations in increasing years 0–20",
                    self.id
                ));
            }
        }
        if self.growth.shoot.is_some() && self.phyllotaxis != Phyllotaxis::Opposite {
            return Err(format!(
                "{} growth.shoot expects opposite leaf pairs",
                self.id
            ));
        }
        if self.id.is_empty()
            || matches!(self.id.as_str(), "bench" | "patch")
            || !self
                .id
                .bytes()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
        {
            return Err(format!("invalid plant ID {:?}", self.id));
        }
        if self.name.trim().is_empty() || self.scientific.trim().is_empty() {
            return Err(format!("{} needs a common and scientific name", self.id));
        }
        for (field, value) in [
            ("fruit.scale", self.fruit.as_ref().map_or(1., |f| f.scale)),
            ("leaf_scale", self.leaf_scale),
            ("flower_scale", self.flower_scale),
            ("crown_density", self.crown_density),
        ] {
            if !(0.1..=3.).contains(&value) {
                return Err(format!("{} {field} must be between 0.1 and 3", self.id));
            }
        }
        for (field, value) in [
            ("summer_retention", self.summer_retention),
            ("autumn_retention", self.autumn_retention),
            ("winter_retention", self.winter_retention),
        ] {
            if value.is_some_and(|x| !(0. ..=1.).contains(&x)) {
                return Err(format!("{} {field} must be between 0 and 1", self.id));
            }
        }
        if let Some(f) = &self.fruit
            && let Some(aspect) = f.aspect
            && (!(0.5..=5.).contains(&aspect)
                || f.shape == FruitShape::Follicles
                || (f.shape == FruitShape::Pod && !f.round))
        {
            return Err(format!(
                "{} fruit.aspect requires a length to width ratio of 0.5 to 5 on a berry, drupe, nut, single follicle or round pod",
                self.id
            ));
        }
        if let Some(f) = &self.fruit
            && (f.seasons.is_empty()
                || !matches!(
                    self.form,
                    Form::Round
                        | Form::Column
                        | Form::Weeping
                        | Form::Spreading
                        | Form::Conifer
                        | Form::Shrub
                        | Form::Cactus
                ))
        {
            return Err(format!(
                "{} fruit needs a branched tree, shrub or cactus and at least one season",
                self.id
            ));
        }
        if let (Some(b), Some(f)) = (self.first_bloom_year, self.first_fruit_year)
            && f < b
        {
            return Err(format!("{} first fruit precedes first bloom", self.id));
        }
        // A flower such as Azara serrata may have showy stamens but no petals.
        if self.petals == Some(0) && self.stamens.unwrap_or(0) == 0 {
            return Err(format!("{} needs stamens for a petal-free flower", self.id));
        }
        if self.flowers_per_cluster == Some(0) {
            return Err(format!("{} flowers_per_cluster must be positive", self.id));
        }
        if self
            .bloom
            .iter()
            .enumerate()
            .any(|(i, s)| self.bloom[..i].contains(s))
        {
            return Err(format!("{} repeated bloom season", self.id));
        }
        if self
            .growth_source
            .as_ref()
            .is_some_and(|s| s.trim().is_empty())
        {
            return Err(format!("{} has an empty growth_source", self.id));
        }
        if self
            .rasgos_max_height_m
            .is_some_and(|h| !h.is_finite() || h <= 0.0)
        {
            return Err(format!("{} has invalid rasgos_max_height_m", self.id));
        }
        for (field, values) in [("height_m", &self.height_m), ("spread_m", &self.spread_m)] {
            for (year, &value) in values.iter().enumerate() {
                if !value.is_finite() || value <= 0.0 {
                    return Err(format!("{} {field}[{year}] must be positive", self.id));
                }
            }
        }
        Ok(())
    }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Catalog {
    pub plants: Vec<Species>,
}

fn data_paths(file: &str) -> impl Iterator<Item = PathBuf> {
    let beside_exe = std::env::current_exe()
        .ok()
        .and_then(|path| path.parent().map(|dir| dir.join(file)));
    std::iter::once(PathBuf::from(file)).chain(beside_exe)
}

pub(crate) fn plant_directory() -> PathBuf {
    data_paths("data/plants")
        .find(|p| p.is_dir())
        .unwrap_or_default()
}

/// Use the same search order for editable data in the checkout and in packages.
pub(crate) fn load_data<T>(
    file: &str,
    bundled: &str,
    parse: impl Fn(&str) -> Result<T, String>,
) -> Result<T, String> {
    for path in data_paths(file) {
        match fs::read_to_string(&path) {
            Ok(json) => return parse(&json).map_err(|e| format!("{}: {e}", path.display())),
            Err(e) if e.kind() == io::ErrorKind::NotFound => continue,
            Err(e) => return Err(format!("{}: {e}", path.display())),
        }
    }
    parse(bundled)
}

impl Catalog {
    #[cfg(test)]
    pub fn embedded() -> Self {
        Self::bundled().expect("invalid bundled plant catalog")
    }

    pub fn from_json(json: &str) -> Result<Self, String> {
        let mut catalog: Self =
            serde_json::from_str(json.trim_start_matches('\u{feff}')).map_err(|e| e.to_string())?;
        if catalog.plants.is_empty() {
            return Err("empty plant catalog".into());
        }
        let mut ids = HashSet::new();
        for plant in &mut catalog.plants {
            plant.project()?;
            plant.validate()?;
            if !ids.insert(&plant.id) {
                return Err(format!("duplicate plant ID {}", plant.id));
            }
        }
        Ok(catalog)
    }

    pub fn get(&self, id: &str) -> Option<&Species> {
        self.plants.iter().find(|plant| plant.id == id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> serde_json::Value {
        let mut data: serde_json::Value =
            serde_json::from_str(include_str!("../data/plants/arrayan/traits.json")).unwrap();
        let growth: serde_json::Value =
            serde_json::from_str(include_str!("../data/plants/arrayan/growth.json")).unwrap();
        data.as_object_mut()
            .unwrap()
            .extend(growth.as_object().unwrap().clone());
        let mut other = data.clone();
        other["id"] = "other".into();
        serde_json::json!({"plants":[data,other]})
    }

    #[test]
    fn bundled_catalog_covers_three_strata() {
        let catalog = Catalog::embedded();
        for group in [Group::Tree, Group::Shrub, Group::Flower] {
            assert!(catalog.plants.iter().filter(|p| p.group == group).count() >= 20);
        }
        for plant in &catalog.plants {
            if let Some(max) = plant.rasgos_max_height_m {
                assert!(plant.height_m.iter().all(|&h| h <= max), "{}", plant.id);
            }
        }
    }

    #[test]
    fn reproductive_and_stem_fields_match_the_plant_form() {
        let c = Catalog::embedded();
        let mut fern = c.get("ampe").unwrap().clone();
        assert!(fern.flower_color().is_none());
        fern.bloom.push(Season::Spring);
        assert!(fern.validate().unwrap_err().contains("fern"));
        fern.bloom.clear();
        let mut cactus = c.get("quisco").unwrap().clone();
        fern.fruit = cactus.fruit.clone();
        assert!(fern.validate().unwrap_err().contains("fern"));
        assert_eq!(cactus.status(Season::Spring, 6.), "Vegetative");
        assert_eq!(cactus.status(Season::Spring, 7.), "Flowering");
        assert_eq!(cactus.status(Season::Summer, 8.), "In fruit");
        cactus.stem_diameter_cm = Some(0.);
        assert!(cactus.validate().unwrap_err().contains("stem_diameter_cm"));
        cactus.stem_diameter_cm = None;
        cactus.ribs = Some(49);
        assert!(cactus.validate().unwrap_err().contains("ribs"));
        cactus.form = Form::Shrub;
        assert!(cactus.validate().unwrap_err().contains("Cactus"));
    }

    #[test]
    fn winter_behavior_and_independent_overrides() {
        let c = Catalog::embedded();
        let arrayan = c.get("arrayan").unwrap();
        let oak = c.get("roble").unwrap();
        assert_eq!(arrayan.retention(Season::Winter), 1.);
        assert_eq!(oak.retention(Season::Winter), 0.);
        assert_eq!(oak.retention(Season::Summer), 1.);
        let fuchsia = c.get("palo-rosado").unwrap();
        assert!(fuchsia.retention(Season::Summer) < fuchsia.retention(Season::Winter));
        assert!(fuchsia.bloom.contains(&Season::Winter));
        let mut data = sample();
        data["plants"][0]["winter_retention"] = 1.2.into();
        assert!(
            Catalog::from_json(&data.to_string())
                .unwrap_err()
                .contains("winter_retention")
        );
    }

    #[test]
    fn flower_without_petals_and_dormant_bulb() {
        let c = Catalog::embedded();
        let mut corcolen = c.get("corcolen").unwrap().clone();
        assert_eq!(corcolen.petals, Some(0));
        assert!(corcolen.stamens.is_some_and(|n| n > 0));
        corcolen.stamens = None;
        assert!(corcolen.validate().unwrap_err().contains("stamens"));
        let mut huilli = c.get("huilli").unwrap().clone();
        assert!(huilli.retention(Season::Summer) < huilli.retention(Season::Autumn));
        assert!(huilli.retention(Season::Autumn) < huilli.retention(Season::Winter));
        assert_eq!(huilli.status(Season::Spring, 6.), "Flowering");
        huilli.autumn_retention = Some(1.1);
        assert!(huilli.validate().unwrap_err().contains("autumn_retention"));
    }

    #[test]
    fn samples_each_dimension_and_stops_at_endpoints() {
        let catalog = Catalog::embedded();
        let mut plant = catalog.get("arrayan").unwrap().clone();
        plant.height_m[1] = 0.5;
        plant.height_m[2] = 1.5;
        plant.spread_m[1] = 0.5;
        plant.spread_m[2] = 1.0;
        assert_eq!(plant.size(1.5), (1.0, 0.75));
        assert_eq!(plant.size(-1.0), plant.size(0.0));
        assert_eq!(plant.size(50.0), plant.size(20.0));
        for i in 0..=LAST_YEAR {
            assert_eq!(plant.size(i as f32), (plant.height_m[i], plant.spread_m[i]));
        }
    }

    #[test]
    fn explicit_years_override_the_taper_independently() {
        let c = Catalog::embedded();
        let tree = c.get("arrayan").unwrap();
        assert_eq!(tree.projection_label(10.), None);
        assert_eq!(tree.projection_label(11.), Some("Extrapolated"));
        let notro = c.get("notro").unwrap();
        assert_eq!(notro.size(12.).0, 9.04);
        assert_eq!(notro.projection_label(12.), Some("Width projected"));
        assert_eq!(notro.projection_label(13.), Some("Extrapolated"));
        let h = &tree.height_m;
        assert!((h[11] - h[10] - (h[10] - h[9]) * 0.94).abs() < 0.00001);
        assert!(h[20] > h[11] && h[20] - h[19] < h[11] - h[10]);
        for s in &c.plants {
            if s.group == Group::Flower {
                assert_eq!(s.size(20.), s.size(10.));
            }
        }
        let mut data = sample();
        let first = &mut data["plants"][0];
        first["increment_retention"] = 0.into();
        first["height_m"].as_array_mut().unwrap().push(4.into());
        let custom = Catalog::from_json(&data.to_string()).unwrap();
        let tree = &custom.plants[0];
        assert_eq!(tree.height_m[11], 4.);
        assert_eq!(tree.size(20.), (4., tree.spread_m[10]));
        data["plants"][0]["increment_retention"] = 1.1.into();
        assert!(
            Catalog::from_json(&data.to_string())
                .unwrap_err()
                .contains("increment_retention")
        );
    }

    #[test]
    fn invalid_overrides_get_diagnostics() {
        let mut data = sample();
        data["plants"][0]["fruit"]["aspect"] = 0.into();
        assert!(
            Catalog::from_json(&data.to_string())
                .unwrap_err()
                .contains("fruit.aspect")
        );
        data["plants"][0]["fruit"]["aspect"] = 1.into();
        data["plants"][1]["id"] = data["plants"][0]["id"].clone();
        assert!(
            Catalog::from_json(&data.to_string())
                .unwrap_err()
                .contains("duplicate")
        );
        data["plants"][0]["spread_m"][3] = 0.into();
        assert!(
            Catalog::from_json(&data.to_string())
                .unwrap_err()
                .contains("spread_m[3]")
        );
        data["plants"][0]["height_m"] = serde_json::json!([1]);
        assert!(
            Catalog::from_json(&data.to_string())
                .unwrap_err()
                .contains("length")
        );
    }
}
