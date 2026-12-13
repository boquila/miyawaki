//! Plant traits and ten-year growth profiles. Editing guide in docs/plants.md.
use serde::Deserialize;
use std::{collections::HashSet, fs, io, path::PathBuf};

const FILE: &str = "data/plants.json";
const BUNDLED: &str = include_str!("../data/plants.json");
pub const LAST_YEAR: usize = 10;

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
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Species {
    pub id: String,
    pub name: String,
    pub scientific: String,
    pub group: Group,
    pub form: Form,
    pub foliage: [u8; 3],
    pub accent: [u8; 3],
    pub bark: [u8; 3],
    /// Reference trait only. It cannot predict the growth rate.
    pub rasgos_max_height_m: Option<f32>,
    pub height_m: [f32; LAST_YEAR + 1],
    pub spread_m: [f32; LAST_YEAR + 1],
    pub growth_source: Option<String>,
}

impl Species {
    /// Returns total height and full crown or clump diameter, both in metres.
    pub fn size(&self, year: f32) -> (f32, f32) {
        let year = year.max(0.0).min(LAST_YEAR as f32);
        let i = year.floor() as usize;
        let j = year.ceil() as usize;
        let sample = |values: &[f32]| values[i] + year.fract() * (values[j] - values[i]);
        (sample(&self.height_m), sample(&self.spread_m))
    }

    fn validate(&self) -> Result<(), String> {
        if self.id.is_empty() || self.id == "bench" || !self.id.bytes().all(|c| {
            c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-'
        }) {
            return Err(format!("invalid plant ID {:?}", self.id));
        }
        if self.name.trim().is_empty() || self.scientific.trim().is_empty() {
            return Err(format!("{} needs a common and scientific name", self.id));
        }
        if self.rasgos_max_height_m.is_some_and(|h| !h.is_finite() || h <= 0.0) {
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

impl Catalog {
    /// A missing override is fine. A malformed override should reach the user.
    pub fn load() -> Result<Self, String> {
        let beside_exe = std::env::current_exe().ok().and_then(|path| {
            path.parent().map(|dir| dir.join(FILE))
        });
        for path in std::iter::once(PathBuf::from(FILE)).chain(beside_exe) {
            match fs::read_to_string(&path) {
                Ok(json) => return Self::from_json(&json).map_err(|e| format!("{}: {e}", path.display())),
                Err(e) if e.kind() == io::ErrorKind::NotFound => continue,
                Err(e) => return Err(format!("{}: {e}", path.display())),
            }
        }
        Self::from_json(BUNDLED)
    }

    pub fn embedded() -> Self {
        Self::from_json(BUNDLED).expect("invalid bundled plant catalog")
    }

    pub fn from_json(json: &str) -> Result<Self, String> {
        let catalog: Self = serde_json::from_str(json.trim_start_matches('\u{feff}')).map_err(|e| e.to_string())?;
        if catalog.plants.is_empty() {
            return Err("empty plant catalog".into());
        }
        let mut ids = HashSet::new();
        for plant in &catalog.plants {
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

    #[test]
    fn bundled_catalog_covers_three_strata() {
        let catalog = Catalog::embedded();
        for group in [Group::Tree, Group::Shrub, Group::Flower] {
            assert!(catalog.plants.iter().filter(|p| p.group == group).count() >= 10);
        }
        for plant in &catalog.plants {
            if let Some(max) = plant.rasgos_max_height_m {
                assert!(plant.height_m.iter().all(|&h| h <= max), "{}", plant.id);
            }
        }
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
        assert_eq!(plant.size(50.0), plant.size(10.0));
        for i in 0..=LAST_YEAR {
            assert_eq!(plant.size(i as f32), (plant.height_m[i], plant.spread_m[i]));
        }
    }

    #[test]
    fn invalid_overrides_get_diagnostics() {
        let mut data: serde_json::Value = serde_json::from_str(BUNDLED).unwrap();
        data["plants"][1]["id"] = data["plants"][0]["id"].clone();
        assert!(Catalog::from_json(&data.to_string()).unwrap_err().contains("duplicate"));
        data["plants"][0]["spread_m"][3] = 0.into();
        assert!(Catalog::from_json(&data.to_string()).unwrap_err().contains("spread_m[3]"));
        data["plants"][0]["height_m"] = serde_json::json!([1]);
        assert!(Catalog::from_json(&data.to_string()).unwrap_err().contains("length"));
    }
}
