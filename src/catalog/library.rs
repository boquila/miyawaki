//! Check each evidence file once. Only the field guide link travels with a species.
use super::{Catalog, Species};
use serde::Deserialize;
use serde_json::Value;
use std::{
    collections::{HashMap, HashSet},
    fs,
    path::Path,
};

const BUNDLED: &[(&str, [&str; 3])] = include!(concat!(env!("OUT_DIR"), "/plants.rs"));
const LIBRARY: &str = "data/plants";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Sources {
    references: HashMap<String, String>,
    evidence: Vec<Claim>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Claim {
    fields: Vec<String>,
    basis: Basis,
    source: Option<String>,
    notes: String,
    reviewer: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum Basis {
    Measured,
    Reported,
    Inferred,
    Estimated,
    Illustrative,
}

// Resolve a dotted path such as growth.shoot or observations[1].height_m.
// Only actual entries can be cited, never automatically projected years.
fn field<'a>(mut data: &'a Value, path: &str) -> Option<&'a Value> {
    for part in path.split('.') {
        if let Some((key, index)) = part.split_once('[') {
            let n = index.strip_suffix(']')?.parse::<usize>().ok()?;
            if part != format!("{key}[{n}]") {
                return None;
            }
            data = data.get(key)?.get(n)?;
        } else {
            data = data.get(part)?;
        }
    }
    Some(data)
}

impl Sources {
    fn check(&self, data: &Value) -> Result<(), String> {
        for (key, citation) in &self.references {
            if key.trim().is_empty() || citation.trim().is_empty() {
                return Err(format!("Missing reference name or citation for {key:?}"));
            }
        }
        let mut seen = HashSet::new();
        for (i, claim) in self.evidence.iter().enumerate() {
            if claim.fields.is_empty()
                || claim.notes.trim().is_empty()
                || claim.reviewer.as_ref().is_some_and(|s| s.trim().is_empty())
            {
                return Err(format!("Check fields, notes and reviewer in evidence[{i}]"));
            }
            if let Some(key) = &claim.source {
                if !self.references.contains_key(key) {
                    return Err(format!("Unknown reference {key:?} in evidence[{i}]"));
                }
            } else if matches!(
                claim.basis,
                Basis::Measured | Basis::Reported | Basis::Inferred
            ) {
                return Err(format!("Missing source in evidence[{i}]"));
            }
            for path in &claim.fields {
                if field(data, path).is_none_or(Value::is_null) {
                    return Err(format!("Unknown or empty field {path:?} in evidence[{i}]"));
                }
                if !seen.insert(path) {
                    return Err(format!("Repeated evidence for {path:?}"));
                }
            }
        }
        Ok(())
    }
}

fn parse(id: &str, [traits, growth, sources]: [&str; 3]) -> Result<Species, String> {
    let read = super::document::read;
    validate(
        id,
        [
            read(traits, "traits.json")?,
            read(growth, "growth.json")?,
            read(sources, "sources.json")?,
        ],
    )
}

pub(super) fn validate(id: &str, [traits, growth, sources]: [Value; 3]) -> Result<Species, String> {
    let Value::Object(mut data) = traits else {
        return Err("traits.json: expected an object".into());
    };
    let Value::Object(growth) = growth else {
        return Err("growth.json: expected an object".into());
    };
    for (fields, file, is_growth) in [
        (&data, "traits.json", false),
        (&growth, "growth.json", true),
    ] {
        for key in fields.keys() {
            let belongs = matches!(
                key.as_str(),
                "growth"
                    | "height_m"
                    | "spread_m"
                    | "observations"
                    | "growth_source"
                    | "increment_retention"
                    | "first_bloom_year"
                    | "first_fruit_year"
                    | "water_response"
            );
            if belongs != is_growth {
                return Err(format!("{file}: misplaced field {key:?}"));
            }
        }
    }
    data.extend(growth);
    let data = Value::Object(data);
    let mut plant =
        Species::deserialize(&data).map_err(|e| format!("traits.json or growth.json: {e}"))?;
    if plant.id != id {
        return Err(format!(
            "traits.json: id {:?} must match folder {id:?}",
            plant.id
        ));
    }
    plant.project()?;
    plant.validate()?;
    let sources = Sources::deserialize(sources).map_err(|e| format!("sources.json: {e}"))?;
    sources
        .check(&data)
        .map_err(|e| format!("sources.json: {e}"))?;
    // Citations can also be plain text, or refer to a field notebook.
    plant.habitat_url = sources
        .evidence
        .iter()
        .find(|claim| claim.fields.iter().any(|field| field == "habitat"))
        .and_then(|claim| claim.source.as_ref())
        .and_then(|id| sources.references.get(id))
        .filter(|url| url.starts_with("https://") || url.starts_with("http://"))
        .cloned();
    Ok(plant)
}

/// Check just this folder, independently of other plants, parks and settings.
pub fn check_plant(dir: &Path) -> Result<Species, String> {
    let id = dir
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or("Expected a plant folder")?;
    let read = |name| {
        let path = dir.join(name);
        fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))
    };
    parse(
        id,
        [
            &read("traits.json")?,
            &read("growth.json")?,
            &read("sources.json")?,
        ],
    )
    .map_err(|e| format!("{}: {e}", dir.display()))
}

impl Catalog {
    pub fn load() -> Result<Self, String> {
        for path in super::data_paths(LIBRARY) {
            if path
                .try_exists()
                .map_err(|e| format!("{}: {e}", path.display()))?
            {
                return Self::from_directory(&path);
            }
        }
        Self::bundled()
    }

    pub fn from_directory(root: &Path) -> Result<Self, String> {
        let mut plants = Vec::new();
        for entry in fs::read_dir(root).map_err(|e| format!("{}: {e}", root.display()))? {
            let entry = entry.map_err(|e| e.to_string())?;
            if entry.file_type().map_err(|e| e.to_string())?.is_dir()
                && !entry.file_name().to_string_lossy().starts_with('.')
            {
                plants.push(check_plant(&entry.path())?);
            }
        }
        Self::ordered(plants)
    }

    pub fn bundled() -> Result<Self, String> {
        let plants = BUNDLED
            .iter()
            .map(|&(id, files)| parse(id, files).map_err(|e| format!("{id}: {e}")))
            .collect::<Result<_, _>>()?;
        Self::ordered(plants)
    }

    fn ordered(mut plants: Vec<Species>) -> Result<Self, String> {
        if plants.is_empty() {
            return Err("Empty plant library".into());
        }
        plants.sort_by(|a, b| {
            a.order
                .unwrap_or(u32::MAX)
                .cmp(&b.order.unwrap_or(u32::MAX))
                .then_with(|| a.id.cmp(&b.id))
        });
        Ok(Self { plants })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    // Keep validation tests independent of revisions to live biological records.
    fn fixture(dir: &Path) {
        fs::create_dir(dir).unwrap();
        let traits = json!({
            "id":"sample", "name":"Test", "scientific":"Example species", "group":"Tree",
            "form":"Round", "foliage":[0,0,0], "accent":[0,0,0], "bark":[0,0,0]
        });
        let growth = json!({
            "height_m":[0.2,0.3,0.4,0.5,0.6,0.7,0.8,0.9,1,1.1,1.2],
            "spread_m":[0.1,0.2,0.3,0.4,0.5,0.6,0.7,0.8,0.9,1,1.1],
            "observations":[{"year":3,"height_m":0.5}],
            "water_response":{"dry":[1,null],"source":"Example"}
        });
        fs::write(dir.join("traits.json"), traits.to_string()).unwrap();
        fs::write(dir.join("growth.json"), growth.to_string()).unwrap();
        fs::write(
            dir.join("sources.json"),
            r#"{"references":{},"evidence":[]}"#,
        )
        .unwrap();
    }

    #[test]
    fn one_folder_is_independent_and_bad_edits_block_full_reload() {
        let root = tempfile::tempdir().unwrap();
        let dir = root.path().join("sample");
        fixture(&dir);
        let file = dir.join("growth.json");
        let mut growth: Value = serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
        growth["height_m"][3] = json!(0.48);
        growth["water_response"]["dry"][1] = json!(0.65);
        fs::write(&file, growth.to_string()).unwrap();
        let catalog = Catalog::from_directory(root.path()).unwrap();
        let plant = catalog.get("sample").unwrap();
        assert_eq!(plant.size(3.).0, 0.48);
        assert_eq!(plant.dry_retention(1), Some(0.65));
        fixture(&root.path().join("other"));
        let err = Catalog::from_directory(root.path()).unwrap_err();
        assert!(err.contains("other") && err.contains("traits.json"));
        assert!(check_plant(&dir).is_ok());
        growth["water_response"]["dry"][1] = json!(1.2);
        fs::write(&file, growth.to_string()).unwrap();
        assert!(check_plant(&dir).unwrap_err().contains("water_response"));
        assert_eq!(plant.dry_retention(1), Some(0.65));
    }

    #[test]
    fn check_field_references_and_reject_unsupported_measurements() {
        let root = tempfile::tempdir().unwrap();
        let dir = root.path().join("sample");
        fixture(&dir);
        let file = dir.join("sources.json");
        let mut doc = json!({"references":{"trial":"Field book, p. 6"},"evidence":[{
            "fields":["height_m","observations[0].height_m"], "basis":"measured",
            "source":"trial","notes":"El Yali, three years in shade","reviewer":"Reviewer, 2026"
        }]});
        let check = |doc: &Value| {
            fs::write(&file, doc.to_string()).unwrap();
            check_plant(&dir)
        };
        assert!(check(&doc).is_ok());
        for path in [
            "height_m",
            "height_m[20]",
            "height_m[03]",
            "observations[3]",
            "growth.missing",
        ] {
            doc["evidence"][0]["fields"][1] = json!(path);
            assert!(check(&doc).unwrap_err().contains("sources.json"));
        }
        doc["evidence"][0]["fields"][1] = json!("height_m[3]");
        doc["evidence"][0]["source"] = json!("typo");
        assert!(check(&doc).unwrap_err().contains("typo"));
        doc["evidence"][0]["source"] = Value::Null;
        assert!(check(&doc).unwrap_err().contains("Missing source"));
    }

    #[test]
    fn embedded_and_disk_catalog_keep_the_same_order() {
        let disk = Catalog::from_directory(Path::new(LIBRARY)).unwrap();
        let bundled = Catalog::bundled().unwrap();
        assert_eq!(disk.plants.len(), bundled.plants.len());
        for (a, b) in disk.plants.iter().zip(&bundled.plants) {
            assert_eq!(a.id, b.id);
            assert_eq!(a.habitat_url, b.habitat_url);
            assert_eq!(a.height_m, b.height_m);
            assert_eq!(a.spread_m, b.spread_m);
        }
    }
}
