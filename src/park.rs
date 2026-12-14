use crate::catalog::{Catalog, Season};
use glam::{Vec3, vec3};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

#[cfg(test)]
pub const X: f32 = 12.;
#[cfg(test)]
pub const Z: f32 = 9.;
pub const BENCH: &str = "bench";
pub const PATCH: &str = "patch";

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Item {
    pub id: String,
    pub x: f32,
    pub z: f32,
    pub yaw: f32,
    pub seed: u32,
}
impl Item {
    pub fn center(&self) -> Vec3 {
        vec3(self.x, 0., self.z)
    }
    pub fn size(&self, cat: &Catalog, year: f32) -> (f32, f32) {
        cat.get(&self.id).map_or((0.92, 1.86), |s| s.size(year))
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Park {
    pub name: String,
    pub path: bool,
    #[serde(default)]
    pub garden: crate::terrain::garden::Garden,
    #[serde(default)]
    pub care: crate::establishment::Care,
    #[serde(default, skip_serializing_if = "crate::budget::Pricing::empty")]
    pub pricing: crate::budget::Pricing,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prior_care: Option<crate::establishment::Care>,
    pub items: Vec<Item>,
    #[serde(default)]
    pub site: crate::planting::Site,
    #[serde(default)]
    pub patches: Vec<crate::planting::Patch>,
}

/// Keep preview controls out of the undo stack. Older layouts open without the extra fields.
#[derive(Serialize, Deserialize)]
pub struct Design {
    #[serde(flatten)]
    pub park: Park,
    #[serde(default)]
    pub season: Season,
    #[serde(default)]
    pub year: Option<f32>,
}

impl Park {
    pub fn empty() -> Self {
        Self {
            name: "Untitled park".into(),
            path: false,
            garden: Default::default(),
            items: vec![],
            care: Default::default(),
            pricing: Default::default(),
            prior_care: None,
            site: Default::default(),
            patches: Vec::new(),
        }
    }
    pub fn validate(&self, catalog: &Catalog) -> Result<(), String> {
        crate::planting::validate(self, catalog)?;
        self.care.validate(self.site.area())?;
        self.pricing.validate()?;
        if let Some(c) = self.prior_care {
            c.validate(self.site.area())?;
        }
        for item in &self.items {
            if item.id != BENCH && catalog.get(&item.id).is_none() {
                return Err(format!("Missing species '{}' in catalog", item.id));
            }
            if !self.site.contains([item.x, item.z]) || !item.yaw.is_finite() {
                return Err("Object outside the park".into());
            }
        }
        Ok(())
    }
    pub fn add(&mut self, id: &str, x: f32, z: f32, yaw: f32) {
        self.items.push(self.preview(id, x, z, yaw));
    }
    pub fn preview(&self, id: &str, x: f32, z: f32, yaw: f32) -> Item {
        Item {
            id: id.into(),
            x: x.clamp(-self.site.x(), self.site.x()),
            z: z.clamp(-self.site.z(), self.site.z()),
            yaw,
            seed: (self.items.len() as u32 + 42).wrapping_mul(2654435761),
        }
    }
    /// A 2 by 2 metre bed, with three young woody plants per square metre.
    pub fn patch(&mut self, x: f32, z: f32) {
        let mut rng = Random(31 + self.items.len() as u32);
        for (i, id) in [
            "quillay",
            "romerillo",
            "boldo",
            "colliguay",
            "peumo",
            "colliguay",
            "maiten",
            "romerillo",
            "boldo",
            "romerillo",
            "peumo",
            "colliguay",
        ]
        .iter()
        .enumerate()
        {
            let dx = (i % 4) as f32 * 0.5 - 0.75 + rng.range(-0.13, 0.13);
            let dz = ((i / 4) as f32 - 1.) * 0.66 + rng.range(-0.15, 0.15);
            self.add(
                id,
                x.clamp(1. - self.site.x(), self.site.x() - 1.) + dx,
                z.clamp(1. - self.site.z(), self.site.z() - 1.) + dz,
                rng.range(0., std::f32::consts::TAU),
            );
        }
    }
    pub fn demo() -> Self {
        let mut p = Self {
            name: "Parque Nativo".into(),
            path: true,
            garden: Default::default(),
            items: vec![],
            care: Default::default(),
            pricing: Default::default(),
            prior_care: None,
            site: Default::default(),
            patches: Vec::new(),
        };
        let mut rng = Random(7589);
        for (id, x, z) in [
            ("coigue", -9., -5.),
            ("lenga", -5.8, -6.8),
            ("maiten", -2., -5.3),
            ("peumo", 0.6, -7.2),
            ("canelo", -6.6, -3.3),
            ("arrayan", -9.9, -1.7),
            ("roble", -8.1, 2.1),
            ("nirre", -5.7, 1.),
            ("quillay", -9.5, 5.6),
            ("araucaria", -5.8, 6.6),
            ("arrayan", -3.3, 5.7),
            ("roble", 7.5, -6.2),
            ("coigue", 10., -3.5),
            ("quillay", 4.8, -3.7),
            ("notro", 8.6, -0.5),
            ("canelo", 1.3, -1.5),
            ("arrayan", 3.9, 1.1),
            ("rauli", 9.1, 3.8),
            ("palma-chilena", 6.4, 6.7),
        ] {
            p.add(id, x, z, rng.range(0., std::f32::consts::TAU));
        }
        for (x, z, angle) in [(-4.1, -0.3, 1.53), (2.1, 3.4, -0.82), (4.1, -6., -1.42)] {
            p.add(BENCH, x, z, angle);
        }
        for (i, (x, z)) in [
            (-9., -6.7),
            (-6., -4.9),
            (-3.9, -4.),
            (-8.6, -0.4),
            (-7.3, 3.8),
            (-10., 6.6),
            (-4.5, 6.4),
            (0.5, -6.1),
            (8., -4.8),
            (6.1, -2.),
            (2., -0.8),
            (9.5, 1.9),
            (5.5, 5.6),
            (10., 5.6),
            (-2.2, 5.5),
        ]
        .into_iter()
        .enumerate()
        {
            for j in 0..3 {
                p.add(
                    [
                        "chilco",
                        "murtilla",
                        "calafate",
                        "michay",
                        "romerillo",
                        "mayu",
                        "zarzaparrilla",
                        "palo-rosado",
                        "siete-camisas",
                        "salvia",
                    ][(i + j / 2) % 10],
                    x + (j as f32 - 1.) * 0.92,
                    z + rng.range(-0.85, 0.85),
                    rng.range(0., std::f32::consts::TAU),
                );
            }
        }
        for (i, (x, z)) in [
            (-9.8, -3.),
            (-5., -2.),
            (-1.9, -3.6),
            (-6., 2.8),
            (-9., 7.4),
            (-4.2, 7.3),
            (-1.5, 4.1),
            (0., 6.),
            (3.2, -4.),
            (7., -6.8),
            (1., 0.4),
            (5.8, 1.6),
            (8., 5.8),
            (4.5, 6.),
            (9.8, -1.7),
            (1.6, -2.8),
        ]
        .into_iter()
        .enumerate()
        {
            let flower = [
                "amancay",
                "azulillo",
                "alstroemeria",
                "huilli",
                "ananuca",
                "pata-de-guanaco",
                "azul-de-cordillera",
                "alstroemeria",
                "calle-calle",
                "capachito",
            ][i % 10];
            for j in 0..11 {
                let id = if j < 8 {
                    flower
                } else if j == 8 && i % 4 == 0 {
                    "cortadera"
                } else {
                    "coiron"
                };
                let mut px = x + rng.range(-1., 1.);
                let pz = z + rng.range(-0.69, 0.69);
                let path = crate::terrain::path_x(pz);
                let clearance = 1.38 + 0.4 * (pz * 0.43).sin().powi(2);
                if (px - path).abs() < clearance {
                    px = path + (x - path).signum() * clearance + (px - x) * 0.08;
                }
                p.add(id, px, pz, rng.range(0., std::f32::consts::TAU));
            }
        }
        p
    }
}

pub struct Random(pub u32);
impl Random {
    pub fn range(&mut self, min: f32, max: f32) -> f32 {
        self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223);
        min + (max - min) * (self.0 as f32 / u32::MAX as f32)
    }
}

#[derive(Default)]
pub struct History {
    pub undo: VecDeque<Park>,
    pub redo: Vec<Park>,
}
impl History {
    pub fn record(&mut self, park: &Park) {
        if self.undo.len() >= 64 {
            self.undo.pop_front();
        }
        self.undo.push_back(park.clone());
        self.redo.clear();
    }
    pub fn step(&mut self, park: &mut Park, redo: bool) {
        if redo {
            if let Some(next) = self.redo.pop() {
                self.undo.push_back(std::mem::replace(park, next));
            }
        } else if let Some(prev) = self.undo.pop_back() {
            self.redo.push(std::mem::replace(park, prev));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn layout_roundtrip() {
        let catalog = Catalog::embedded();
        let demo = Park::demo();
        demo.validate(&catalog).unwrap();
        let data = serde_json::to_string(&demo).unwrap();
        assert_eq!(demo, serde_json::from_str(&data).unwrap());
        let legacy = serde_json::from_str::<Design>(&data).unwrap();
        assert_eq!(legacy.park, demo);
        assert_eq!(legacy.season, Season::Spring);
        let design = Design {
            park: demo,
            year: Some(3.),
            season: Season::Winter,
        };
        let restored: Design =
            serde_json::from_str(&serde_json::to_string(&design).unwrap()).unwrap();
        assert_eq!(restored.season, Season::Winter);
        assert_eq!(restored.year, Some(3.));
    }
    #[test]
    fn patch_at_edge_and_undo() {
        let mut p = Park::empty();
        let mut history = History::default();
        history.record(&p);
        p.patch(X, Z);
        p.validate(&Catalog::embedded()).unwrap();
        assert_eq!(p.items.len(), 12);
        assert!(p.items.iter().all(|i| i.x > X - 2. && i.z > Z - 2.));
        history.step(&mut p, false);
        assert!(p.items.is_empty());
        history.step(&mut p, true);
        assert_eq!(p.items.len(), 12);
    }
}
