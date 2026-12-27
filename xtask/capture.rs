use anyhow::{Context, Result, bail, ensure};
use sha2::{Digest, Sha256};
use std::{
    collections::HashSet,
    fs,
    path::Path,
    process::Command,
    thread,
    time::{Duration, Instant},
};

const SMOKE: &[&str] = &[
    "park",
    "quisco-walk",
    "winter-walk",
    "arrayanes-walk",
    "arrayan",
    "site",
    "care",
    "dimensions",
    "people",
    "gallery",
    "water",
    "method",
    "new",
    "graphics",
    "swap",
    "plan",
    "paths",
    "help",
    "neighbors",
    "waterfront",
    "tineo-walk",
    "tineo-focus",
    "chanar-walk",
];
const EXTRA: &[&str] = &[
    "placing",
    "inspect",
    "lagoon",
    "tineo",
    "quisco",
    "chanar",
    "pocket",
    "soil",
    "costs",
    "evidence",
    "arrayanes",
    "lakeshore",
    "plaza",
    "walk",
    "compare",
    "study",
    "ampe",
    "quisco-study",
    "flowers",
    "espino",
    "quillay",
    "framework",
    "seedling",
    "palm",
    "araucaria",
    "notro",
    "espino-pods",
    "chilco",
    "coiron",
    "blue",
    "nalca",
    "litre",
    "algarrobo",
    "orchid",
    "boldo",
    "patagua",
    "dense",
    "grove",
    "spring",
    "summer",
    "autumn",
    "winter",
];
const CARDS: &[&str] = &[
    "native",
    "people",
    "lagoon",
    "plaza",
    "pocket",
    "reserve",
    "arrayanes",
    "tineo",
    "quisco",
    "chanar",
];

pub fn run(binary: &Path, args: &[String]) -> Result<()> {
    match args {
        [] => capture(binary, "target/smoke", SMOKE, false),
        [arg] if arg == "--gallery" => capture(
            binary,
            "assets/screenshots",
            &[SMOKE, EXTRA].concat(),
            false,
        ),
        [arg] if arg == "--previews" => capture(binary, "assets/scenarios", CARDS, true),
        _ => bail!("Expected --gallery, --previews or no options"),
    }
}

pub fn smoke(binary: &Path) -> Result<()> {
    capture(
        binary,
        "target/package-smoke",
        &[SMOKE, &["review"]].concat(),
        false,
    )
}

fn configure(cmd: &mut Command, name: &str, card: bool, compact: bool) {
    for (key, _) in std::env::vars_os() {
        if key.to_string_lossy().starts_with("MIYAWAKI_") {
            cmd.env_remove(key);
        }
    }
    let season = match name {
        "arrayanes" | "arrayanes-walk" | "lakeshore" | "plaza" | "arrayan" | "notro" | "chilco"
        | "autumn" => "Autumn",
        "flowers" | "araucaria" | "espino-pods" | "coiron" | "nalca" | "litre" | "algarrobo"
        | "summer" => "Summer",
        "quillay" | "boldo" | "winter-walk" | "winter" => "Winter",
        _ => "Spring",
    };
    let view = match name {
        "park" => "6",
        "waterfront" => "walk:lagoon",
        "tineo-walk" | "tineo-focus" => "walk:tineo",
        "quisco-walk" => "walk:quisco",
        "chanar-walk" => "walk:chanar",
        "tineo" | "quisco" | "chanar" if card => &format!("walk:{name}"),
        "lakeshore" | "arrayanes-walk" => "walk:arrayanes",
        "winter-walk" => "walk",
        "espino" => "spines",
        "quillay" | "framework" | "seedling" => "plant:quillay",
        "palm" => "plant:palma-chilena",
        "espino-pods" => "plant:espino",
        "blue" => "plant:azul-de-cordillera",
        "orchid" => "plant:orquidea",
        "quisco-study" => "plant:quisco",
        "spring" | "summer" | "autumn" | "winter" => "10",
        "arrayan" | "araucaria" | "notro" | "chilco" | "coiron" | "nalca" | "litre"
        | "algarrobo" | "boldo" | "patagua" | "ampe" => &format!("plant:{name}"),
        _ => name,
    };
    cmd.env("MIYAWAKI_VIEW", view)
        .env("MIYAWAKI_SEASON", season);
    if card {
        cmd.env("MIYAWAKI_THUMB", "1");
    }
    let clean =
        card || matches!(
            name,
            "winter-walk" | "tineo-walk" | "tineo-focus" | "quisco-walk" | "chanar-walk"
        ) || view == "10";
    if clean {
        cmd.env("MIYAWAKI_CLEAN", "1");
    }
    if compact {
        // Check both rendering paths on Apple's software GL driver. Keep the
        // initial view and clean walks in Detail, including the focus pass.
        let preset = if clean || name == "park" {
            "detail"
        } else {
            "laptop"
        };
        cmd.env("MIYAWAKI_COMPACT", "1")
            .env("MIYAWAKI_GRAPHICS", preset);
    }
    match name {
        "lakeshore" => {
            cmd.env("MIYAWAKI_YAW", "-1.42");
        }
        "tineo-focus" => {
            cmd.env("MIYAWAKI_YAW", "0.28")
                .env("MIYAWAKI_ZOOM", "1.46")
                .env("MIYAWAKI_FOCUS_M", "2.65");
        }
        "framework" | "seedling" => {
            cmd.env("MIYAWAKI_WOOD", "1")
                .env("MIYAWAKI_FIXED", "1")
                .env("MIYAWAKI_YEAR", if name == "seedling" { "3" } else { "10" });
        }
        "palm" => {
            cmd.env("MIYAWAKI_YEAR", "4");
        }
        "notro" => {
            cmd.env("MIYAWAKI_YEAR", "12");
        }
        "quisco-study" => {
            cmd.env("MIYAWAKI_YEAR", "14");
        }
        _ => {}
    }
}

/// The near right corner of the Quisco walk is bare soil. A clipped
/// triangle on Apple software GL used to lose its entire texture and
/// shadows here, even though the full image passed the nonblank check.
fn has_soil_detail(png: &image::DynamicImage) -> bool {
    use image::GenericImageView;
    let (w, h) = png.dimensions();
    let mut edges = 0;
    let mut pairs = 0;
    for y in h * 82 / 100..h * 96 / 100 {
        for x in w * 88 / 100..w * 97 / 100 {
            let a = png.get_pixel(x, y)[1];
            let b = png.get_pixel(x + 1, y)[1];
            // Ignore display dithering. Textured soil usually clears this
            // threshold in over half of the horizontally adjacent pairs.
            edges += u32::from(a.abs_diff(b) >= 4);
            pairs += 1;
        }
    }
    edges * 20 > pairs
}

fn capture(binary: &Path, output: &str, views: &[&str], card: bool) -> Result<()> {
    let compact = cfg!(target_os = "macos")
        && std::env::var_os("GITHUB_ACTIONS").is_some()
        && Path::new(output).starts_with("target");
    // The slowest software-rendered walks take nearly five minutes. Keep
    // the whole job under its existing hour limit on hosted hardware.
    let timeout = Duration::from_secs(if compact { 420 } else { 300 });
    let headless = cfg!(target_os = "linux")
        && ["DISPLAY", "WAYLAND_DISPLAY"]
            .iter()
            .all(|var| std::env::var_os(var).is_none_or(|v| v.is_empty()));
    fs::create_dir_all(output)?;
    let mut seen = HashSet::new();
    for &name in views {
        let work = tempfile::tempdir()?;
        let path = work.path().join("capture.png");
        let mut cmd = if headless {
            let mut cmd = Command::new("xvfb-run");
            cmd.args(["-a", "-s", "-screen 0 1600x1000x24"]).arg(binary);
            cmd
        } else {
            Command::new(binary)
        };
        configure(&mut cmd, name, card, compact);
        // Exercise the scaled, single-sample color path in each package.
        if name == "graphics" && Path::new(output).starts_with("target") {
            cmd.env("MIYAWAKI_GRAPHICS", "low");
        }
        let mut child = cmd
            .current_dir(work.path())
            .env("MIYAWAKI_CAPTURE", &path)
            .spawn()?;
        let start = Instant::now();
        loop {
            if let Some(status) = child.try_wait()? {
                ensure!(status.success(), "{name} exited with {status}");
                break;
            }
            if start.elapsed() > timeout {
                let _ = child.kill();
                child.wait()?;
                bail!("{name} timed out");
            }
            thread::sleep(Duration::from_millis(50));
        }
        let bytes = fs::read(path).with_context(|| format!("No screenshot for {name}"))?;
        let png =
            image::load_from_memory(&bytes).with_context(|| format!("Invalid PNG for {name}"))?;
        let (w, h) = (png.width(), png.height());
        let size_ok = if card {
            (w, h) == (480, 360)
        } else {
            w.min(h) >= 480
        };
        ensure!(
            size_ok && bytes.len() >= 16_384 && seen.insert(Sha256::digest(png.as_bytes())),
            "{name} produced a small, blank or duplicate frame"
        );
        fs::write(Path::new(output).join(format!("{name}.png")), bytes)?;
        if name == "quisco-walk" {
            ensure!(
                has_soil_detail(&png),
                "Quisco foreground lost its soil detail"
            );
        }
        println!("Captured {name} ({w} x {h})");
    }
    Ok(())
}

#[test]
fn soil_check_distinguishes_the_gallery_from_a_smooth_gradient() {
    let shot = image::open("assets/screenshots/quisco-walk.png").unwrap();
    assert!(has_soil_detail(&shot));
    let gradient = image::RgbImage::from_fn(980, 650, |x, y| {
        let dither = ((x + y) % 2) as u8;
        image::Rgb([193, 149 + (y / 24) as u8 + dither, 102])
    });
    assert!(!has_soil_detail(&gradient.into()));
}

#[test]
fn compact_captures_cover_both_presets_without_changing_the_gallery() {
    let preset = |view, compact| {
        let mut cmd = Command::new("miyawaki");
        configure(&mut cmd, view, false, compact);
        cmd.get_envs()
            .find(|(k, _)| *k == "MIYAWAKI_GRAPHICS")
            .and_then(|(_, v)| v.map(|v| v.to_owned()))
    };
    for view in ["park", "tineo-focus", "quisco-walk", "winter-walk"] {
        assert_eq!(preset(view, true).unwrap(), "detail");
    }
    for view in ["arrayanes-walk", "waterfront", "neighbors"] {
        assert_eq!(preset(view, true).unwrap(), "laptop");
    }
    for view in SMOKE {
        assert_eq!(preset(view, false), None);
    }
}

#[test]
fn gallery_tracks_all_documented_views() {
    let names = |dir: &str| {
        fs::read_dir(dir)
            .unwrap()
            .map(|p| {
                p.unwrap()
                    .path()
                    .file_stem()
                    .unwrap()
                    .to_string_lossy()
                    .into_owned()
            })
            .collect::<HashSet<_>>()
    };
    assert_eq!(
        names("assets/screenshots"),
        SMOKE.iter().chain(EXTRA).map(|s| s.to_string()).collect()
    );
    assert_eq!(
        names("assets/scenarios"),
        CARDS.iter().map(|s| s.to_string()).collect()
    );
}
