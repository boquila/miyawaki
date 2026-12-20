//! Native maintenance commands. The app itself has no dependency on these tools.
mod audit;
mod capture;
mod notices;
mod package;

use anyhow::{Result, bail};
use std::path::{Path, PathBuf};

const APP: &str = if cfg!(windows) {
    "miyawaki.exe"
} else {
    "miyawaki"
};

fn binary() -> Result<PathBuf> {
    let exe = std::env::current_exe()?;
    // Cargo puts examples in the profile's examples/ directory.
    let binary = exe.parent().unwrap().parent().unwrap().join(APP);
    if !binary.is_file() {
        bail!("Build the editor first with cargo build --locked --release");
    }
    Ok(binary)
}

fn main() -> Result<()> {
    std::env::set_current_dir(env!("CARGO_MANIFEST_DIR"))?;
    let args: Vec<_> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("capture") => capture::run(&binary()?, &args[1..]),
        Some("package") if args.len() == 2 => package::run(&binary()?, Path::new(&args[1])),
        Some("audit") => audit::run(&args[1..]),
        _ => bail!(
            "Usage: cargo xtask capture [--gallery | --previews]\n       cargo xtask package ARCHIVE\n       cargo xtask audit [--plants DIR] [--csv PATH] [--observations PATH] [--rasgos PATH] [--kit PATH]"
        ),
    }
}
