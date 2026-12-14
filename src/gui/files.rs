//! Write each user file alongside its destination, then publish the complete file.
//! Encoding errors and late flush failures must leave the previous design intact.
use std::{
    fs::File,
    io::{self, BufWriter, Write},
    path::Path,
};

pub(super) fn write_atomic(
    path: &Path,
    encode: impl FnOnce(&mut BufWriter<File>) -> io::Result<()>,
) -> io::Result<()> {
    let dir = path.parent().unwrap_or_else(|| Path::new("."));
    let (file, temporary) = tempfile::NamedTempFile::new_in(dir)?.into_parts();
    let mut writer = BufWriter::new(file);
    encode(&mut writer)?;
    writer.flush()?;
    writer.get_ref().sync_all()?;
    drop(writer);
    temporary.persist(path).map_err(|e| e.error)
}

pub(super) fn write_bytes(path: &Path, data: &[u8]) -> io::Result<()> {
    write_atomic(path, |out| out.write_all(data))
}

// The name inside a design can contain characters that file dialogs interpret
// as separators, drive names or wildcards. Keep the actual design name intact.
pub(super) fn file_stem(name: &str) -> String {
    let mut stem = name
        .trim()
        .replace(|c: char| c.is_control() || r#"<>:"/\|?*"#.contains(c), "_");
    if let Some((i, _)) = stem.char_indices().find(|(i, _)| *i >= 160) {
        stem.truncate(i);
    }
    let stem = stem.trim_matches(['.', ' ']);
    let first = stem
        .split('.')
        .next()
        .unwrap_or("")
        .trim()
        .to_ascii_uppercase();
    if stem.is_empty() {
        "Park".into()
    } else if matches!(first.as_str(), "CON" | "NUL" | "PRN" | "AUX")
        || (first.len() == 4
            && (first.starts_with("COM") || first.starts_with("LPT"))
            && first.as_bytes()[3].is_ascii_digit())
    {
        format!("_{stem}")
    } else {
        stem.into()
    }
}

#[test]
fn file_dialog_names_are_portable() {
    assert_eq!(file_stem("  Parque: A/B?  "), "Parque_ A_B_");
    assert_eq!(file_stem("..."), "Park");
    assert_eq!(file_stem("con.txt"), "_con.txt");
    assert_eq!(file_stem("Ñuble"), "Ñuble");
}

#[test]
fn failed_write_leaves_previous_design_and_no_temp_files() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("park.json");
    write_bytes(&path, b"saved").unwrap();
    let result = write_atomic(&path, |out| {
        out.write_all(b"partial")?;
        Err(io::Error::other("write interrupted"))
    });
    assert!(result.is_err());
    assert_eq!(std::fs::read(&path).unwrap(), b"saved");
    assert_eq!(folder.path().read_dir().unwrap().count(), 1);
    write_bytes(&path, b"complete").unwrap();
    assert_eq!(std::fs::read(&path).unwrap(), b"complete");
}
