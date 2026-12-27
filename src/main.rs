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
            "Miyawaki {}\n{}\n\nUsage: miyawaki [--check-plant DIR | --check-catalog DIR | --check-walk [minimum|low|laptop|balanced|detail] | --version | --help]\nRun without arguments to open the editor.",
            env!("CARGO_PKG_VERSION"),
            env!("CARGO_PKG_DESCRIPTION")
        );
    } else if flag == "--check-walk" {
        let mode = args.next().unwrap_or_else(|| "laptop".into());
        let Some(mode @ ("minimum" | "low" | "laptop" | "balanced" | "detail")) = mode.to_str()
        else {
            eprintln!(
                "Choose a preset for --check-walk (minimum, low, laptop, balanced or detail)"
            );
            std::process::exit(2);
        };
        if let Err(e) = check_walk(mode) {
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

fn check_walk(mode: &str) -> std::io::Result<()> {
    use std::{env, fs, io, process::Command};
    let path = tempfile::Builder::new()
        .prefix("miyawaki-walk-")
        .tempdir()?
        .keep()
        .join("walk.csv");
    println!(
        "Leave the window visible during the {mode} walk. Results in {}",
        path.display()
    );
    let status = Command::new(env::current_exe()?)
        .env_remove("MIYAWAKI_CAPTURE")
        .env_remove("MIYAWAKI_YAW")
        .env_remove("MIYAWAKI_LIGHT")
        .env_remove("MIYAWAKI_SEASON")
        .env("MIYAWAKI_PROFILE", &path)
        .env("MIYAWAKI_VIEW", "walk:arrayanes")
        .env("MIYAWAKI_GRAPHICS", mode)
        .env("MIYAWAKI_TRAVERSE", "quick")
        .env("MIYAWAKI_COMPACT", "1")
        .env("MIYAWAKI_SYNC_GL", "1")
        .env("MIYAWAKI_GPU_TIMER", "1")
        .status()?;
    let data = fs::read_to_string(path)?;
    let mut draws = [Vec::new(), Vec::new()];
    let mut gpu = [Vec::new(), Vec::new()];
    for row in data.lines().skip(1) {
        let fields: Vec<_> = row.split(',').collect();
        let [_, _, _, ms, _, _, changed, _, error, timer] = fields.as_slice() else {
            return Err(io::Error::other("Invalid walk result"));
        };
        if *error != "0" {
            return Err(io::Error::other(format!("OpenGL error {error}")));
        }
        let ms = ms.parse::<f64>().map_err(io::Error::other)?;
        if !matches!(*changed, "0" | "1") || !ms.is_finite() || ms <= 0. {
            return Err(io::Error::other("Invalid draw sample"));
        }
        let group = usize::from(*changed == "1");
        draws[group].push(ms);
        if !timer.is_empty() {
            let elapsed = timer.parse::<f64>().map_err(io::Error::other)?;
            if elapsed > 0. && elapsed.is_finite() {
                gpu[group].push(elapsed);
            }
        }
    }
    let frames = draws[0].len() + draws[1].len();
    if !status.success() || frames != 100 || draws.iter().any(Vec::is_empty) {
        return Err(io::Error::other(format!(
            "Incomplete walk ({frames}/100 frames, {} scenery updates)",
            draws[1].len()
        )));
    }
    println!("100 frames, no OpenGL errors. Park draw times exclude UI and presentation.");
    for (i, label) in ["Reused scenery", "Updated scenery"]
        .into_iter()
        .enumerate()
    {
        let samples = &mut draws[i];
        if let Some([median, p95, peak]) = draw_times(samples) {
            println!(
                "{label} ({} frames)  median {median:.2} ms, p95 {p95:.2} ms, slowest {peak:.2} ms",
                samples.len()
            );
            if let Some([median, p95, _]) = draw_times(&mut gpu[i]) {
                println!(
                    "  GL timer ({} frames)  median {median:.2} ms, p95 {p95:.2} ms",
                    gpu[i].len()
                );
            }
        }
    }
    Ok(())
}

// Keep stalls in the report. One busy frame on a shared machine can dominate
// the maximum, so also show the typical draw and the nearest-rank 95th percentile.
fn draw_times(samples: &mut [f64]) -> Option<[f64; 3]> {
    let n = samples.len();
    if n == 0 {
        return None;
    }
    samples.sort_unstable_by(f64::total_cmp);
    let median = samples[(n - 1) / 2].midpoint(samples[n / 2]);
    Some([median, samples[(95 * n).div_ceil(100) - 1], samples[n - 1]])
}

#[test]
fn walk_timing_keeps_isolated_stalls_out_of_the_median() {
    assert_eq!(draw_times(&mut []), None);
    assert_eq!(draw_times(&mut [3., 200., 2.]), Some([3., 200., 200.]));
    let mut draws = [1.; 20];
    draws[0] = 220.;
    draws[12] = 4.;
    assert_eq!(draw_times(&mut draws), Some([1., 4., 220.]));
    assert_eq!(draw_times(&mut [1., 2.]), Some([1.5, 2., 2.]));
}
