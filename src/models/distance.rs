//! Mid-distance models retain branching habit and loose clusters at a fraction
//! of the cost of individual leaves. The far silhouette lives in landscape.rs.
use super::{seasonal_colors, shapes::*};
use crate::{
    catalog::{Architecture, Form, Group, Species},
    mesh::Mesh,
};
use glam::{Vec3, vec3};
use std::f32::consts::TAU;

pub fn middle(m: &mut Mesh, base: Vec3, s: &Species, year: f32, seed: u32) {
    let mut rng = Random::new(seed);
    let (h, d) = s.size(year);
    let r = d * 0.5;
    let y = Vec3::Y * h;
    let (leaf, accent) = seasonal_colors(s, m.season);
    let retention = s.retention(m.season);
    let flower = s.flower_color().filter(|_| s.bloom.contains(&m.season));
    let phase = rng.range(0., TAU);
    if s.group == Group::Flower || s.form == Form::Palm {
        let palm = s.form == Form::Palm;
        let start = if palm { base + y * 0.15 } else { base };
        if palm {
            limb(m, base, start, r * 0.18, r * 0.22, 5, s.bark);
        }
        for j in 0..15 {
            let a = phase + j as f32 * 2.4;
            let u = radial(a) * r;
            let v = u.cross(Vec3::Y) * if palm { 0.12 } else { 0.065 };
            let t = (j as f32 + 1.) / 15.;
            let tip = base + u * t + y * (1. - t * 0.72) * retention;
            let mid = start.lerp(tip, 0.54) + y * 0.17 * retention;
            m.tri(start, mid + v, mid - v, leaf);
            m.tri(mid + v, mid - v, tip, accent);
            if let Some(col) = flower
                && j < 5
            {
                let q = base + u * 0.45 + y * (1. - 0.07 * j as f32);
                m.tri(start - v * 0.26, start + v * 0.26, q, leaf);
                crown::<3>(m, &mut rng, q, vec3(r * 0.16, h * 0.068, r * 0.16), col);
            }
        }
        return;
    }
    let tree = s.group == Group::Tree;
    let cone = matches!(s.form, Form::Whorled | Form::Column | Form::Conifer);
    let umbrella = s.architecture == Architecture::Umbrella;
    let fork = if tree && s.architecture != Architecture::MultiStem {
        0.26
    } else {
        0.03
    };
    let pivot = base + y * fork;
    let thickness = (r * 0.05).min(h * 0.042);
    if tree {
        limb(m, base, pivot, thickness * 1.35, thickness, 5, s.bark);
    }
    let low = if !tree {
        0.32
    } else if umbrella {
        0.69
    } else if cone {
        0.38
    } else {
        0.51
    };
    let count = if cone { 10 } else { 7 };
    for j in 0..count {
        let t = j as f32 / (count - 1) as f32;
        let u = radial(phase + j as f32 * 2.4);
        let spread = if cone { 1. - t * 0.91 } else { 1. - t.powi(4) };
        let extent = if umbrella {
            0.15
        } else if cone {
            0.16
        } else {
            0.26
        };
        let tip =
            base + u * r * spread * rng.range(0.47, 0.64) + y * (low + (1. - extent - low) * t);
        let origin = if cone {
            pivot.lerp(base + y * 0.74, t)
        } else {
            pivot
        };
        if cone && j == 0 {
            limb(
                m,
                pivot,
                base + y * 0.88,
                thickness,
                thickness * 0.18,
                4,
                s.bark,
            );
        }
        limb(
            m,
            origin,
            tip,
            thickness * 0.68,
            thickness * 0.19,
            3,
            s.bark,
        );
        let w = if cone { r * (0.5 - 0.31 * t) } else { r * 0.52 };
        let color = mix(leaf, accent, rng.range(0., 0.43));
        let size = vec3(w, h * extent, w) * retention.sqrt();
        crown::<4>(m, &mut rng, tip, size, color);
        if s.form == Form::Weeping {
            for k in 0..6 {
                let edge = radial(phase + k as f32) * w;
                let end = tip + edge - y * rng.range(0.18, 0.46);
                m.tri(tip, tip + edge, end, leaf);
            }
        }
        if let Some(col) = flower {
            let at = tip + u * w * 0.83;
            crown::<3>(m, &mut rng, at, Vec3::splat(w * 0.17), col);
        }
    }
}
