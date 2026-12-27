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

/// Visual treatment only. Soil and irrigation belong to the separate care model.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[repr(i32)]
pub enum GroundCover {
    #[default]
    Meadow = 0,
    Woodland = 1,
    Dry = 2,
}

impl GroundCover {
    fn is_default(&self) -> bool {
        *self == Self::Meadow
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Meadow => "Meadow",
            Self::Woodland => "Woodland",
            Self::Dry => "Dry ground",
        }
    }
}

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
#[serde(from = "SavedPark")]
pub struct Park {
    pub name: String,
    #[serde(skip_serializing_if = "GroundCover::is_default")]
    pub ground_cover: GroundCover,
    pub surfaces: Vec<crate::terrain::garden::Surface>,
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

// Read old JSON and RON once at the file boundary. The editor, history,
// renderer and new files all use the same editable paths and ponds.
#[derive(Deserialize)]
struct SavedPark {
    name: String,
    #[serde(default)]
    ground_cover: GroundCover,
    items: Vec<Item>,
    #[serde(default)]
    surfaces: Vec<crate::terrain::garden::Surface>,
    #[serde(default)]
    garden: crate::terrain::presets::LegacyGarden,
    #[serde(default)]
    path: bool,
    #[serde(default)]
    care: crate::establishment::Care,
    #[serde(default)]
    pricing: crate::budget::Pricing,
    #[serde(default)]
    prior_care: Option<crate::establishment::Care>,
    #[serde(default)]
    site: crate::planting::Site,
    #[serde(default)]
    patches: Vec<crate::planting::Patch>,
}

impl From<SavedPark> for Park {
    fn from(p: SavedPark) -> Self {
        let surfaces = if p.surfaces.is_empty() && p.site.check().is_ok() {
            crate::terrain::presets::legacy(p.garden, p.path, p.site)
        } else {
            p.surfaces
        };
        Self {
            name: p.name,
            ground_cover: p.ground_cover,
            items: p.items,
            surfaces,
            care: p.care,
            pricing: p.pricing,
            prior_care: p.prior_care,
            site: p.site,
            patches: p.patches,
        }
    }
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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub view: Option<DesignView>,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
pub struct DesignView {
    pub yaw: f32,
    pub tilt: f32,
    #[serde(default)]
    pub daylight: crate::mesh::Daylight,
    pub people: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub people_pose: Option<PeoplePose>,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
pub struct PeoplePose {
    pub position: [f32; 3],
    pub yaw: f32,
}

impl Park {
    pub fn empty() -> Self {
        Self {
            name: "Untitled park".into(),
            ground_cover: GroundCover::default(),
            surfaces: vec![],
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
        crate::terrain::garden::validate(&self.surfaces, self.site)?;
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
    #[cfg(test)]
    pub fn demo() -> Self {
        serde_json::from_str::<Design>(include_str!("../data/scenarios/native.json"))
            .unwrap()
            .park
    }
}

pub struct Random(pub u32);
impl Random {
    pub fn range(&mut self, min: f32, max: f32) -> f32 {
        self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223);
        min + (max - min) * (self.0 as f32 / u32::MAX as f32)
    }
}

// Park edits keep the live view. A switch of designs can attach extra
// session state so undo and redo also restore each design's own view.
pub struct Entry<V> {
    pub park: Park,
    pub view: Option<V>,
}

pub struct History<V> {
    pub undo: VecDeque<Entry<V>>,
    pub redo: Vec<Entry<V>>,
}

impl<V> Default for History<V> {
    fn default() -> Self {
        Self {
            undo: VecDeque::new(),
            redo: Vec::new(),
        }
    }
}

impl<V> History<V> {
    pub fn record(&mut self, park: &Park) {
        self.push(park, None);
    }

    pub fn push(&mut self, park: &Park, view: Option<V>) {
        if self.undo.len() >= 64 {
            self.undo.pop_front();
        }
        self.undo.push_back(Entry {
            park: park.clone(),
            view,
        });
        self.redo.clear();
    }

    pub fn step(&mut self, park: &mut Park, redo: bool, view: Option<V>) -> Option<V> {
        let next = if redo {
            self.redo.pop()
        } else {
            self.undo.pop_back()
        }?;
        let current = Entry {
            park: std::mem::replace(park, next.park),
            view,
        };
        if redo {
            self.undo.push_back(current);
        } else {
            self.redo.push(current);
        }
        next.view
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
            view: None,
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
        let mut history = History::<()>::default();
        history.record(&p);
        p.patch(X, Z);
        p.validate(&Catalog::embedded()).unwrap();
        assert_eq!(p.items.len(), 12);
        assert!(p.items.iter().all(|i| i.x > X - 2. && i.z > Z - 2.));
        history.step(&mut p, false, None);
        assert!(p.items.is_empty());
        history.step(&mut p, true, None);
        assert_eq!(p.items.len(), 12);
    }
}
