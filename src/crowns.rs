//! Local crown competition. The fixed stem grid contains every tree, including
//! individuals omitted by distance sampling. Only visible crowns are solved.
use crate::{
    catalog::{Catalog, Group},
    mesh::Vertex,
    park::Park,
    planting::{Plan, Plant, Site},
};
use glam::{Vec2, Vec4, vec2};
use std::sync::{Arc, Mutex, OnceLock, Weak};

const CELL: f32 = 3.;

#[derive(Clone, Copy)]
struct Stem {
    at: Vec2,
    species: usize,
    key: u64,
}
impl Stem {
    fn generated(p: Plant) -> Self {
        Self {
            at: p.at.into(),
            species: p.species,
            key: ((p.patch as u64 + 1) << 32) | u64::from(p.seed),
        }
    }
}

/// Reused across the timeline, changes of season, zoom and walking.
pub(crate) struct Stand {
    origin: Vec2,
    cols: usize,
    cells: Vec<Vec<Stem>>,
    manual: Vec<Option<Stem>>,
    present: Vec<bool>,
    previous: Mutex<Weak<Solved>>,
}
impl Stand {
    pub fn new(park: &Park, plan: &Plan, cat: &Catalog) -> Self {
        let Site { width, depth } = park.site;
        let cols = (width / CELL) as usize + 1;
        let rows = (depth / CELL) as usize + 1;
        let mut stand = Self {
            origin: vec2(width, depth) * 0.5,
            cols,
            cells: vec![Vec::new(); cols * rows],
            manual: Vec::with_capacity(park.items.len()),
            present: vec![false; cat.plants.len()],
            previous: Mutex::default(),
        };
        for (i, item) in park.items.iter().enumerate() {
            let tree = cat
                .plants
                .iter()
                .position(|s| s.id == item.id && s.group == Group::Tree)
                .map(|species| Stem {
                    at: vec2(item.x, item.z),
                    species,
                    key: i as u64,
                });
            if let Some(t) = tree {
                stand.insert(t);
            }
            stand.manual.push(tree);
        }
        for &p in plan.plants.iter() {
            if cat.plants[p.species].group == Group::Tree {
                stand.insert(Stem::generated(p));
            }
        }
        stand
    }
    fn cell(&self, point: Vec2) -> (usize, usize) {
        let local = (point + self.origin) * (1. / CELL);
        (
            (local.x as usize).min(self.cols - 1),
            (local.y as usize).min(self.cells.len() / self.cols - 1),
        )
    }
    fn insert(&mut self, stem: Stem) {
        let (x, y) = self.cell(stem.at);
        self.present[stem.species] = true;
        self.cells[y * self.cols + x].push(stem);
    }
    pub fn frame(self: &Arc<Self>, cat: &Catalog, year: f32) -> Frame {
        let mut max_radius = 0_f32;
        let sizes: Vec<_> = cat
            .plants
            .iter()
            .enumerate()
            .map(|(i, s)| {
                if s.group != Group::Tree {
                    return Size::default();
                }
                let (height, width) = s.size(year);
                let radius = width * 0.5;
                // Only trees growing in this park can extend a neighbour search.
                if self.present[i] {
                    max_radius = max_radius.max(radius);
                }
                Size {
                    height,
                    radius,
                    base: s.collar_radius(year),
                }
            })
            .collect();
        // The stand fixes stem positions. A care change can alter height or
        // spread at the same age, so check the actual inputs to solve as well.
        // Season affects the drawn foliage but never the competition planes.
        let mut previous = self.previous.lock().unwrap();
        let solved = if let Some(old) = previous
            .upgrade()
            .filter(|o| o.year == year && o.sizes == sizes)
        {
            // A second view at the same age is the first opportunity for
            // reuse. Growth ticks need no table and keep no old solutions.
            old.cells
                .get_or_init(|| (0..self.cells.len()).map(|_| OnceLock::new()).collect());
            old
        } else {
            let fresh = Arc::new(Solved {
                year,
                sizes,
                cells: OnceLock::new(),
            });
            *previous = Arc::downgrade(&fresh);
            fresh
        };
        Frame {
            stand: Some(self.clone()),
            solved,
            max_radius,
        }
    }
}
#[derive(Default, Clone, Copy, PartialEq)]
struct Size {
    height: f32,
    radius: f32,
    base: f32,
}
type Cell = OnceLock<Box<[OnceLock<Crown>]>>;

#[derive(Default)]
struct Solved {
    year: f32,
    sizes: Vec<Size>,
    cells: OnceLock<Vec<Cell>>,
}

#[derive(Default)]
pub(crate) struct Frame {
    stand: Option<Arc<Stand>>,
    solved: Arc<Solved>,
    max_radius: f32,
}
impl Frame {
    pub fn uses_stand(&self, stand: &Arc<Stand>) -> bool {
        self.stand.as_ref().is_some_and(|s| Arc::ptr_eq(s, stand))
    }

    pub fn manual(&self, index: usize) -> Crown {
        self.stand
            .as_ref()
            .and_then(|s| s.manual.get(index))
            .copied()
            .flatten()
            .map_or_else(Crown::default, |stem| self.solve(stem))
    }
    pub fn generated(&self, plant: Plant) -> Crown {
        if self
            .solved
            .sizes
            .get(plant.species)
            .is_none_or(|s| s.radius <= 0.)
        {
            return Crown::default();
        }
        let tree = Stem::generated(plant);
        let Some(cells) = self.solved.cells.get() else {
            return self.solve(tree);
        };
        let stand = self.stand.as_ref().unwrap();
        let (x, y) = stand.cell(tree.at);
        let i = y * stand.cols + x;
        let stems = &stand.cells[i];
        // Allocate only visited cells. Bound all cached planes together
        // even at the four-million-stem planning limit. Extra stems use
        // the ordinary solver, as do edits outside this immutable stand.
        let limit =
            (64 * 1024 * 1024 / size_of::<OnceLock<Crown>>() / cells.len()).min(stems.len());
        let Some(index) = stems[..limit]
            .iter()
            .position(|t| t.key == tree.key && t.at == tree.at && t.species == tree.species)
        else {
            return self.solve(tree);
        };
        let solved = cells[i].get_or_init(|| (0..limit).map(|_| OnceLock::new()).collect());
        *solved[index].get_or_init(|| self.solve(tree))
    }

    fn solve(&self, tree: Stem) -> Crown {
        let stand = self.stand.as_ref().unwrap();
        let size = self.solved.sizes[tree.species];
        let reach = Vec2::splat(size.radius + self.max_radius);
        let (x0, y0) = stand.cell(tree.at - reach);
        let (x1, y1) = stand.cell(tree.at + reach);
        let mut sectors = [None; 8];
        let mut pressure = [0.; 8];
        let mut result = Crown {
            inverse_height: 1. / size.height,
            ..Default::default()
        };
        for row in y0..=y1 {
            let offset = row * stand.cols;
            for cell in &stand.cells[offset + x0..=offset + x1] {
                for other in cell {
                    let neighbor = self.solved.sizes[other.species];
                    let delta = other.at - tree.at;
                    let sq = delta.length_squared();
                    let reach = size.radius + neighbor.radius;
                    if sq >= reach * reach || tree.key == other.key {
                        continue;
                    }
                    let distance = sq.sqrt();
                    result.conflict |= distance < size.base + neighbor.base;
                    // Coincident stems cannot be repaired by changing the crown.
                    // Give them opposite sides and flag the spacing in the inspector.
                    let dir = if distance < 0.0001 {
                        if tree.key < other.key {
                            Vec2::X
                        } else {
                            -Vec2::X
                        }
                    } else {
                        delta / distance
                    };
                    let sector = usize::from(dir.x < 0.) * 4
                        + usize::from(dir.y < 0.) * 2
                        + usize::from(dir.x.abs() < dir.y.abs());
                    let overlap = 1. - distance / reach;
                    let weight = overlap * (neighbor.height / size.height).min(1.);
                    if weight > pressure[sector] {
                        pressure[sector] = weight;
                        // Divide the available space in proportion to open-grown
                        // radii. Ease into contact over the first 12% of overlap.
                        let blend = (overlap / 0.12).min(1.);
                        let limit = (distance * size.radius / reach).max(size.base).max(0.005);
                        let inverse = blend / limit + (1. - blend) / (size.radius * 1.6);
                        // Leaf tips may reach 5% above the nominal height.
                        sectors[sector] = Some((dir * inverse, neighbor.height * 1.05, inverse));
                    }
                }
            }
        }
        for (dir, height, inv) in sectors.into_iter().flatten() {
            let i = result.count;
            let block = &mut result.blocks[i / 4];
            block.x[i % 4] = dir.x;
            block.z[i % 4] = dir.y;
            block.top[i % 4] = height;
            block.release[i % 4] = inv;
            result.count += 1;
        }
        result
    }
}

// Four half-planes per SIMD group. Bound the work on a vertex even when
// the planting contains hundreds of potential competitors within reach.
#[derive(Default, Clone, Copy)]
struct Planes {
    x: Vec4,
    z: Vec4,
    top: Vec4,
    release: Vec4,
}
impl Planes {
    #[inline]
    fn ratio(self, x: f32, y: f32, z: f32) -> Vec4 {
        self.x * x + self.z * z - (Vec4::splat(y) - self.top).max(Vec4::ZERO) * self.release
    }
}
#[derive(Default, Clone, Copy)]
pub(crate) struct Crown {
    blocks: [Planes; 2],
    inverse_height: f32,
    count: usize,
    pub conflict: bool,
}
impl Crown {
    pub fn crowded(&self) -> bool {
        self.count > 0
    }
    // Compress just the outer shoots facing a neighbor, approaching the
    // dividing plane smoothly. Above that neighbor, space opens up again.
    #[inline]
    fn factor(&self, x: f32, y: f32, z: f32) -> f32 {
        let mut p = self.blocks[0].ratio(x, y, z);
        if self.count > 4 {
            p = p.max(self.blocks[1].ratio(x, y, z));
        }
        // Leave more room around the shoulders of the crown than
        // at its widest level, avoiding a vertical cut through the tips.
        let level = (y * self.inverse_height - 0.65).clamp(-0.4, 0.4);
        let q = p.max_element() * (1. + 1.55 * level * level);
        if q <= 0.8 {
            1.
        } else {
            (1. - 0.04 / (q - 0.6)) / q
        }
    }
    pub fn shape(&self, vertices: &mut [Vertex], at: [f32; 2]) {
        if !self.crowded() {
            return;
        }
        for v in vertices {
            let x = v[0] - at[0];
            let z = v[2] - at[1];
            let scale = self.factor(x, v[1], z);
            if scale < 1. {
                v[0] = at[0] + x * scale;
                v[2] = at[1] + z * scale;
            }
        }
    }
    pub fn reach(&self, axis: Vec2, height: f32, diameter: f32) -> f32 {
        let r = 0.5 * diameter;
        r * self.factor(axis.x * r, height * 0.65, axis.y * r)
    }
    pub fn mean_width(&self, height: f32, diameter: f32) -> f32 {
        if !self.crowded() {
            return diameter;
        }
        (0..32)
            .map(|i| {
                self.reach(
                    Vec2::from_angle(i as f32 * std::f32::consts::TAU / 32.),
                    height,
                    diameter,
                )
            })
            .sum::<f32>()
            / 16.
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{catalog::Season, mesh::Scene};

    #[test]
    fn neighbors_only_limit_the_facing_side_and_release_on_rewind() {
        let c = Catalog::embedded();
        let mut park = Park::empty();
        park.add("quillay", -1.8, 0., 0.);
        park.add("quillay", 1.8, 0., 1.);
        let stand = Arc::new(Stand::new(&park, &Plan::default(), &c));
        let (h, d) = c.get("quillay").unwrap().size(20.);
        let crown = stand.frame(&c, 20.).manual(0);
        assert!(crown.reach(Vec2::X, h, d) < 1.8);
        assert_eq!(crown.reach(-Vec2::X, h, d), d * 0.5);
        assert!(crown.mean_width(h, d) < d);
        assert!(!crown.conflict);
        assert!(!stand.frame(&c, 2.).manual(0).crowded());
        assert_eq!(
            stand.frame(&c, 20.).manual(0).mean_width(h, d),
            crown.mean_width(h, d)
        );
        let scene = Scene::build(&park, &c, 20., Season::Spring, Default::default());
        for (i, range) in scene.items.iter().enumerate() {
            let vertices = &scene.mesh.vertices[range.clone()];
            assert!(!vertices.is_empty());
            assert!(
                vertices
                    .iter()
                    .all(|v| if i == 0 { v[0] <= 0. } else { v[0] >= 0. })
            );
        }
        park.items.pop();
        let alone = Arc::new(Stand::new(&park, &Plan::default(), &c));
        assert_eq!(alone.frame(&c, 20.).manual(0).mean_width(h, d), d);
    }

    #[test]
    fn only_unchanged_stands_and_growth_inputs_share_crowns() {
        let mut c = Catalog::embedded();
        let mut park = Park::empty();
        park.add("quillay", 0., 0., 0.);
        let species = c.plants.iter().position(|s| s.id == "quillay").unwrap();
        let tree = Plant {
            at: [2., 0.],
            species,
            patch: 0,
            seed: 1,
        };
        let mut plan = Plan::default();
        plan.plants = Arc::new(vec![tree]);
        let stand = Arc::new(Stand::new(&park, &plan, &c));
        let first = stand.frame(&c, 20.);
        let (h, d) = c.plants[species].size(20.);
        let width = first.generated(tree).mean_width(h, d);
        assert!(width < d);
        assert!(first.solved.cells.get().is_none());
        let next = stand.frame(&c, 20.);
        assert!(Arc::ptr_eq(&first.solved, &next.solved));
        assert_eq!(next.generated(tree).mean_width(h, d), width);
        assert_eq!(first.generated(tree).mean_width(h, d), width);
        let cells = next.solved.cells.get().unwrap();
        assert_eq!(cells.iter().filter(|cell| cell.get().is_some()).count(), 1);
        let moved = Plant {
            at: [2.4, 0.],
            ..tree
        };
        assert_eq!(
            next.generated(moved).mean_width(h, d),
            next.solve(Stem::generated(moved)).mean_width(h, d)
        );

        let young = stand.frame(&c, 2.);
        assert!(!Arc::ptr_eq(&first.solved, &young.solved));
        assert!(!young.generated(tree).crowded());
        let grown = stand.frame(&c, 20.);
        c.plants[species].spread_m[20] = 0.5;
        let cared = stand.frame(&c, 20.);
        assert!(!Arc::ptr_eq(&grown.solved, &cared.solved));
        assert!(!cared.generated(tree).crowded());
        assert_eq!(first.generated(tree).mean_width(h, d), width);

        c.plants[species].spread_m[20] = d;
        park.items.clear();
        let edited = Arc::new(Stand::new(&park, &plan, &c)).frame(&c, 20.);
        assert!(!edited.generated(tree).crowded());
    }

    #[test]
    fn patch_and_manual_stems_compete_even_when_hidden_and_keep_their_roots() {
        let c = Catalog::embedded();
        let mut park = Park::empty();
        park.add("quillay", 0., 0., 0.);
        park.add("bench", -2., 0., 0.);
        let species = c.plants.iter().position(|s| s.id == "quillay").unwrap();
        let tree = Plant {
            at: [2., 0.],
            species,
            patch: 0,
            seed: 0,
        };
        let mut plan = Plan::default();
        plan.plants = Arc::new(vec![tree]);
        let frame = Arc::new(Stand::new(&park, &plan, &c)).frame(&c, 20.);
        assert!(!frame.manual(1).crowded());
        let (h, d) = c.plants[species].size(20.);
        let a = frame.manual(0);
        assert!(a.crowded());
        assert_eq!(
            a.reach(Vec2::X, h, d),
            frame.generated(tree).reach(-Vec2::X, h, d)
        );
        let mut vertices = [
            [0., 0., 0., 0.],
            [3., h * 0.7, 0., 0.],
            [3., h + 4., 0., 0.],
        ];
        let original = vertices;
        a.shape(&mut vertices, [0., 0.]);
        assert_eq!(vertices[0], original[0]);
        assert!(vertices[1][0] < 1.);
        assert_eq!(vertices[1][1], original[1][1]);
        assert_eq!(vertices[2], original[2]);
        park.add("quillay", 0., 0., 0.);
        let collision = Arc::new(Stand::new(&park, &plan, &c)).frame(&c, 20.);
        assert!(collision.manual(0).conflict && collision.manual(2).conflict);
    }
}
