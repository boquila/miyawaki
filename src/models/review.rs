//! Developer contact sheets using the same mesh and camera as the editor.
use crate::{
    catalog::{Catalog, Group, Season},
    mesh,
};
use image::{Rgb, RgbImage};

#[test]
#[ignore = "writes reference plates to target/ for visual review"]
fn growth_plates() {
    const N: usize = 248;
    let catalog = Catalog::embedded();
    std::fs::create_dir_all("target").unwrap();
    for (group, name) in [
        (Group::Tree, "growth"),
        (Group::Shrub, "shrubs"),
        (Group::Flower, "flowers"),
    ] {
        let plants: Vec<_> = catalog.plants.iter().filter(|s| s.group == group).collect();
        for (number, rows) in plants.chunks(5).enumerate() {
            let mut plate = RgbImage::new((N * 5) as u32, (N * rows.len()) as u32);
            for (row, s) in rows.iter().enumerate() {
                eprintln!("{name} plate {number} row {row} {}", s.id);
                for (col, year) in [0., 2., 6., 10., 10.].into_iter().enumerate() {
                    let season = if col == 4 {
                        Season::Winter
                    } else {
                        s.bloom.first().copied().unwrap_or_default()
                    };
                    let image = mesh::specimen::<N>(Some(s), season, year, -0.47, 87);
                    for (i, pixel) in image.pixels.iter().enumerate() {
                        let [r, g, b, a] = pixel.to_array();
                        let color = if a == 0 { [241, 244, 237] } else { [r, g, b] };
                        plate.put_pixel(
                            (col * N + i % N) as u32,
                            (row * N + i / N) as u32,
                            Rgb(color),
                        );
                    }
                }
            }
            plate.save(format!("target/{name}-{number}.png")).unwrap();
        }
    }
}
