//! Editable boundaries and relative mix weights are the source of truth.
//! A deterministic realization can be discarded and regenerated at any time.
use crate::{
    catalog::Catalog,
    park::Park,
    terrain::garden::{Layout, Surface},
};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    io::{self, Write},
};

pub type Point = [f32; 2];

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Site {
    pub width: f32,
    pub depth: f32,
}
impl Default for Site {
    fn default() -> Self {
        Self {
            width: 24.,
            depth: 18.,
        }
    }
}
impl Site {
    pub const LARGE: Self = Self {
        width: 500.,
        depth: 400.,
    };
    pub fn x(self) -> f32 {
        self.width * 0.5
    }
    pub fn z(self) -> f32 {
        self.depth * 0.5
    }
    pub fn area(self) -> f32 {
        self.width * self.depth
    }
    pub fn scale(self) -> f32 {
        (self.width / 24.).max(self.depth / 18.).max(1.)
    }
    pub fn contains(self, [x, z]: Point) -> bool {
        x.abs() <= self.x() && z.abs() <= self.z()
    }
    pub fn corners(self) -> Vec<Point> {
        rectangle([-self.x(), -self.z()], [self.x(), self.z()])
    }
    pub fn check(self) -> Result<(), String> {
        if !(24.0..=1000.).contains(&self.width) || !(18.0..=1000.).contains(&self.depth) {
            return Err("Use 24–1,000 m width and 18–1,000 m depth, up to 100 ha.".into());
        }
        Ok(())
    }
}
pub fn rectangle([x, z]: Point, [u, v]: Point) -> Vec<Point> {
    vec![[x, z], [u, z], [u, v], [x, v]]
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Recipe {
    pub name: String,
    pub density: f32,
    pub cluster_m: f32,
    pub mix: Vec<(String, u16)>,
}
impl Recipe {
    pub fn validate(&self, c: &Catalog) -> Result<(), String> {
        if self.name.trim().is_empty()
            || !(0.0..=4.0).contains(&self.density)
            || !(0.0..=30.0).contains(&self.cluster_m)
            || (self.density > 0. && self.mix.is_empty())
        {
            return Err("A planting needs a name, species and density up to 4/m².".into());
        }
        for (k, (id, w)) in self.mix.iter().enumerate() {
            if c.get(id).is_none() || *w == 0 || self.mix[..k].iter().any(|(i, _)| i == id) {
                return Err(format!(
                    "Check species and weight for {id} in {}",
                    self.name
                ));
            }
        }
        Ok(())
    }
}
pub fn templates(c: &Catalog) -> Result<Vec<Recipe>, String> {
    const FILE: &str = "data/templates.json";
    crate::catalog::load_data(FILE, include_str!("../data/templates.json"), |json| {
        let recipes: Vec<Recipe> =
            serde_json::from_str(json.trim_start_matches('\u{feff}')).map_err(|e| e.to_string())?;
        if recipes.is_empty() {
            return Err("Add a recipe to data/templates.json".into());
        }
        for (i, r) in recipes.iter().enumerate() {
            if recipes[..i].iter().any(|previous| previous.name == r.name) {
                return Err(format!("Duplicate planting template '{}'", r.name));
            }
            r.validate(c)?
        }
        Ok(recipes)
    })
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Patch {
    /// Per-stem choices follow the stable seed, independent of camera sampling.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub swaps: Vec<(u32, String)>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prior_spacing: Option<[f32; 2]>,
    pub points: Vec<Point>,
    pub recipe: Recipe,
    pub seed: u32,
}

pub fn area(points: &[Point]) -> f32 {
    edges(points)
        .map(|([x, z], [u, v])| x as f64 * v as f64 - u as f64 * z as f64)
        .sum::<f64>()
        .abs() as f32
        * 0.5
}
fn edges(p: &[Point]) -> impl Iterator<Item = (Point, Point)> + '_ {
    p.iter().copied().zip(p.iter().copied().cycle().skip(1))
}
fn turn([x, z]: Point, [a, b]: Point, [u, v]: Point) -> f32 {
    (a - x) * (v - z) - (b - z) * (u - x)
}
fn crosses(a: Point, b: Point, c: Point, d: Point) -> bool {
    (0..2).all(|k| a[k].min(b[k]) <= c[k].max(d[k]) && c[k].min(d[k]) <= a[k].max(b[k]))
        && turn(a, b, c) * turn(a, b, d) <= 0.
        && turn(c, d, a) * turn(c, d, b) <= 0.
}
pub fn simple(p: &[Point]) -> bool {
    (3..=128).contains(&p.len())
        && area(p) >= 0.25
        && edges(p).enumerate().all(|(i, (a, b))| {
            a != b
                && edges(p)
                    .enumerate()
                    .skip(i + 2)
                    .all(|(j, (c, d))| (i == 0 && j + 1 == p.len()) || !crosses(a, b, c, d))
        })
}
pub fn contains(points: &[Point], [x, z]: Point) -> bool {
    let mut inside = false;
    for ([ax, az], [bx, bz]) in edges(points) {
        if (az > z) != (bz > z) && x < (bx - ax) * (z - az) / (bz - az) + ax {
            inside = !inside;
        }
    }
    inside
}
#[derive(Clone, Copy)]
struct Bounds {
    lo: Point,
    hi: Point,
}
impl Bounds {
    fn of(points: &[Point]) -> Self {
        let mut b = Self {
            lo: [f32::MAX; 2],
            hi: [f32::MIN; 2],
        };
        for p in points {
            for (k, v) in p.iter().enumerate() {
                b.lo[k] = b.lo[k].min(*v);
                b.hi[k] = b.hi[k].max(*v);
            }
        }
        b
    }
    fn contains(self, [x, z]: Point) -> bool {
        x >= self.lo[0] && x <= self.hi[0] && z >= self.lo[1] && z <= self.hi[1]
    }
    fn grid(self, density: f32) -> [usize; 2] {
        if density == 0. {
            return [0, 0];
        }
        let w = self.hi[0] - self.lo[0];
        let h = self.hi[1] - self.lo[1];
        let n = (w * h * density).round().max(1.);
        let rows = (h * density.sqrt()).round().clamp(1., n);
        [n as usize, rows as usize]
    }
}
pub fn validate(p: &Park, c: &Catalog) -> Result<(), String> {
    p.site.check()?;
    if p.patches.len() > 256 {
        return Err("This site supports up to 256 patches.".into());
    }
    let mut work = 0;
    for patch in &p.patches {
        patch.recipe.validate(c)?;
        for (_, id) in &patch.swaps {
            if c.get(id).is_none() {
                return Err(format!("Missing replacement species '{id}' in catalog"));
            }
        }
        if let Some([density, cluster]) = patch.prior_spacing
            && (p.prior_care.is_none()
                || !(0.0..=4.).contains(&density)
                || !(0.0..=30.).contains(&cluster))
        {
            return Err("Invalid original planting settings".into());
        }
        if patch.points.iter().any(|&v| !p.site.contains(v)) {
            return Err("A patch extends beyond this site.".into());
        }
        if !simple(&patch.points) {
            return Err("Draw a boundary of at least 0.25 m² without crossing its edges.".into());
        }
        let [n, _] = Bounds::of(&patch.points).grid(patch.recipe.density);
        work += n;
    }
    if work > 4_000_000 {
        return Err("Reduce overlapping areas or density. The plan exceeds four million candidate positions.".into());
    }
    Ok(())
}

// Integer hashing keeps the realization independent of camera, catalog ordering and time.
fn hash(mut x: u32) -> u32 {
    x ^= x >> 16;
    x = x.wrapping_mul(0x7feb352d);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846ca68b);
    x ^ (x >> 16)
}
fn unit(x: u32) -> f32 {
    (hash(x) >> 8) as f32 / 16_777_216.
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plant {
    pub at: Point,
    pub species: usize,
    pub patch: usize,
    pub seed: u32,
}
impl Plant {
    pub fn yaw(self) -> f32 {
        unit(self.seed ^ 56) * std::f32::consts::TAU
    }
}
#[derive(Clone, Default)]
pub struct Plan {
    pub plants: std::sync::Arc<Vec<Plant>>,
    pub counts: Vec<Vec<usize>>,
    source: Vec<Patch>,
    surfaces: Vec<Surface>,
    site: Site,
}
impl Plan {
    pub fn sync(&mut self, p: &Park, c: &Catalog) {
        if self.surfaces == p.surfaces && self.site == p.site && self.source == p.patches {
            return;
        }
        self.source = p.patches.clone();
        self.surfaces.clone_from(&p.surfaces);
        let layout = Layout::new(&self.surfaces);
        self.site = p.site;
        // A camera worker can still be reading the last planting. On an
        // edit, reuse the allocation only if no snapshot still needs it.
        if std::sync::Arc::get_mut(&mut self.plants).is_none() {
            self.plants = Default::default();
        }
        let plants = std::sync::Arc::get_mut(&mut self.plants).unwrap();
        plants.clear();
        self.counts = vec![vec![0; c.plants.len()]; p.patches.len()];
        let bounds: Vec<_> = p.patches.iter().map(|b| Bounds::of(&b.points)).collect();
        for (i, b) in p.patches.iter().enumerate() {
            let r = &b.recipe;
            if r.density == 0. {
                continue;
            }
            let mut sum = 0u32;
            let mix: Vec<_> = r
                .mix
                .iter()
                .map(|(id, w)| {
                    sum += *w as u32;
                    (c.plants.iter().position(|s| &s.id == id).unwrap(), sum)
                })
                .collect();
            let [n, nz] = bounds[i].grid(r.density);
            let [x, z] = bounds[i].lo;
            let dz = (bounds[i].hi[1] - z) / nz as f32;
            let start = plants.len();
            for row in 0..nz {
                // Distribute the remainder between rows instead of rounding both axes.
                let first = row * n / nz;
                let nx = (row + 1) * n / nz - first;
                let dx = (bounds[i].hi[0] - x) / nx as f32;
                for col in 0..nx {
                    let seed = hash(b.seed ^ (first + col) as u32);
                    let u = x + (col as f32 + 0.12 + 0.76 * unit(seed ^ 1)) * dx;
                    let v = z + (row as f32 + 0.12 + 0.76 * unit(seed ^ 2)) * dz;
                    let at = [u, v];
                    if layout.excludes(u, v)
                        || !contains(&b.points, at)
                        || (i + 1..p.patches.len())
                            .any(|j| bounds[j].contains(at) && contains(&p.patches[j].points, at))
                    {
                        continue;
                    }
                    let roll = if r.cluster_m > 0. && unit(seed ^ 3) < 0.80 {
                        let key = |a: f32, s| {
                            ((a / r.cluster_m + unit(seed ^ s) * 0.48).floor() as i32) as u32
                        };
                        hash(
                            b.seed
                                ^ key(u, 4).wrapping_mul(0x9e3779b1)
                                ^ key(v, 5).wrapping_mul(0x85ebca77),
                        )
                    } else {
                        hash(seed ^ 6)
                    };
                    let value = ((roll as u64 * sum as u64) >> 32) as u32;
                    let species = mix[mix.partition_point(|&(_, limit)| limit <= value)].0;
                    self.counts[i][species] += 1;
                    plants.push(Plant {
                        at,
                        species,
                        patch: i,
                        seed,
                    });
                }
            }
            // Keep the normal generation loop free of per-plant override lookups.
            if !b.swaps.is_empty() {
                let replacements: HashMap<_, _> = b
                    .swaps
                    .iter()
                    .map(|(seed, id)| (*seed, c.plants.iter().position(|s| s.id == *id).unwrap()))
                    .collect();
                for plant in &mut plants[start..] {
                    if let Some(&species) = replacements.get(&plant.seed) {
                        self.counts[i][plant.species] -= 1;
                        plant.species = species;
                        self.counts[i][plant.species] += 1;
                    }
                }
            }
        }
    }
    pub fn csv(
        &self,
        p: &Park,
        c: &Catalog,
        mut out: impl Write,
        positions: bool,
    ) -> io::Result<()> {
        let quote = |s: &str| {
            let prefix = if s.trim_start().starts_with(['=', '+', '-', '@']) {
                "'"
            } else {
                ""
            };
            format!("\"{prefix}{}\"", s.replace('"', "\"\""))
        };
        write!(
            out,
            "\u{feff}patch,template,id,common_name,scientific_name,"
        )?;
        if positions {
            writeln!(out, "x_m,z_m")?
        } else {
            writeln!(out, "quantity")?
        }
        let mut manual = vec![0; c.plants.len()];
        let row = |i: usize, patch: Option<usize>| {
            let s = &c.plants[i];
            let (k, name) = patch.map_or((0, "Manual"), |j| {
                (j + 1, p.patches[j].recipe.name.as_str())
            });
            format!(
                "{k},{},{},{},{}",
                quote(name),
                s.id,
                quote(&s.name),
                quote(&s.scientific)
            )
        };
        for item in &p.items {
            if let Some(i) = c.plants.iter().position(|s| s.id == item.id) {
                manual[i] += 1;
                if positions {
                    writeln!(out, "{},{},{}", row(i, None), item.x, item.z)?
                }
            }
        }
        if positions {
            // Reuse the text columns across plants in the same patch.
            let mut rows = std::collections::HashMap::new();
            for plant in self.plants.iter() {
                writeln!(
                    out,
                    "{},{},{}",
                    rows.entry((plant.patch, plant.species))
                        .or_insert_with(|| row(plant.species, Some(plant.patch))),
                    plant.at[0],
                    plant.at[1]
                )?
            }
        } else {
            for (j, counts) in std::iter::once(&manual).chain(&self.counts).enumerate() {
                for (i, n) in counts.iter().enumerate() {
                    if *n > 0 {
                        writeln!(out, "{},{n}", row(i, j.checked_sub(1)))?
                    }
                }
            }
        }
        out.flush()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{camera::Camera, catalog::Season, landscape::Scope, mesh::Scene};
    fn sample(c: &Catalog) -> Park {
        let mut p = Park {
            site: Site::LARGE,
            ..Park::empty()
        };
        p.patches.push(Patch {
            prior_spacing: None,
            swaps: Default::default(),
            points: p.site.corners(),
            recipe: templates(c).unwrap()[1].clone(),
            seed: 31,
        });
        p
    }
    #[test]
    fn regional_templates_reproduce_the_gallery_recipes() {
        let catalog = Catalog::embedded();
        let templates = templates(&catalog).unwrap();
        for (json, i) in [
            (include_str!("../data/scenarios/tineo.json"), 0),
            (include_str!("../data/scenarios/tineo.json"), 2),
            (include_str!("../data/scenarios/quisco.json"), 0),
            (include_str!("../data/scenarios/chanar.json"), 1),
        ] {
            let design: crate::park::Design = serde_json::from_str(json).unwrap();
            assert!(templates.contains(&design.park.patches[i].recipe));
        }
        let mut park = sample(&catalog);
        park.site = Site {
            width: 100.,
            depth: 100.,
        };
        park.patches[0].points = park.site.corners();
        let mut plan = Plan::default();
        for recipe in templates.iter().filter(|r| r.density > 0.) {
            park.patches[0].recipe.clone_from(recipe);
            plan.sync(&park, &catalog);
            let expected = (park.site.area() * recipe.density).round() as usize;
            assert_eq!(plan.plants.len(), expected, "{}", recipe.name);
            assert!(plan.plants.iter().all(|p| {
                recipe
                    .mix
                    .iter()
                    .any(|(id, _)| id == &catalog.plants[p.species].id)
            }));
        }
    }

    #[test]
    fn twenty_hectares_count_export_save_and_render() {
        let c = Catalog::embedded();
        let p = sample(&c);
        p.validate(&c).unwrap();
        let mut plan = Plan::default();
        let clock = std::time::Instant::now();
        plan.sync(&p, &c);
        let setup = clock.elapsed();
        assert_eq!(plan.plants.len(), 600000);
        assert_eq!(plan.counts[0].iter().sum::<usize>(), 600000);
        assert!(plan.plants.iter().all(|plant| p.site.contains(plant.at)));
        let mut out = vec![];
        plan.csv(&p, &c, &mut out, false).unwrap();
        let sum: usize = std::str::from_utf8(&out)
            .unwrap()
            .lines()
            .skip(1)
            .map(|s| s.rsplit(',').next().unwrap().parse::<usize>().unwrap())
            .sum();
        assert_eq!(sum, 600000);
        out.clear();
        plan.csv(&p, &c, &mut out, true).unwrap();
        assert_eq!(std::str::from_utf8(&out).unwrap().lines().count(), 600001);
        drop(out);
        let json = serde_json::to_string(&p).unwrap();
        assert!(json.len() < 1500);
        let restored = serde_json::from_str::<Park>(&json).unwrap();
        let mut plan2 = Plan::default();
        plan2.sync(&restored, &c);
        assert!(plan2.plants == plan.plants);
        let r = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1024., 720.));
        let mut builder = crate::landscape::Builder::default();
        for cam in [Camera::fit(p.site), Camera::walker()] {
            let mut scope = Scope::new(cam, r, p.site, plan.plants.len());
            let mut render = |scope, year| {
                let mut scene = std::sync::Arc::new(Scene::default());
                builder.update(&mut scene, &p, &c, &plan, scope, Season::Spring, year, None);
                scene
            };
            for year in [6., 20.] {
                scope.laptop = false;
                let clock = std::time::Instant::now();
                let scene = render(scope, year);
                eprintln!(
                    "20 ha year {year}, generation {setup:?}, walk {}, mesh {:?}, {} visible models, {} vertices, {} bytes saved",
                    cam.walk,
                    clock.elapsed(),
                    scene.generated.len(),
                    scene.mesh.vertices.len(),
                    json.len()
                );
                assert!((20000..50000).contains(&scene.generated.len()));
                assert!(scene.mesh.vertices.len() < 8_000_000);
                assert_eq!(scene.generated.len(), scene.items.len());
                scope.laptop = true;
                let laptop = render(scope, year);
                assert!(laptop.sampled);
                assert!(laptop.mesh.vertices.len() < scene.mesh.vertices.len());
                assert_eq!(laptop.items.len(), laptop.generated.len());
            }
            assert_eq!(plan.plants.len(), 600000);
        }
    }
    #[test]
    fn exclusion_restoration_and_csv() {
        let c = Catalog::embedded();
        let mut p = sample(&c);
        p.site = Site::default();
        p.patches[0].points = p.site.corners();
        let mut plan = Plan::default();
        plan.sync(&p, &c);
        let initial = plan.plants.clone();
        assert_eq!(initial.len(), 1296);
        p.surfaces = vec![crate::terrain::presets::walking_path(p.site)];
        let layout = Layout::new(&p.surfaces);
        let mask = vec![[-10., -7.], [-1., -5.], [-4., -2.], [-1., 5.], [-10., 4.]];
        assert!(simple(&mask));
        p.patches.push(Patch {
            prior_spacing: None,
            swaps: Default::default(),
            points: mask.clone(),
            recipe: templates(&c).unwrap().pop().unwrap(),
            seed: 4,
        });
        p.add("arrayan", 0., 0., 0.);
        p.validate(&c).unwrap();
        plan.sync(&p, &c);
        assert!(plan.plants.len() < initial.len());
        for plant in plan.plants.iter() {
            assert!(!contains(&mask, plant.at));
            assert!(!layout.excludes(plant.at[0], plant.at[1]));
        }
        let mut out = vec![];
        plan.csv(&p, &c, &mut out, true).unwrap();
        assert_eq!(
            std::str::from_utf8(&out).unwrap().lines().count(),
            2 + plan.plants.len()
        );
        p.patches.pop();
        p.surfaces.clear();
        plan.sync(&p, &c);
        assert_eq!(initial, plan.plants);
    }
    #[test]
    fn broken_rules_and_crossings_rejected() {
        let c = Catalog::embedded();
        let mut p = sample(&c);
        p.patches[0].recipe.mix[0].0 = "invalid".into();
        assert!(p.validate(&c).is_err());
        p = sample(&c);
        p.patches[0].recipe.density = 5.;
        assert!(p.validate(&c).is_err());
        assert!(!simple(&[[1., 5.], [5., 0.], [0., 0.], [5., 5.]]));
        assert!(!simple(&[[0., 0.], [0., 1.], [0., 2.]]));
    }
}
