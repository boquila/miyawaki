<div align="center">

<picture>
  <img alt="Miyawaki" src="assets/miyawaki-logo.svg" width="46%">
</picture>

Design a park with native Chilean plants and walk through its first ten years in 3D.

<h3>

[Features](#features) | [Installation](#installation) | [Guide](docs/guide.md)

</h3>

</div>

![Park editor at year six in spring](assets/screenshots/park.png)

## Features

- Place plants and benches, or [draw planting patches](docs/patches.md) with reusable species mixes.
- Edit [six scenarios](assets/screenshots/gallery.png), reshape [paths and ponds](assets/screenshots/paths.png) and [walk the park](assets/screenshots/walk.png).
- Preview [estimated growth](docs/architecture.md) through year 10 and compare [soil and irrigation scenarios](docs/establishment.md).
- Check [dimensions and human scale](docs/guide.md#measure-the-park) across all four Chilean seasons.
- [Compare species](assets/screenshots/compare.png) and inspect leaves, flowers and fruit.
- Save layouts as JSON and export images, quantities and planting coordinates.

## Installation

Install [Rust](https://rustup.rs/) and use a desktop with OpenGL 3.3. From the repository root, run

```sh
cargo run --release --locked
```

The app runs offline. Edit [the plant catalog](data/plants.json) and press **F5** to reload it. The [plant guide](docs/plants.md) explains the traits, sources and limits of the growth estimates.
