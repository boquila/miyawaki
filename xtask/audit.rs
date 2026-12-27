//! Export documented traits and compare against the pinned Rasgos-CL table.
use crate::package;
use anyhow::{Context, Result, bail, ensure};
use miyawaki::catalog::review::Record;
use serde::Deserialize;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, fs, path::Path};

const SHA256: &str = "9f4599cca1f91166aeed470dad4182dfa605604310c8cf84e63450226246351e";
const TRAITS: [(&str, &str); 5] = [
    ("rasgos_max_height_m", "Max_plant_height"),
    ("rasgos_leaf", "Leaf_organization_1"),
    ("rasgos_leaf_habit", "Leaf_habit"),
    ("rasgos_fruit", "Fruit_type_2"),
    ("rasgos_pollination", "Pollination_syndrome_2"),
];

#[derive(Deserialize)]
struct Aggregate {
    accepted_species: String,
    #[serde(rename = "traitName")]
    name: String,
    #[serde(rename = "traitValue")]
    value: String,
    #[serde(rename = "traitUnit")]
    unit: String,
    agreement: String,
    obs: String,
}

type Table = BTreeMap<String, BTreeMap<String, Aggregate>>;

fn reference(path: &str) -> Result<Table> {
    let bytes = fs::read(path)?;
    ensure!(
        format!("{:x}", Sha256::digest(&bytes)) == SHA256,
        "Expected the exact Rasgos-CL CSV linked in docs/plant-audit.md"
    );
    let mut table = Table::new();
    for row in csv::Reader::from_reader(bytes.as_slice()).deserialize::<Aggregate>() {
        let row = row?;
        if TRAITS.iter().any(|(_, name)| *name == row.name) {
            let entries = table.entry(row.accepted_species.clone()).or_default();
            ensure!(
                entries.insert(row.name.clone(), row).is_none(),
                "Duplicate Rasgos-CL aggregate"
            );
        }
    }
    Ok(table)
}

fn check(plant: &Value, table: &Table) -> Result<()> {
    let name = text(&plant["scientific"]);
    for (field, key) in TRAITS {
        let matches = match table.get(name).and_then(|r| r.get(key)) {
            None => plant[field].is_null(),
            Some(row) if field == "rasgos_max_height_m" => {
                row.unit == "m" && plant[field].as_f64() == Some(row.value.parse()?)
            }
            Some(row) => plant[field] == row.value,
        };
        ensure!(matches, "{name} {field} disagrees with Rasgos-CL");
    }
    Ok(())
}

fn text(v: &Value) -> &str {
    v.as_str().unwrap_or_default()
}

fn cell(v: &Value) -> String {
    match v {
        Value::Null => String::new(),
        Value::String(s) => s.clone(),
        Value::Bool(true) => "True".into(),
        Value::Bool(false) => "False".into(),
        _ => v.to_string(),
    }
}

fn safe(s: &str) -> String {
    if s.trim_start().starts_with(['=', '+', '-', '@']) {
        format!("'{s}")
    } else {
        s.to_owned()
    }
}

fn sheet(header: &str) -> Result<csv::Writer<Vec<u8>>> {
    let mut writer = csv::Writer::from_writer(vec![0xef, 0xbb, 0xbf]);
    writer.write_record(header.split(','))?;
    Ok(writer)
}

fn observations(record: &Record, writer: &mut csv::Writer<Vec<u8>>) -> Result<()> {
    let growth = &record.growth;
    let fields = record.fields(true);
    for (i, obs) in growth["observations"]
        .as_array()
        .into_iter()
        .flatten()
        .enumerate()
    {
        let claim = |key: &str| {
            let path = format!("observations[{i}].{key}");
            fields
                .iter()
                .find(|f| f.path == path)
                .and_then(|f| f.claim)
                .unwrap_or(&Value::Null)
        };
        let height = claim("height_m");
        let survival = claim("survival_pct");
        let year = obs["year"].as_u64().context("Missing observation year")? as usize;
        let design = &growth["height_m"][year];
        let delta = design
            .as_f64()
            .zip(obs["height_m"].as_f64())
            .map(|(d, h)| (((d - h) * 1e5).round() / 1e5).to_string())
            .unwrap_or_default();
        writer.write_record([
            safe(text(&record.traits["id"])),
            safe(text(&record.traits["name"])),
            year.to_string(),
            cell(obs.get("comparison_only").unwrap_or(&Value::Bool(false))),
            cell(&obs["height_m"]),
            cell(design),
            delta,
            cell(&obs["collar_mm"]),
            cell(&obs["survival_pct"]),
            height["basis"].as_str().unwrap_or("unreviewed").to_owned(),
            safe(text(&height["notes"])),
            safe(record.citation(height)),
            safe(record.citation(claim("collar_mm"))),
            safe(record.citation(survival)),
            safe(text(&survival["notes"])),
        ])?;
    }
    Ok(())
}

fn reports(plants: &Path, table: Option<&Table>) -> Result<(Vec<u8>, Vec<u8>)> {
    let mut audit = sheet(
        "id,name,scientific,group,field,value,basis,citation,notes,reviewer,Rasgos_trait,obs,agreement,review_flag",
    )?;
    let mut trials = sheet(
        "id,name,year,comparison_only,field_m,design_m,design_minus_field_m,collar_mm,survival_pct,height_basis,height_notes,height_source,collar_source,survival_source,survival_notes",
    )?;
    let folders = package::plants(plants)?;
    let mut counts = BTreeMap::<String, usize>::new();
    let (mut verified, mut low) = (0, 0);
    for folder in &folders {
        let record = Record::read(folder)
            .map_err(anyhow::Error::msg)
            .with_context(|| folder.display().to_string())?;
        let plant = &record.traits;
        if let Some(t) = table {
            check(plant, t)?;
        }
        observations(&record, &mut trials)?;
        let name = text(&plant["scientific"]);
        for row in record.fields(false).into_iter().chain(record.fields(true)) {
            if row.value.is_null()
                || matches!(row.path.as_str(), "growth_source" | "water_response.source")
            {
                continue;
            }
            let key = TRAITS
                .iter()
                .find(|(k, _)| *k == row.path)
                .map_or("", |(_, v)| *v);
            let reference = table.and_then(|t| t.get(name)?.get(key));
            let agreement = reference.map_or("", |r| r.agreement.as_str());
            verified += usize::from(reference.is_some());
            let flag = if !matches!(agreement, "" | "NA") && agreement.parse::<f64>()? < 0.8 {
                low += 1;
                "Low agreement"
            } else if row.claim.is_none() {
                "No field evidence"
            } else {
                ""
            };
            let claim = row.claim.unwrap_or(&Value::Null);
            let basis = claim["basis"].as_str().unwrap_or("unreviewed");
            *counts.entry(basis.into()).or_default() += 1;
            audit.write_record(
                [
                    text(&plant["id"]),
                    text(&plant["name"]),
                    name,
                    text(&plant["group"]),
                    &row.path,
                    &cell(row.value),
                    basis,
                    record.citation(claim),
                    text(&claim["notes"]),
                    text(&claim["reviewer"]),
                    key,
                    reference.map_or("", |r| r.obs.as_str()),
                    agreement,
                    flag,
                ]
                .map(safe),
            )?;
        }
    }
    println!(
        "{} plants, {} review rows\n{counts:?}",
        folders.len(),
        counts.values().sum::<usize>()
    );
    if table.is_some() {
        println!("{verified} matching Rasgos-CL values, {low} below 80% agreement");
    }
    Ok((audit.into_inner()?, trials.into_inner()?))
}

pub fn run(args: &[String]) -> Result<()> {
    let mut plants = Path::new("data/plants");
    let (mut table, mut csv, mut observations, mut kit) = (None, None, None, None);
    for pair in args.chunks(2) {
        let [flag, path] = pair else {
            bail!("Missing path for {}", pair[0]);
        };
        match flag.as_str() {
            "--plants" => plants = Path::new(path),
            "--rasgos" => table = Some(reference(path)?),
            "--csv" => csv = Some(path),
            "--observations" => observations = Some(path),
            "--kit" => kit = Some(Path::new(path)),
            _ => bail!("Unknown audit flag {flag}"),
        }
    }
    let (report, trials) = reports(plants, table.as_ref())?;
    if let Some(path) = csv {
        fs::write(path, &report)?;
    }
    if let Some(path) = observations {
        fs::write(path, trials)?;
    }
    if let Some(path) = kit {
        package::kit(path, plants, &report)?;
    }
    Ok(())
}

#[test]
fn catalog_matches_published_audit_counts() {
    let (report, trials) = reports(Path::new("data/plants"), None).unwrap();
    let records = |data: &[u8]| {
        csv::Reader::from_reader(data)
            .into_records()
            .map(Result::unwrap)
            .collect::<Vec<_>>()
    };
    let rows = records(&report);
    assert_eq!(rows.len(), 8348);
    assert_eq!(rows.iter().filter(|r| &r[6] == "unreviewed").count(), 677);
    let sites: std::collections::HashSet<_> = rows
        .iter()
        .filter(|r| &r[4] == "habitat" && !r[7].is_empty())
        .map(|r| &r[0])
        .collect();
    assert_eq!(sites.len(), 150);
    let obs = records(&trials);
    assert_eq!(obs.len(), 40);
    assert_eq!(
        obs.iter()
            .map(|r| &r[0])
            .collect::<std::collections::HashSet<_>>()
            .len(),
        22
    );
    assert_eq!(obs.iter().filter(|r| &r[3] == "True").count(), 9);
    assert_eq!(safe("  =1"), "'  =1");
}
