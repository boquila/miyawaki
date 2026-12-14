# Development

The native editor uses Rust, eframe, egui and desktop OpenGL 3.3. See the [module map](guide.md#source-layout) and the [catalog guide](plants.md). The Rust lockfile is tracked. Screen captures and packaging use the Python 3.13 standard library.

## Local checks

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --locked
python scripts/capture.py
```

The tests cover plant dimensions and seasonal geometry, patch generation and CSV export at 600,000 positions, persistence, picking and editor interactions. The capture script launches the native binary, checks for distinct PNGs from 16 views and saves them under `target/smoke/`. Inspect the screenshots for rendering or layout problems. On a headless Linux machine install Mesa, Xvfb and xauth as listed in `.github/actions/setup/action.yml`.

## Check growth and performance

Run `cargo test --release --locked --lib growth_plates -- --ignored --nocapture` to write seven tree, four shrub and four herb contact sheets under `target/`. Each row shows the same seed at years 0, 2, 6, 10 and year 10 in winter. The test log names the species in order. Compare shape and branching in these individually framed portraits. Use **Fixed scale** in the app to check relative size.

The [performance notes](performance.md) explain the scene builder and the separate CPU benchmark.

## Refresh the gallery

```sh
cargo build --locked --release
python scripts/capture.py --previews
cargo build --locked --release
python scripts/capture.py --gallery
```

The first capture writes seven clean 480 × 360 images into `assets/scenarios/`. The second build embeds those cards in the scenario picker. The gallery uses the compiled catalog so rebuild after editing the JSON. Review changes under `assets/screenshots/` before committing. For a single specimen use the [capture variables](guide.md#source-layout) with a view such as `plant:litre`.

## Workflows

The three platform checks and the Release workflow use Rust 1.99.1. **Automatic jobs are off by default.** Each workflow supports manual dispatch on GitHub. To enable automatic builds, set the repository Actions variable `MIYAWAKI_CI` to `true`. PRs targeting main then run the checks on Windows, Linux and macOS. Published releases build native archives for Windows x86-64, Linux x86-64 and Apple Silicon.

The release job runs tests in release mode, builds the executable, includes the editable data and documentation, extracts the archive into a temporary directory and runs the same GUI checks there. A manual run stores workflow artifacts only. A published release receives all three archives after the full matrix succeeds.

To reproduce the Windows archive after building in release mode, run

```sh
python scripts/package.py target/release/miyawaki.exe target/Miyawaki-Windows.zip
```

On Linux and macOS use `target/release/miyawaki` and an output path ending in `.tar.gz`. The bundles are unsigned and use the host desktop libraries and graphics driver.
