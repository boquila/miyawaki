<div align="center">

<picture>
  <img alt="Miyawaki" src="assets/miyawaki-logo.svg" width="46%">
</picture>

Design a park with native Chilean plants and walk through its first 20 years in 3D.

<h3>

[Walkthrough](https://github.com/boquila/miyawaki/raw/refs/heads/main/assets/demos/Miyawaki-walk.mp4) | [Demos](https://github.com/boquila/miyawaki/tree/main/assets/demos) | [Guide](docs/guide.md) | [Build](#build-from-source) | [Releases](https://github.com/boquila/miyawaki/releases)

</h3>

<a href="https://github.com/boquila/miyawaki/raw/refs/heads/main/assets/demos/Miyawaki-walk.mp4">
  <picture>
    <source media="(prefers-reduced-motion: reduce)" srcset="assets/screenshots/tineo-walk.png">
    <img width="100%" src="assets/demos/gardens.webp" alt="Walk through the ferns of Sendero del Tineo, the cacti of Mirador del Quisco and the riverside at Oasis del Chañar">
  </picture>
</a>

[30-second film · 1080p60](https://github.com/boquila/miyawaki/raw/refs/heads/main/assets/demos/Miyawaki-walk.mp4) · [Before and after](https://github.com/boquila/miyawaki/tree/main/assets/demos#compare-the-renderers) · [Flora of Chile](https://github.com/boquila/miyawaki/tree/main/assets/demos#flora-of-chile) · [4K gallery](https://github.com/boquila/miyawaki/tree/main/assets/demos#4k-gallery)

</div>

## Features

- Place plants and benches, or [draw planting patches](docs/patches.md) with reusable species mixes.
- Open the [park editor](assets/screenshots/park.png), explore [ten scenarios](assets/screenshots/gallery.png) and reshape [paths and ponds](assets/screenshots/paths.png).
- [Walk the park](assets/screenshots/walk.png) in morning light, daylight or golden hour. Watch the wind in the grass and the canopy reflected in the water.
- Preview [estimated growth](docs/architecture.md) through year 20 and compare [soil and irrigation scenarios](docs/establishment.md).
- Check [dimensions and human scale](docs/guide.md#measure-the-park) across all four Chilean seasons.
- Find [150 Chilean plants](docs/native-flora.md) by habitat, name or trait. [Compare species](assets/screenshots/compare.png) side by side. Inspect [fern fronds](assets/screenshots/ampe.png), [cactus spines](assets/screenshots/quisco-study.png), flowers and fruit.
- Save layouts as JSON and export images, quantities and planting coordinates.

## Installation

[Build from source](#build-from-source) to try the latest changes. For a published version, choose your platform's archive from [GitHub Releases](https://github.com/boquila/miyawaki/releases). Extract the entire folder and keep `data` beside the executable. Miyawaki works offline and needs desktop OpenGL 3.3.

| Platform | Archive | Launch |
| --- | --- | --- |
| Windows x86-64 | `miyawaki-windows-x86_64.zip` | Open `miyawaki.exe` |
| Linux x86-64 | `miyawaki-linux-x86_64.tar.gz` | Run `./miyawaki` |
| macOS Apple Silicon | `miyawaki-macos-arm64.tar.gz` | Run `./miyawaki` |

On first launch, **Auto** times a short sample walk on this computer and chooses a preset targeting up to 60 fps. Press **F8** to open [Graphics](docs/guide.md#graphics), choose **Low** or **Minimum** on a slower laptop, or adjust individual effects. [Compare all five presets in three parks](https://github.com/boquila/miyawaki/tree/main/assets/demos#graphics-presets).

The first park opens in spring of year six. Drag to orbit, scroll to zoom, then choose **Walk** and use WASD to explore. For the boardwalk above, choose **Scenarios → Sendero del Tineo → Walk**. Press **H** to hide or restore the controls and **L** to cycle the light. Scroll to zoom, then point at a plant and press **F** for a [focused close-up](assets/screenshots/tineo-focus.png) in Detail mode. The [growth curves](docs/growth-research.md) are estimates for planning.

## Build from source

Install [Rust](https://rustup.rs/) and run this from the repository root.

```sh
cargo run --release --locked
```

See [development](docs/development.md) for Linux setup, tests and packaging. To contribute a plant correction, open **Park settings → Catalog data → Review a plant** and follow the [editing and evidence guide](docs/plants.md).

## License and data

Miyawaki is licensed under the [GNU Affero General Public License, version 3 only](LICENSE). The [source for each release](https://github.com/boquila/miyawaki/releases) is available alongside its binaries. Release archives include dependency and font notices in `THIRD-PARTY.txt`.

Selected traits from Rasgos-CL by Alfaro et al. (2023) are used under CC BY 2.0. See the [trait mapping and attribution](docs/plants.md#rasgos-cl-trait-mapping) and the [species records](data/plants) for sources.
