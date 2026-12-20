#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

fn main() -> eframe::Result {
    let mut args = std::env::args_os().skip(1);
    let Some(flag) = args.next() else {
        let result = miyawaki::gui::Gui::run();
        if let Err(e) = &result
            && std::env::var_os("MIYAWAKI_CAPTURE").is_none()
            && std::env::var_os("MIYAWAKI_PROFILE").is_none()
        {
            rfd::MessageDialog::new()
                .set_level(rfd::MessageLevel::Error)
                .set_title("Miyawaki could not start")
                .set_description(format!("Miyawaki requires desktop OpenGL 3.3.\n\n{e}"))
                .show();
        }
        return result;
    };
    if flag == "--version" || flag == "-V" {
        println!("Miyawaki {}", env!("CARGO_PKG_VERSION"));
    } else if flag == "--help" || flag == "-h" {
        println!(
            "Miyawaki {}\n{}\n\nUsage: miyawaki [--check-plant DIR | --check-catalog DIR | --check-walk | --version | --help]\nRun without arguments to open the editor.",
            env!("CARGO_PKG_VERSION"),
            env!("CARGO_PKG_DESCRIPTION")
        );
    } else if flag == "--check-walk" {
        if let Err(e) = check_walk() {
            eprintln!("{e}");
            std::process::exit(1);
        }
    } else if flag == "--check-plant" || flag == "--check-catalog" {
        let Some(dir) = args.next() else {
            eprintln!("Specify the folder to check");
            std::process::exit(2);
        };
        let path = std::path::Path::new(&dir);
        let result = if flag == "--check-plant" {
            miyawaki::catalog::check_plant(path).map(|p| format!("{} ({})", p.name, p.id))
        } else {
            miyawaki::catalog::Catalog::from_directory(path)
                .map(|c| format!("{} plants", c.plants.len()))
        };
        match result {
            Ok(label) => println!("Valid: {label}"),
            Err(error) => {
                eprintln!("{error}");
                std::process::exit(1);
            }
        }
    } else {
        eprintln!("Unknown argument {flag:?}. Use --help for usage.");
        std::process::exit(2);
    }
    Ok(())
}

fn check_walk() -> std::io::Result<()> {
    use std::{env, fs, io, process::Command};
    let path = tempfile::Builder::new()
        .prefix("miyawaki-walk-")
        .tempdir()?
        .keep()
        .join("walk.csv");
    println!(
        "Leave the window visible during the walk. Results in {}",
        path.display()
    );
    let status = Command::new(env::current_exe()?)
        .env_remove("MIYAWAKI_CAPTURE")
        .env_remove("MIYAWAKI_YAW")
        .env("MIYAWAKI_PROFILE", &path)
        .env("MIYAWAKI_VIEW", "walk:arrayanes")
        .env("MIYAWAKI_GRAPHICS", "laptop")
        .env("MIYAWAKI_TRAVERSE", "quick")
        .env("MIYAWAKI_COMPACT", "1")
        .env("MIYAWAKI_SYNC_GL", "1")
        .status()?;
    let data = fs::read_to_string(path)?;
    let mut peaks = [0_f64; 2];
    let mut frames = 0;
    for row in data.lines().skip(1) {
        let fields: Vec<_> = row.split(',').collect();
        let [_, _, _, ms, _, _, changed, _, error] = fields.as_slice() else {
            return Err(io::Error::other("Invalid walk result"));
        };
        if *error != "0" {
            return Err(io::Error::other(format!("OpenGL error {error}")));
        }
        let peak = &mut peaks[usize::from(*changed == "1")];
        *peak = peak.max(ms.parse().map_err(io::Error::other)?);
        frames += 1;
    }
    if !status.success() || frames != 100 {
        return Err(io::Error::other(format!(
            "Incomplete walk ({frames}/100 frames)"
        )));
    }
    println!(
        "100 frames, no OpenGL errors. Slowest draw {:.2} ms without scenery updates, {:.2} ms with updates.",
        peaks[0], peaks[1]
    );
    Ok(())
}
