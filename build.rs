//! Embed the same editable folders used by F5 for standalone binaries.
use std::{env, fs, path::PathBuf};

fn main() -> std::io::Result<()> {
    println!("cargo:rerun-if-changed=data/plants");
    let mut folders = Vec::new();
    for entry in fs::read_dir("data/plants")? {
        let entry = entry?;
        let name = entry.file_name().into_string().expect("UTF-8 plant ID");
        if entry.file_type()?.is_dir() && !name.starts_with('.') {
            folders.push(name);
        }
    }
    folders.sort();
    let mut data = String::from("&[\n");
    for id in folders {
        data.push_str(&format!("({id:?}, ["));
        for file in ["traits.json", "growth.json", "sources.json"] {
            let path = format!("/data/plants/{id}/{file}");
            data.push_str(&format!(
                "include_str!(concat!(env!(\"CARGO_MANIFEST_DIR\"), {path:?})),"
            ));
        }
        data.push_str("]),\n");
    }
    data.push(']');
    fs::write(
        PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("plants.rs"),
        data,
    )
}
