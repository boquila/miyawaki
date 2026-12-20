//! The reviewer and audit use the original fields, before projecting annual curves.
use serde_json::Value;
use std::{fs, path::Path};

pub const FILES: [&str; 3] = ["traits.json", "growth.json", "sources.json"];

#[derive(Clone, PartialEq)]
pub struct Record {
    pub traits: Value,
    pub growth: Value,
    pub sources: Value,
}

pub struct Field<'a> {
    pub path: String,
    pub pointer: String,
    pub value: &'a Value,
    pub claim: Option<&'a Value>,
}

impl Record {
    pub fn read(folder: &Path) -> Result<Self, String> {
        let id = folder
            .file_name()
            .and_then(|n| n.to_str())
            .ok_or("Choose a species folder")?;
        let read = |file: &str| {
            let path = folder.join(file);
            fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))
        };
        let [traits, growth, sources] = FILES;
        let raw = [read(traits)?, read(growth)?, read(sources)?];
        super::library::parse(id, raw.each_ref().map(String::as_str))?;
        let [traits, growth, sources] =
            raw.map(|s| serde_json::from_str(s.trim_start_matches('\u{feff}')));
        Ok(Self {
            traits: traits.map_err(|e| e.to_string())?,
            growth: growth.map_err(|e| e.to_string())?,
            sources: sources.map_err(|e| e.to_string())?,
        })
    }

    pub fn documents(&self) -> [&Value; 3] {
        [&self.traits, &self.growth, &self.sources]
    }

    pub fn validate(&self) -> Result<(), String> {
        let json = self.documents().map(Value::to_string);
        super::library::parse(
            self.traits["id"].as_str().ok_or("Missing species ID")?,
            json.each_ref().map(String::as_str),
        )
        .map(|_| ())
    }

    pub fn fields(&self, growth: bool) -> Vec<Field<'_>> {
        let mut rows = vec![];
        let data = if growth { &self.growth } else { &self.traits };
        self.collect(data, String::new(), String::new(), None, &mut rows);
        rows
    }

    fn collect<'a>(
        &'a self,
        value: &'a Value,
        path: String,
        pointer: String,
        inherited: Option<&'a Value>,
        rows: &mut Vec<Field<'a>>,
    ) {
        let claim = self.sources["evidence"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|c| {
                c["fields"]
                    .as_array()
                    .is_some_and(|xs| xs.iter().any(|x| x == &path))
            })
            .or(inherited);
        match value {
            Value::Object(map) => {
                for (key, child) in map {
                    if path.is_empty() && matches!(key.as_str(), "id" | "order") {
                        continue;
                    }
                    let name = if path.is_empty() {
                        key.clone()
                    } else {
                        format!("{path}.{key}")
                    };
                    self.collect(child, name, format!("{pointer}/{key}"), claim, rows);
                }
            }
            Value::Array(values)
                if matches!(
                    path.as_str(),
                    "height_m" | "spread_m" | "observations" | "water_response.dry"
                ) =>
            {
                for (i, child) in values.iter().enumerate() {
                    self.collect(
                        child,
                        format!("{path}[{i}]"),
                        format!("{pointer}/{i}"),
                        claim,
                        rows,
                    );
                }
            }
            _ => rows.push(Field {
                path,
                pointer,
                value,
                claim: if value.is_null() { None } else { claim },
            }),
        }
    }

    pub fn citation(&self, claim: &Value) -> &str {
        claim["source"]
            .as_str()
            .and_then(|id| self.sources["references"][id].as_str())
            .unwrap_or_default()
    }
}
