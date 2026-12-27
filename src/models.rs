//! Metre-scale models with a common local origin at ground level.
//! Keep placement randomness separate from age so a plant retains its identity.
mod bench;
mod details;
mod distance;
pub(crate) mod fruit;
mod ground;
pub(crate) mod leaves;
pub(crate) mod people;
pub(crate) use distance::proxy;
mod shapes;
mod trees;

use crate::catalog::{Form, Fruit, Group, Habit, LAST_YEAR, Season, Species};
use crate::mesh::Mesh;
pub use bench::bench;
pub fn blossom(mesh: &mut Mesh, species: &Species) {
    if !details::draw(mesh, species) {
        ground::blossom(mesh, species);
    }
}
use shapes::{Random, mix};

/// One instance borrows its full botanical record. Only these three values
/// vary at draw time, so strings, growth observations and seasons stay shared.
#[derive(Clone, Copy)]
struct Seasonal<'a> {
    species: &'a Species,
    foliage: [u8; 3],
    accent: [u8; 3],
    fruit: Option<&'a Fruit>,
}

impl std::ops::Deref for Seasonal<'_> {
    type Target = Species;
    fn deref(&self) -> &Species {
        self.species
    }
}

impl<'a> Seasonal<'a> {
    fn new(species: &'a Species, season: Season, year: f32) -> Self {
        let (foliage, accent) = seasonal_colors(species, season);
        Self {
            species,
            foliage,
            accent,
            fruit: species.fruit_at(season, year),
        }
    }
}

/// Keep annual structure, seasonal foliage and reproductive timing independent.
pub fn seasonal_colors(s: &Species, season: Season) -> ([u8; 3], [u8; 3]) {
    let (a, b) = (s.foliage, s.accent);
    match season {
        Season::Spring => (mix(a, [134, 185, 69], 0.08), mix(b, [209, 225, 96], 0.09)),
        Season::Summer => (a, b),
        Season::Autumn if s.autumn.is_some() || s.habit == Habit::Deciduous => {
            let c = s.autumn.unwrap_or([202, 92, 35]);
            (mix(c, [131, 47, 26], 0.21), mix(c, [255, 194, 61], 0.37))
        }
        Season::Autumn if s.group == Group::Flower && s.form != Form::Fern => {
            (mix(a, [184, 137, 60], 0.34), mix(b, [209, 155, 66], 0.25))
        }
        Season::Autumn => (mix(a, [142, 117, 43], 0.12), b),
        Season::Winter if s.group == Group::Flower && !s.bloom.contains(&season) => {
            let t = if s.habit == Habit::Grass {
                0.72
            } else {
                1. - s.retention(season)
            };
            (mix(a, [166, 129, 75], t), mix(b, [207, 180, 131], t))
        }
        Season::Winter => (mix(a, [28, 70, 69], 0.23), mix(b, [48, 80, 74], 0.29)),
    }
}

pub fn plant(m: &mut Mesh, original: &Species, year: f32, seed: u32) {
    display(m, original, year, seed, false);
}
pub fn display(m: &mut Mesh, original: &Species, year: f32, seed: u32, wood_only: bool) {
    if wood_only
        && original.group == Group::Tree
        && !matches!(original.form, Form::Whorled | Form::Palm)
    {
        let wood = Seasonal {
            species: original,
            foliage: original.foliage,
            accent: original.accent,
            fruit: None,
        };
        let (h, d) = wood.size(year);
        trees::broadleaf(
            m,
            &wood,
            h,
            d * 0.5,
            year / LAST_YEAR as f32,
            &mut Random::new(seed),
            0.,
            None,
        );
        return;
    }
    let season = m.season;
    let species = &Seasonal::new(original, season, year);
    let bloom = original
        .flower_color()
        .filter(|_| original.blooms(season, year));
    let leaves = species
        .retention(season)
        .max(if species.group == Group::Flower {
            0.07
        } else {
            0.
        });
    let (h, diameter) = species.size(year);
    let r = diameter * 0.5;
    let mut random = Random::new(seed);
    let age = (year / LAST_YEAR as f32).clamp(0., 1.);
    match species.form {
        Form::Round | Form::Spreading | Form::Column | Form::Conifer | Form::Weeping => {
            trees::broadleaf(m, species, h, r, age, &mut random, leaves, bloom)
        }
        Form::Whorled => trees::whorled(m, species, h, r, year, &mut random),
        Form::Palm => trees::palm(m, species, h, r, year, &mut random),
        Form::Shrub => ground::shrub(m, species, h, r, year, &mut random, leaves, bloom),
        Form::Flower => ground::flower(m, species, h, r, year, &mut random, leaves, bloom),
        Form::Grass => ground::grass(m, species, h, r, year, &mut random, leaves, bloom),
        Form::Fern => ground::ferns::draw(m, species, h, r, year, &mut random, leaves),
        Form::Cactus => ground::cacti::draw(
            m,
            species,
            glam::Vec3::ZERO,
            year,
            seed,
            ground::cacti::Detail::Full,
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::Catalog;

    #[test]
    fn all_seasons_produce_selectable_models() {
        let mut m = Mesh::default();
        for s in &Catalog::embedded().plants {
            for season in Season::ALL {
                m.season = season;
                for year in 0..=LAST_YEAR {
                    m.vertices.clear();
                    plant(&mut m, s, year as f32, 134);
                    assert!(
                        !m.vertices.is_empty()
                            && m.vertices.iter().flatten().all(|n| n.is_finite()),
                        "{} year {year} {season:?}",
                        s.id
                    );
                }
            }
        }
    }

    #[test]
    fn fractional_years_are_finite_and_reversible() {
        let mut m = Mesh::new(Season::Summer);
        for s in &Catalog::embedded().plants {
            let mut draw = |year, seed| {
                m.vertices.clear();
                plant(&mut m, s, year, seed);
                assert!(
                    m.vertices.iter().flatten().all(|x| x.is_finite()),
                    "{} at {year}",
                    s.id
                );
                // Fold coordinates and packed colors into a reproducible fingerprint.
                m.vertices.iter().flatten().fold(0u64, |acc, value| {
                    acc.rotate_left(7) ^ value.to_bits() as u64
                })
            };
            let first = draw(2.375, 101);
            for (year, seed) in [
                (0.01, 0),
                (0.99999, 1),
                (1.00001, 7),
                (4.97, 121),
                (9.99, u32::MAX),
            ] {
                draw(year, seed);
            }
            assert_eq!(first, draw(2.375, 101), "{} changed on rewind", s.id);
        }
    }

    #[test]
    fn fruit_is_seasonal_and_editable() {
        let catalog = Catalog::embedded();
        let original = catalog.get("peumo").unwrap();
        let mut edited = original.clone();
        edited.fruit = None;
        let vertices = |s: &Species, season| {
            let mut mesh = Mesh::new(season);
            mesh.close = true;
            plant(&mut mesh, s, 6., 87);
            mesh.vertices
        };
        assert!(vertices(original, Season::Autumn).len() > vertices(&edited, Season::Autumn).len());
        assert!(vertices(original, Season::Spring) == vertices(&edited, Season::Spring));
        assert_eq!(original.status(Season::Autumn, 6.), "In fruit");
        for s in &catalog.plants {
            if let Some(f) = &s.fruit {
                let mut m = Mesh::default();
                fruit::draw(&mut m, f, glam::Vec3::ZERO, glam::Vec3::Z, 1., true);
                assert!(
                    !m.vertices.is_empty() && m.vertices.iter().flatten().all(|v| v.is_finite())
                );
            }
        }
    }

    #[test]
    fn detailed_models_fit_their_envelope_and_budget() {
        let mut mesh = Mesh::default();
        mesh.close = true;
        for s in &Catalog::embedded().plants {
            let (h, d) = s.size(6.);
            for season in Season::ALL {
                mesh.season = season;
                mesh.vertices.clear();
                plant(&mut mesh, s, 6., 87);
                let mut top = 0_f32;
                let mut reach = 0_f32;
                for v in &mesh.vertices {
                    assert!(v.iter().all(|n| n.is_finite()), "{} {season:?}", s.id);
                    top = top.max(v[1] / h);
                    reach = reach.max(v[0].hypot(v[2]) * 2. / d);
                }
                assert!(
                    !mesh.vertices.is_empty() && mesh.vertices.len() < 360_000,
                    "{} {season:?} {} vertices",
                    s.id,
                    mesh.vertices.len()
                );
                assert!(
                    top < 1.10 && reach < 1.27,
                    "{} {season:?} {top} {reach}",
                    s.id
                );
            }
        }
    }

    #[test]
    fn plant_geometry_tracks_growth_curves() {
        let mut errors = Vec::new();
        let mut mesh = Mesh::default();
        for species in &Catalog::embedded().plants {
            mesh.season = species.bloom.first().copied().unwrap_or_default();
            for year in 0..=LAST_YEAR {
                let year = year as f32;
                let (h, diameter) = species.size(year);
                // Herb sizes include the flowering stalk. Check the peak
                // envelope only when the plant can produce that stalk.
                if species.group == Group::Flower && year < species.bloom_start() as f32 {
                    continue;
                }
                mesh.vertices.clear();
                plant(&mut mesh, species, year, 87);
                let mut top = 0.0_f32;
                let mut radius = 0.0_f32;
                for v in &mesh.vertices {
                    assert!(v.iter().all(|n| n.is_finite()), "{}", species.id);
                    top = top.max(v[1]);
                    radius = radius.max(v[0].hypot(v[2]));
                }
                // Individual leaves can extend beyond the nominal crown.
                let height = top / h;
                let width = 2. * radius / diameter;
                if !(0.95..1.05).contains(&height) || !(0.85..1.15).contains(&width) {
                    errors.push(format!(
                        "{} at {year}: h={height:.2} w={width:.2}",
                        species.id
                    ));
                }
            }
        }
        assert!(errors.is_empty(), "{}", errors.join("\n"));
    }
}

#[cfg(test)]
mod review;
