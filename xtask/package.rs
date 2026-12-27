//! Build a bundle in a staging directory and test a fresh extraction.
use crate::{APP, capture};
use anyhow::{Context, Result, bail, ensure};
use flate2::{Compression, read::GzDecoder, write::GzEncoder};
use std::{
    fs::{self, File},
    io,
    path::{Path, PathBuf},
    process::Command,
};
use zip::{ZipArchive, ZipWriter, write::SimpleFileOptions};

fn files(dir: &Path) -> io::Result<Vec<PathBuf>> {
    let mut paths = Vec::new();
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        if entry.file_type()?.is_file() {
            paths.push(entry.path());
        } else if entry.file_type()?.is_dir() {
            paths.extend(files(&entry.path())?);
        }
    }
    paths.sort();
    Ok(paths)
}

fn zip(root: &Path, file: File) -> Result<()> {
    let mut archive = ZipWriter::new(file);
    for path in files(root)? {
        let name = Path::new("Miyawaki").join(path.strip_prefix(root)?);
        let mode = if path == root.join(APP) { 0o755 } else { 0o644 };
        let options = SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated)
            .unix_permissions(mode);
        archive.start_file_from_path(name, options)?;
        io::copy(&mut File::open(path)?, &mut archive)?;
    }
    archive.finish()?.sync_all()?;
    Ok(())
}

pub fn plants(dir: &Path) -> Result<Vec<PathBuf>> {
    let mut folders = Vec::new();
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        if entry.file_type()?.is_dir() && !entry.file_name().to_string_lossy().starts_with('.') {
            folders.push(entry.path());
        }
    }
    folders.sort();
    ensure!(!folders.is_empty(), "No plants in {}", dir.display());
    Ok(folders)
}

fn stage(root: &Path, binary: &Path, plants: &Path) -> Result<()> {
    fs::copy(binary, root.join(APP))?;
    fs::copy("LICENSE", root.join("LICENSE"))?;
    crate::notices::write(root)?;
    fs::create_dir_all(root.join("docs"))?;
    for entry in fs::read_dir("docs")? {
        let path = entry?.path();
        if path.extension().is_some_and(|ext| ext == "md") {
            fs::copy(&path, root.join(&path))?;
        }
    }
    for folder in self::plants(plants)? {
        let dest = root.join("data/plants").join(folder.file_name().unwrap());
        fs::create_dir_all(&dest)?;
        for file in miyawaki::catalog::review::FILES {
            fs::copy(folder.join(file), dest.join(file))?;
        }
    }
    fs::copy(
        "data/establishment.json",
        root.join("data/establishment.json"),
    )?;
    Ok(())
}

pub fn kit(output: &Path, plants: &Path, report: &[u8]) -> Result<()> {
    let temp = tempfile::tempdir()?;
    let root = temp.path();
    stage(root, &crate::binary()?, plants)?;
    fs::write(root.join("Plant-audit.csv"), report)?;
    fs::write(
        root.join("Start here.txt"),
        "Miyawaki plant review\n\nExtract the archive. Open Miyawaki and choose Park settings > Catalog data > Review a plant.\nUse Plant-audit.csv to find fields to review. Return the three JSON files together.\nSee docs/plants.md for instructions and Rasgos-CL attribution.\n",
    )?;
    zip(root, File::create(output)?)
}

pub fn run(binary: &Path, output: &Path) -> Result<()> {
    let temp = tempfile::tempdir()?;
    let root = temp.path().join("stage");
    fs::create_dir(&root)?;
    stage(&root, binary, Path::new("data/plants"))?;
    for name in [
        "README.md",
        "assets/miyawaki-logo.svg",
        "assets/demos/gardens.webp",
        "data/templates.json",
        "data/reserva-central.json",
        "data/quillay-grove.json",
    ] {
        let dest = root.join(name);
        fs::create_dir_all(dest.parent().unwrap())?;
        fs::copy(name, dest)?;
    }
    for (folder, ext) in [("data/scenarios", "json"), ("assets/screenshots", "png")] {
        fs::create_dir_all(root.join(folder))?;
        for entry in fs::read_dir(folder)? {
            let path = entry?.path();
            if path.extension().is_some_and(|s| s == ext) {
                fs::copy(&path, root.join(&path))?;
            }
        }
    }

    let dir = output.parent().context("Expected archive path")?;
    fs::create_dir_all(dir)?;
    let archive = tempfile::NamedTempFile::new_in(dir)?.into_temp_path();
    let file = File::create(&archive)?;
    if output.extension().is_some_and(|e| e == "zip") {
        zip(&root, file)?;
        ZipArchive::new(File::open(&archive)?)?.extract(temp.path())?;
    } else if output.to_string_lossy().ends_with(".tar.gz") {
        let mut tar = tar::Builder::new(GzEncoder::new(file, Compression::default()));
        tar.append_dir_all("Miyawaki", &root)?;
        tar.into_inner()?.finish()?.sync_all()?;
        tar::Archive::new(GzDecoder::new(File::open(&archive)?)).unpack(temp.path())?;
    } else {
        bail!("Expected .zip or .tar.gz");
    }

    let bundle = temp.path().join("Miyawaki");
    for path in files(&root)? {
        let name = path.strip_prefix(&root)?;
        ensure!(
            fs::read(&path)? == fs::read(bundle.join(name))?,
            "Archive mismatch for {}",
            name.display()
        );
    }
    let exe = bundle.join(APP);
    let version = Command::new(&exe)
        .arg("--version")
        .current_dir(&bundle)
        .output()?;
    ensure!(
        version.status.success()
            && String::from_utf8(version.stdout)?.trim()
                == concat!("Miyawaki ", env!("CARGO_PKG_VERSION")),
        "Wrong executable version"
    );
    let status = Command::new(&exe)
        .args(["--check-catalog", "data/plants"])
        .current_dir(&bundle)
        .status()?;
    ensure!(status.success(), "Packaged catalog failed validation");
    capture::smoke(&exe)?;
    archive.persist(output)?;
    println!("Verified {}", output.display());
    Ok(())
}
