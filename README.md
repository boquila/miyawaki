<div align="center">

<picture>
  <img alt="Miyawaki" src="assets/miyawaki-logo.svg" width="46%">
</picture>

Design a park with native Chilean plants and walk through its first 20 years in 3D.

<h3>

[Download](https://github.com/boquila/miyawaki/releases) | [Guide](docs/guide.md) | [Build](#build-from-source)

</h3>

</div>

![Park editor at year six in spring](assets/screenshots/park.png)

## Features

- Place plants and benches, or [draw planting patches](docs/patches.md) with reusable species mixes.
- Edit [seven scenarios](assets/screenshots/gallery.png), reshape [paths and ponds](assets/screenshots/paths.png) and [walk the park](assets/screenshots/walk.png).
- Preview [estimated growth](docs/architecture.md) through year 20 and compare [soil and irrigation scenarios](docs/establishment.md).
- Check [dimensions and human scale](docs/guide.md#measure-the-park) across all four Chilean seasons.
- [Compare 74 species](assets/screenshots/compare.png) and inspect leaves, flowers and fruit.
- Save layouts as JSON and export images, quantities and planting coordinates.

## Installation

Download your platform's archive from [GitHub Releases](https://github.com/boquila/miyawaki/releases). Extract the entire folder and keep `data` beside the executable. Miyawaki works offline and needs desktop OpenGL 3.3.

| Platform | Archive | Launch |
| --- | --- | --- |
| Windows x86-64 | `miyawaki-windows-x86_64.zip` | Open `miyawaki.exe` |
| Linux x86-64 | `miyawaki-linux-x86_64.tar.gz` | Run `./miyawaki` |
| macOS Apple Silicon | `miyawaki-macos-arm64.tar.gz` | Run `./miyawaki` |

The first park opens in spring of year six. Drag to orbit, scroll to zoom, then choose **Walk** and use WASD to explore. Open **Scenarios** to try another design. The [growth curves](docs/growth-research.md) are estimates for planning.

## Build from source

Install [Rust](https://rustup.rs/) and run this from the repository root.

```sh
cargo run --release --locked
```

See [development](docs/development.md) for Linux setup, tests and packaging. To contribute a plant correction, open **Park settings → Catalog data → Review a plant** and follow the [editing and evidence guide](docs/plants.md).

## License and data

Miyawaki is licensed under the [GNU Affero General Public License, version 3 only](LICENSE). The [source for each release](https://github.com/boquila/miyawaki/releases) is available alongside its binaries. Release archives include dependency and font notices in `THIRD-PARTY.txt`.

Selected traits from Rasgos-CL by Alfaro et al. (2023) are used under CC BY 2.0. See the [trait mapping and attribution](docs/plants.md#rasgos-cl-trait-mapping) and the [species records](data/plants) for sources.
