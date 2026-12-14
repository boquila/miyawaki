//! The study inset and the park share the same fruit morphology.
use super::shapes::{limb, mix, shade};
use crate::{
    catalog::{Fruit, FruitShape},
    mesh::Mesh,
};
use glam::Vec3 as V;
use std::f32::consts::TAU;

pub fn draw(m: &mut Mesh, fruit: &Fruit, base: V, direction: V, size: f32, study: bool) {
    let n = direction.normalize();
    let x = n.any_orthonormal_vector();
    let y = n.cross(x);
    let ray = |a: f32| x * a.cos() + y * a.sin();
    let c = fruit.color;
    let foot = base + n * size * 0.86;
    limb(m, base, foot, size * 0.086, size * 0.064, 5, [122, 100, 52]);
    if fruit.shape == FruitShape::Follicle || (fruit.shape == FruitShape::Pod && fruit.round) {
        // A single hanging follicle has a longitudinal seam and a projecting
        // style. A thick indehiscent pod stays closed and ends in a short point.
        let seam = fruit.shape == FruitShape::Follicle;
        let width = 1.16 * size;
        let length = width * fruit.aspect.unwrap_or(2.8);
        let (steps, sides) = if study { (18, 20) } else { (5, 6) };
        let across = n.cross(V::Z).normalize_or(x);
        let face = across.cross(n);
        let mut ring = [V::ZERO; 20];
        for (j, point) in ring[..sides].iter_mut().enumerate() {
            let (sin, cos) = (TAU * j as f32 / sides as f32).sin_cos();
            *point = (face * cos + across * sin) * if seam && j == 0 { 0.36 } else { 0.5 };
        }
        let mut prev = foot;
        let mut radius = 0.;
        for i in 1..=steps {
            let t = i as f32 / steps as f32;
            let center = foot + n * (length * t) + across * (width * t * (1. - t) * 0.57);
            let next = width * (4. * t * (1. - t)).powf(if seam { 0.39 } else { 0.56 });
            let mut a = prev + ring[0] * radius;
            let mut b = center + ring[0] * next;
            for j in 1..=sides {
                let d = prev + ring[j % sides] * radius;
                let e = center + ring[j % sides] * next;
                let tint = if seam && (j == 1 || j == sides) {
                    0.48
                } else {
                    0.89 + t * 0.25
                };
                m.quad(a, b, e, d, shade(c, tint));
                (a, b) = (d, e);
            }
            prev = center;
            radius = next;
        }
        let end = prev + (n - across * 0.41) * width * if seam { 0.84 } else { 0.21 };
        limb(m, prev, end, width * 0.064, width * 0.012, 4, c);
        return;
    }
    if fruit.shape == FruitShape::Pod {
        // A flattened legume. Bend the centreline in its blade plane, then
        // undulate the two broad faces over individual seed positions.
        let across = n.cross(V::Z).normalize_or(x);
        let face = across.cross(n);
        let steps = if study { 48 } else { 12 };
        let mut previous = [foot; 4];
        for i in 1..=steps {
            let t = i as f32 / steps as f32;
            let turn = t * 1.72;
            let pivot = foot + (n * turn.sin() + across * (1. - turn.cos())) * size * 2.9;
            let swell = (4. * t * (1. - t)).powf(0.39);
            let edge = (across * turn.cos() - n * turn.sin()) * size * 0.39 * swell;
            let belly = face * size * swell * (0.13 + 0.048 * (t * TAU * 8.).cos());
            let next = [pivot + edge, pivot + belly, pivot - edge, pivot - belly];
            for j in 0..4 {
                let k = (j + 1) % 4;
                m.quad(
                    previous[j],
                    previous[k],
                    next[k],
                    next[j],
                    shade(c, if j % 2 == 0 { 1.05 } else { 0.91 }),
                );
            }
            previous = next;
        }
        return;
    }
    if fruit.shape == FruitShape::Follicles {
        // Five woody boat-shaped follicles. A recessed seam separates
        // the raised lips of each open chamber.
        let dark = shade(c, 0.42);
        for j in 0..5 {
            let axis = ray(j as f32 * TAU / 5.) * size;
            let w = n.cross(axis);
            let length = 1.15 + 0.07 * (j as f32 * 2.4).cos();
            let steps = if study { 15 } else { 4 };
            for side in [-1., 1.] {
                let mut prev = [foot; 5];
                for i in 1..=steps {
                    let t = i as f32 / steps as f32;
                    let swell = (4. * t * (1. - t)).sqrt();
                    let mid = foot + axis * length * t + n * size * (0.66 * t * t - 0.09 * swell);
                    let up = n * size * swell;
                    let across = w * side * swell;
                    let next = [
                        mid,
                        mid + across * 0.095 + up * 0.36,
                        mid + across * 0.16 + up * 0.37,
                        mid + across * 0.35 + up * 0.14,
                        mid - up * 0.21,
                    ];
                    let colors = [dark, mix(c, [254, 205, 127], 0.64), c, shade(c, 0.84)];
                    for (k, color) in colors.into_iter().enumerate() {
                        m.quad(prev[k], next[k], next[k + 1], prev[k + 1], color);
                    }
                    prev = next;
                }
            }
        }
        return;
    }
    let round = fruit.round || matches!(fruit.shape, FruitShape::Berry | FruitShape::Nut);
    let half = fruit
        .aspect
        .map_or(if round { 0.91 } else { 1.19 }, |aspect| {
            aspect * if round { 0.94 } else { 0.74 }
        });
    let center = foot + n * half * size;
    let (steps, slices) = if study { (16, 24) } else { (4, 6) };
    for j in 0..slices {
        let a = ray(TAU * j as f32 / slices as f32);
        let b = ray(TAU * (j + 1) as f32 / slices as f32);
        let point = |i: usize, d: V| {
            let (r, h) = (TAU * 0.5 * i as f32 / steps as f32).sin_cos();
            center + (n * (half * h) + d * r * if round { 0.94 } else { 0.74 - 0.09 * h }) * size
        };
        for i in 0..steps {
            let tint = if a.dot(V::X) > 0.42 && i == steps / 2 + 1 {
                mix(c, [255, 246, 227], 0.27)
            } else {
                shade(c, 0.75 + 0.4 * i as f32 / steps as f32)
            };
            m.quad(
                point(i, a),
                point(i, b),
                point(i + 1, b),
                point(i + 1, a),
                tint,
            );
        }
    }
    if fruit.shape == FruitShape::Nut {
        let tip = center + n * half * size;
        limb(
            m,
            tip,
            tip + n * size * 0.14,
            size * 0.14,
            size * 0.04,
            5,
            shade(c, 1.42),
        );
    }
    // Persistent calyx at the distal pole of selected berries.
    if fruit.calyx {
        let p = center + n * half * size;
        for i in 0..4 {
            let d = ray(i as f32 * TAU * 0.25) * size;
            let w = n.cross(d) * 0.19;
            m.tri(p - w, p + w, p + d * 0.32 + n * size * 0.25, shade(c, 0.68));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::{Catalog, Season};

    #[test]
    fn tree_fruits_use_species_specific_forms_and_seasons() {
        let c = Catalog::embedded();
        for (id, season, shape) in [
            ("espino", Season::Summer, FruitShape::Pod),
            ("notro", Season::Autumn, FruitShape::Follicle),
            ("avellano", Season::Autumn, FruitShape::Nut),
            ("canelo", Season::Autumn, FruitShape::Berry),
        ] {
            let s = c.get(id).unwrap();
            let fruit = s.fruit_at(season, 10.).unwrap();
            assert_eq!(fruit.shape, shape);
            assert!(s.fruit_at(season, 0.).is_none());
            assert!(s.fruit_at(Season::Winter, 10.).is_none());
        }
        assert!(c.get("espino").unwrap().fruit.as_ref().unwrap().round);
        assert!(!c.get("algarrobo").unwrap().fruit.as_ref().unwrap().round);
        assert!(
            c.get("avellano")
                .unwrap()
                .fruit_at(Season::Autumn, 4.)
                .is_none()
        );
    }

    #[test]
    fn fruit_aspect_changes_length_in_the_park_and_study() {
        let c = Catalog::embedded();
        let mut f = c.get("canelo").unwrap().fruit.clone().unwrap();
        let length = |f: &Fruit, study| {
            let mut mesh = Mesh::default();
            draw(&mut mesh, f, V::ZERO, V::Y, 1., study);
            mesh.vertices.iter().map(|v| v[1]).fold(0., f32::max) - 0.86
        };
        for study in [false, true] {
            f.aspect = Some(1.);
            let round = length(&f, study);
            f.aspect = Some(2.);
            assert!((length(&f, study) - 2. * round).abs() < 0.001);
        }
    }
}
