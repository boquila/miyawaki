//! Choose detail by visible ground extent. Never turn a large rule into
//! hundreds of thousands of full procedural meshes or undo records.
use crate::{
    camera::Camera,
    catalog::{Catalog, Form, Group},
    mesh::{Mesh, Scene},
    models,
    planting::{Plan, Plant, Site},
};
use glam::{Vec3, vec3};
use std::f32::consts::TAU;

#[derive(Clone, Copy, PartialEq, Default)]
pub struct Scope {
    pub center: Vec3,
    pub radius: f32,
    pub walk: bool,
    pub near: bool,
}
impl Scope {
    pub fn new(cam: Camera, r: egui::Rect, site: Site, count: usize) -> Self {
        let near = cam.walk || cam.zoom >= 1.6;
        if count <= 180 && site.scale() == 1. && !near {
            return Self::default();
        }
        let radius = if cam.walk {
            100.
        } else {
            let h = cam.height(r);
            let span = 0.5 * h * r.aspect_ratio().hypot(1. / cam.tilt.sin()) + 12. / cam.tilt.tan();
            (span * 1.12 + 5.).log2().ceil().exp2()
        };
        let step = if near {
            2.
        } else {
            (radius / 15.).clamp(2., 40.)
        };
        let center = vec3(
            (cam.focus.x / step).round(),
            0.,
            (cam.focus.z / step).round(),
        ) * step;
        Self {
            center,
            radius,
            walk: cam.walk,
            near,
        }
    }
}
// Reserve detail for each stratum so a bed of flowers cannot crowd out trees.
#[derive(Default)]
pub(crate) struct DetailBudget([usize; 3]);
impl DetailBudget {
    pub fn take(&mut self, group: Group, distance_sq: f32) -> bool {
        let (index, limit, reach) = match group {
            Group::Tree => (0, 4, 9.0_f32),
            Group::Shrub => (1, 4, 6.0),
            Group::Flower => (2, 6, 5.0),
        };
        if self.0[index] >= limit || distance_sq > reach * reach {
            return false;
        }
        self.0[index] += 1;
        true
    }
}
impl Scene {
    pub fn populate(&mut self, plan: &Plan, cat: &Catalog, year: f32) {
        let scope = self.scope;
        if self.site.scale() > 1. || scope.walk {
            self.shadow_extent = if scope.walk {
                38.
            } else {
                scope
                    .radius
                    .min(self.site.x().hypot(self.site.z()) + scope.center.length() + 8.)
                    .max(19.)
            };
            self.shadow_center = scope.center;
        }
        let mut visible: Vec<_> = plan
            .plants
            .iter()
            .filter_map(|plant| {
                let d =
                    (plant.at[0] - scope.center.x).powi(2) + (plant.at[1] - scope.center.z).powi(2);
                (scope.radius == 0. || d <= scope.radius.powi(2)).then_some((d, *plant))
            })
            .collect();
        let detailed = if scope.walk || scope.radius <= 64. {
            165
        } else {
            0
        };
        let medium = if scope.walk || scope.radius <= 128. {
            1200
        } else {
            0
        };
        let k = medium.min(visible.len());
        if k > 0 {
            if k < visible.len() {
                visible.select_nth_unstable_by(k, |a, b| a.0.total_cmp(&b.0));
            }
            visible[..k].sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
        }
        // Keep sparse trees and shrubs in mixed landscapes even when a meadow
        // or a high density grove has hundreds of thousands of individuals.
        let mut totals = vec![0usize; plan.counts.len()];
        for (_, plant) in &visible {
            totals[plant.patch] += 1;
        }
        let min_share = 20000 / totals.len().max(1);
        let retain = (20_000. / visible.len().max(1) as f32).min(1.);
        let fractions: Vec<_> = totals
            .iter()
            .map(|n| (min_share as f32 / (*n).max(1) as f32 + retain).min(1.))
            .collect();
        let mut budget = DetailBudget::default();
        for (index, (d, plant)) in visible.into_iter().enumerate() {
            let close = scope.radius == 0. || (index < detailed && (!scope.walk || d < 12. * 12.));
            let mid = index < medium && (!scope.walk || d < 34. * 34.);
            if !mid && !close && (plant.seed as f32 / u32::MAX as f32) > fractions[plant.patch] {
                self.sampled = true;
                continue;
            }
            let start = self.mesh.vertices.len();
            if close {
                self.mesh.close = scope.near && budget.take(cat.plants[plant.species].group, d);
                self.mesh.item(&plant.item(cat), cat, year);
                self.mesh.close = false;
            } else {
                proxy(&mut self.mesh, plant, cat, year, mid);
            }
            self.items.push(start..self.mesh.vertices.len());
            self.generated.push(plant);
        }
    }
}

fn proxy(m: &mut Mesh, plant: Plant, cat: &Catalog, year: f32, mid: bool) {
    let s = &cat.plants[plant.species];
    let (h, w) = s.size(year);
    let base = vec3(plant.at[0], 0., plant.at[1]);
    let r = w * 0.5;
    if mid && s.retention(m.season) > 0. {
        models::middle(m, base, s, year, plant.seed);
        return;
    }
    let (leaf, accent) = models::seasonal_colors(s, m.season);
    let retention = s.retention(m.season);
    let tree = s.group == Group::Tree;
    let cone = matches!(s.form, Form::Whorled | Form::Column | Form::Conifer);
    let crown = if tree {
        if cone { 0.44 } else { 0.70 }
    } else {
        0.45
    };
    let y = Vec3::Y * h;
    let angle = plant.seed as f32 * TAU / u32::MAX as f32;
    let dir = |a: f32| vec3(a.cos(), 0., a.sin());
    let a = dir(angle);
    let b = a.cross(Vec3::Y);
    let trunk = r * 0.065;
    if tree {
        for axis in [a, b] {
            m.tri(
                base - axis * trunk,
                base + axis * trunk,
                base + y * 0.84,
                s.bark,
            );
        }
    }
    if retention == 0. && s.group == Group::Flower {
        m.tri(
            base - a * r * 0.25,
            base + b * r * 0.1,
            base + y * 0.08,
            leaf,
        );
        return;
    }
    if retention == 0. {
        for i in 0..if mid { 9 } else { 3 } {
            let t = i as f32;
            let shoot = dir(angle + t * 2.4);
            let root = base + y * (0.16 + t * 0.058);
            let tip = root + y * 0.35 + shoot * r * (1. - t * 0.055);
            m.tri(root - b * trunk, root + b * trunk, tip, s.bark);
            if mid {
                let fork = root.lerp(tip, 0.54);
                m.tri(
                    fork - shoot * trunk * 0.44,
                    fork + shoot * trunk * 0.44,
                    fork + y * 0.24,
                    s.bark,
                );
            }
        }
        return;
    }
    let rad = r * (0.5 + 0.5 * retention);
    let sides = 4;
    let top = base + y * if tree { 1. } else { retention.max(0.28) };
    let bot = base + y * if tree && !cone { 0.3 } else { 0. };
    let center = bot.lerp(top, if tree && !cone { 0.52 } else { crown });
    let bloom = s.flower_color().filter(|_| s.bloom.contains(&m.season));
    for j in 0..sides {
        let pt = |k: i32| dir(angle + TAU * k as f32 / sides as f32) * rad;
        let u = pt(j);
        let v = pt(j + 1);
        let tint = if j % 3 == 0 { accent } else { leaf };
        m.tri(bot, center + u, center + v, leaf);
        let tip = if s.group == Group::Flower && j % 2 == 0 {
            bloom.unwrap_or(tint)
        } else {
            tint
        };
        m.tri(center + u, center + v, top, tip);
    }
}
