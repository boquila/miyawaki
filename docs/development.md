# Development

The native editor uses Rust, eframe, egui and desktop OpenGL 3.3. See the [module map](guide.md#source-layout) and the [catalog guide](plants.md). The Rust lockfile is tracked. The Rust maintenance commands live in `xtask/` and use development dependencies. The release executable embeds the catalog, scenarios and shaders.

## Local checks

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked --all-targets
cargo build --locked --release
cargo xtask capture
```

The tests cover plant dimensions and seasonal geometry, patch generation and CSV export at 600,000 positions, persistence, picking and editor interactions. The capture command launches the native binary, checks for distinct PNGs from 23 views and saves them under `target/smoke/`. Inspect the screenshots for rendering or layout problems. On a headless Linux machine install Mesa, Xvfb and xauth as listed in `.github/actions/setup/action.yml`.

## Check growth and performance

Run `cargo test --release --locked --lib growth_plates -- --ignored --nocapture` to write contact sheets for every plant group under `target/`. Each row shows the same seed at years 0, 2, 6, 10 and year 10 in winter. The test log names the species in order. Compare shape and branching in these individually framed portraits. Use **Fixed scale** in the app to check relative size.

The [performance notes](performance.md) explain the scene builder and the separate CPU benchmark.

## Refresh the gallery

```sh
cargo build --locked --release
cargo xtask capture --previews
cargo build --locked --release
cargo xtask capture --gallery
```

The first capture writes ten clean 480 × 360 images into `assets/scenarios/`. The second build embeds those cards in the scenario picker. The gallery uses the compiled catalog so rebuild after editing the JSON. Review changes under `assets/screenshots/` before committing. For a single specimen use the [capture variables](guide.md#source-layout) with a view such as `plant:litre`.

## Wide captures

For a 16∶9 still, run the following in a fresh PowerShell window after building the release executable.

```powershell
$env:MIYAWAKI_VIEW = "walk:tineo"
$env:MIYAWAKI_CLEAN = "1"
$env:MIYAWAKI_SIZE = "4k"
$env:MIYAWAKI_CAPTURE = "$PWD\target\boardwalk.png"
& .\target\release\miyawaki.exe | Out-Null
Remove-Item Env:MIYAWAKI_VIEW, Env:MIYAWAKI_CLEAN, Env:MIYAWAKI_SIZE, Env:MIYAWAKI_CAPTURE
```

`MIYAWAKI_SIZE` requests a window of 1920 × 1080 (`1080p`), 2560 × 1440 (`1440p`) or 3840 × 2160 (`4k`) logical points, even when the monitor is smaller. Display scaling and the window manager can affect the final pixel dimensions. Only scripted captures and profiles use this option. They skip first-launch graphics setup and ignore personal preferences. Use `MIYAWAKI_GRAPHICS` with `minimum`, `low`, `laptop`, `balanced` or `detail` to test a specific preset. `MIYAWAKI_COMPACT` takes precedence. Captures without the interface use the entire window. Ordinary profiles print the park viewport inside the editor.

To compare real-time presets, leave `MIYAWAKI_CLEAN` unset and use `MIYAWAKI_HIDE_CONTROLS=1` with a Walk capture. This gives the same view as pressing H. The [comparison](https://github.com/boquila/miyawaki/tree/main/assets/demos#graphics-presets) uses `walk:tineo`, `walk:quisco` and `walk:chanar` at `1080p`. A clean export always draws the full-detail park.

## Release workflow

Pull requests to main, manual runs and published GitHub releases all exercise the same [workflow](https://github.com/boquila/miyawaki/blob/main/.github/workflows/release.yml). It uses Rust 1.99.1 on Windows x86-64, Ubuntu 24.04 x86-64 and macOS 15 Apple Silicon. Linux packages for OpenGL, X11, Wayland and headless rendering are listed in the [setup action](https://github.com/boquila/miyawaki/blob/main/.github/actions/setup/action.yml).

Each runner checks formatting and lints, runs the release tests and compiles the native binary with fat LTO and one codegen unit. Packaging extracts the archive into a temporary directory, checks its contents, version and catalog, then renders the smoke views and plant reviewer outside the checkout. The workflow saves the screenshots and verified archives as artifacts.

Scripted captures let the interface settle and draw the park only on the frame that Glow reads back. Hosted macOS runners rasterize OpenGL in software. They check all 24 views with `MIYAWAKI_COMPACT=1` at 980 × 650 logical points using a single live sample. The initial park and five clean walks exercise Detail lighting, reflections and focus. The Graphics panel exercises Low with a reduced-resolution park and native text. The remaining views request Laptop mode, including walks along the Arrayanes boardwalk and lagoon. Regular clean captures and in-app PNG exports retain the four subpixel samples.

To reproduce the release on Linux or macOS, use the commands below. On Apple Silicon use `target/miyawaki-macos-arm64.tar.gz` for the output.

```sh
CARGO_PROFILE_RELEASE_LTO=fat CARGO_PROFILE_RELEASE_CODEGEN_UNITS=1 cargo build --locked --release
cargo xtask package target/miyawaki-linux-x86_64.tar.gz
```

On Windows use PowerShell.

```powershell
$env:CARGO_PROFILE_RELEASE_LTO = "fat"
$env:CARGO_PROFILE_RELEASE_CODEGEN_UNITS = "1"
cargo build --locked --release
Remove-Item Env:CARGO_PROFILE_RELEASE_LTO, Env:CARGO_PROFILE_RELEASE_CODEGEN_UNITS
cargo xtask package target/miyawaki-windows-x86_64.zip
```

Before publishing, check the version in `Cargo.toml`, review the three artifacts and tag the tested commit. Publishing the GitHub Release for that tag triggers the upload after all three builds pass. Rerunning the upload replaces assets with matching names. Pushing a tag alone does not publish binaries. The builds use the host graphics driver and have no publisher signature or notarization.
