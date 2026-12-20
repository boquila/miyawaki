//! Collect the license declarations and notice files shipped by the locked crates.
use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    process::Command,
};

#[derive(Deserialize)]
struct Metadata {
    packages: Vec<Package>,
}

#[derive(Deserialize)]
struct Package {
    name: String,
    version: String,
    license: Option<String>,
    repository: Option<String>,
    manifest_path: PathBuf,
    source: Option<String>,
    authors: Vec<String>,
}

pub fn write(root: &Path) -> Result<()> {
    let compiler = Command::new("rustc").arg("-vV").output()?;
    let version = String::from_utf8(compiler.stdout)?;
    let host = version
        .lines()
        .find_map(|s| s.strip_prefix("host: "))
        .context("Missing Rust host")?;
    let output = Command::new("cargo")
        .args([
            "metadata",
            "--locked",
            "--format-version=1",
            "--filter-platform",
            host,
        ])
        .output()?;
    ensure!(
        output.status.success(),
        "Cargo metadata failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let metadata: Metadata = serde_json::from_slice(&output.stdout)?;
    let mut out = fs::File::create(root.join("THIRD-PARTY.txt"))?;
    writeln!(
        out,
        "Rust dependencies for {host}, including build and development tools.\nLicense declarations and available notices from the crate distributions."
    )?;
    for package in metadata.packages.into_iter().filter(|p| p.source.is_some()) {
        let dir = package
            .manifest_path
            .parent()
            .context("Missing crate directory")?;
        writeln!(out, "\n==== {} {} ====", package.name, package.version)?;
        writeln!(
            out,
            "{}",
            package.license.as_deref().unwrap_or("See license file")
        )?;
        if let Some(repo) = package.repository {
            writeln!(out, "{repo}")?;
        }
        for author in package.authors {
            writeln!(out, "{author}")?;
        }
        let mut paths = Vec::new();
        for entry in fs::read_dir(dir)? {
            let path = entry?.path();
            let name = path
                .file_name()
                .unwrap()
                .to_string_lossy()
                .to_ascii_uppercase();
            if path.is_file()
                && ["LICENSE", "LICENCE", "COPYING", "NOTICE"]
                    .iter()
                    .any(|s| name.starts_with(s))
            {
                paths.push(path);
            }
        }
        if package.name == "epaint_default_fonts" {
            for entry in fs::read_dir(dir.join("fonts"))? {
                let path = entry?.path();
                if path.extension().is_some_and(|s| s == "txt") {
                    paths.push(path);
                }
            }
        }
        paths.sort();
        for path in paths {
            writeln!(out, "\n{}\n", path.strip_prefix(dir)?.display())?;
            out.write_all(&fs::read(path)?)?;
            writeln!(out)?;
        }
    }
    out.sync_all()?;
    Ok(())
}
