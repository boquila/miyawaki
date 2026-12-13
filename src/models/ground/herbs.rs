use super::*;

pub(in super::super) fn flower(
    m: &mut Mesh,
    s: &Species,
    h: f32,
    r: f32,
    rng: &mut Random,
    leafiness: f32,
    bloom: Option<Color>,
) {
    use Head::*;
    let phase = rng.range(0., TAU);
    let r = r * leafiness.sqrt();
    let h = h * leafiness;
    let y = UP * h;
    let kind = s.inflorescence;
    if kind == Panicle {
        palmately_lobed(m, s, h, r, phase, bloom);
        return;
    }
    let count = (s.crown_density * 23.).clamp(7., 48.) as usize;
    let lateral = s.phyllotaxis != Phyllotaxis::Basal;
    let fan = s.leaf_shape == LeafShape::Strap
        && (kind == Spike || (kind == Star && s.petals == Some(3)));
    for i in 0..count {
        let t = i as f32 / count as f32;
        let d = radial(phase + GOLDEN_ANGLE * i as f32);
        let width = UP.cross(d) * r * s.leaf_scale;
        let c = shade(s.foliage, rng.range(0.77, 1.22));
        let reach = d * r * (1. - t * 0.71);
        if fan {
            // Sword leaves in flattened fans, fanning outward in two ranks.
            let plane = radial(phase + (i % 3) as f32 * TAU / 3.);
            let side = if i % 2 == 0 { 1. } else { -1. };
            let b = plane * r * 0.17;
            let tip = plane * r * side * (1. - t) + y * (0.25 + 0.48 * t);
            let mid = b.lerp(tip, 0.54) + y * 0.047;
            blade(m, b, mid, tip, plane * r * s.leaf_scale * 0.073, c);
        } else if kind == Rosette {
            // Bromeliads have dense spirals of coarse, serrated strap leaves.
            let mid = reach * 0.57 + y * (0.14 + t * 0.22);
            let tip = reach + y * (rng.range(0.04, 0.12) + t * 0.43);
            blade(m, Vec3::ZERO, mid, tip, width * 0.13, c);
            for sign in [-1., 1.] {
                for j in 0..4 {
                    let u = (j as f32 + 0.2) * 0.23;
                    let tooth = mid.lerp(tip, u) + width * (0.13 * sign * (1. - u));
                    m.tri(
                        tooth,
                        tooth + (tip - mid) * 0.1,
                        tooth + width * sign * 0.043,
                        shade(c, 1.18),
                    );
                }
            }
        } else {
            let rise = match kind {
                Pouch => 0.17,
                Cup | Star => 0.47,
                _ => 0.34,
            };
            let tip = reach + y * (rng.range(0.04, 0.17) + rise * t);
            let shape = if kind == Pouch {
                LeafShape::Round
            } else {
                s.leaf_shape
            };
            leaf(m, shape, Vec3::ZERO, tip, width * 0.2, c);
        }
    }

    let (stems, count, size) = match kind {
        Lily => (3, 3, 0.24),
        Star if s.flowers_per_cluster == Some(1) => (2, 1, 0.27),
        Star | Umbel => (2, 6, 0.17),
        Pouch => (3, 1, 0.2),
        Cup => (2, 3, 0.28),
        Orchid => (1, 5, 0.215),
        Spike => (2, 6, 0.156),
        Cyme => (3, 6, 0.118),
        Rosette => (1, 11, 0.12),
        _ => (4, 1, 0.28),
    };
    let n = s.flowers_per_cluster.unwrap_or(count).clamp(1, 15);
    let radius = (size * r * s.flower_scale).min(h * 0.24).min(r * 0.36);
    let stalk = if kind == Rosette { 0.046 } else { 0.015 } * r;
    let sparse = matches!(kind, Orchid | Spike | Rosette | Star);
    let span = if kind == Orchid { 0.4 } else { 0.32 };
    let core_color = s.flower_center.unwrap_or(POLLEN);
    for i in 0..stems {
        let d = radial(phase + i as f32 * GOLDEN_ANGLE);
        let reach = if stems == 1 {
            0.042
        } else {
            0.16 + i as f32 * 0.083
        };
        let tilt = if kind == Pouch {
            Vec3::X * (i as f32 - 1.) * r * 0.43 + Vec3::Z * r * 0.12
        } else {
            d * r * reach
        };
        let stem_h = if kind == Pouch {
            h * [0.87, 1., 0.79][i as usize]
        } else {
            h * (1. - i as f32 * 0.076)
        };
        let top_margin = match kind {
            Cup => 1.32,
            Pouch => 0.39,
            Star | Umbel => 0.72,
            Orchid => 1.0,
            Rosette => 1.38,
            _ => 1.,
        };
        let z = stem_h - radius * top_margin;
        let bottom = if sparse && n > 1 {
            z - span * h
        } else {
            z - 0.11 * h
        };
        let base = UP * bottom + tilt * 0.74;
        let end = UP * z + tilt;
        let scape = if sparse { end } else { base };
        let c = s.scape.unwrap_or_else(|| shade(s.foliage, 1.14));
        if kind == Cyme {
            if let Some(color) = bloom {
                curled_cyme(m, s, end, d, radius, color);
            }
            continue;
        }
        if lateral || bloom.is_some() {
            limb(m, Vec3::ZERO, scape, stalk, stalk * 0.72, 4, c);
        }
        if lateral {
            let leaves = 13;
            for k in 0..leaves {
                let (rank, a) = node(k, s.phyllotaxis);
                let u = (rank + 1) as f32 / (node(leaves - 1, s.phyllotaxis).0 + 1) as f32;
                let b = base * u;
                let dir = radial(phase + a + i as f32);
                let tip = b + dir * r * (0.52 - 0.21 * u) + y * 0.106;
                let w = UP.cross(dir) * s.leaf_scale * r * 0.114;
                let color = shade(c, 0.74 + 0.28 * u);
                if m.close && s.leaf_shape == LeafShape::Lanceolate {
                    crate::models::leaves::blade(m, s, b, tip, w * 0.69, color);
                } else {
                    leaf(m, s.leaf_shape, b, tip, w, color);
                }
            }
        }
        let Some(color) = bloom else { continue };
        for j in 0..n {
            let t = j as f32 / n as f32;
            let turn = phase + i as f32 * GOLDEN_ANGLE + j as f32 * GOLDEN_ANGLE;
            let dir = radial(turn);
            let foot = if kind == Spike {
                let rank = j / 3;
                let level = rank as f32 / (n.div_ceil(3) as f32);
                let axil = end.lerp(base, level);
                if j % 3 == 0 {
                    // Leaflike bract subtending each whorl.
                    bud(
                        m,
                        axil - UP * radius * 0.81,
                        axil + UP * radius * 0.3,
                        radius * 0.58,
                        c,
                    );
                }
                axil
            } else if sparse {
                end.lerp(base, t)
            } else {
                base
            };
            let arm = if n == 1 {
                0.
            } else if kind == Rosette || kind == Spike {
                0.062
            } else if sparse {
                0.07 + 0.24 * t
            } else {
                0.24
            };
            let root = foot
                + dir * r * arm
                + if sparse {
                    Vec3::ZERO
                } else {
                    (end - base) * (1. - t * 0.41)
                };
            if root != foot {
                limb(m, foot, root, stalk * 0.69, stalk * 0.42, 3, c);
            }
            if kind == Pouch {
                let front = radial(-1.25 + (i as f32 - 1.) * 0.7);
                super::macro_view::pouch(m, root, front, radius, color, core_color, m.close);
            } else if kind == Rosette {
                let tip = root + (UP * 1.4 + dir * (0.76 + 0.9 * t)) * radius;
                limb(m, root, tip, radius * 0.25, radius * 0.028, 3, c);
                for k in 0..8 {
                    let d = radial(turn + k as f32 * GOLDEN_ANGLE);
                    let p = root.lerp(tip, k as f32 * 0.073);
                    let mouth = p + radius * (d * 0.98 + UP * 0.66);
                    let width = UP.cross(d) * radius * 0.49;
                    let rim = UP * radius * 0.29;
                    // Three flaring tepals and the open throat of a Puya tube.
                    let a = mouth + rim;
                    let b = mouth - width - rim;
                    let e = mouth + width - rim;
                    m.tri(p, a, b, color);
                    m.tri(p, b, e, shade(color, 0.8));
                    m.tri(p, e, a, shade(color, 1.18));
                    m.tri(a, b, e, shade(core_color, 0.85));
                }
            } else {
                corolla(m, s, root, dir, radius, color);
            }
        }
    }
}

/// A scorpioid cyme with open flowers on the back of the curve and buds
/// becoming progressively smaller toward the rolled tip.
fn curled_cyme(m: &mut Mesh, s: &Species, apex: Vec3, d: Vec3, r: f32, c: Color) {
    let stem = s.scape.unwrap_or(s.foliage);
    let n = s.flowers_per_cluster.unwrap_or(7).clamp(4, 12);
    let radius = r * 1.74;
    let pivot = apex - UP * radius;
    let mut last = pivot - d * radius;
    limb(m, Vec3::ZERO, last, 0.14 * r, 0.079 * r, 4, stem);
    for j in 0..n {
        let u = j as f32 / (n - 1) as f32;
        let angle = (u * 0.68 - 0.25) * TAU;
        let out = d * angle.sin() + UP * angle.cos();
        let root = pivot + out * radius * (1. - 0.36 * u);
        if j > 0 {
            limb(m, last, root, 0.094 * r, 0.081 * r, 3, stem);
        }
        if u < 0.7 {
            let dir = if j % 2 == 0 { UP.cross(d) } else { d };
            corolla(m, s, root, dir, r * (1. - u * 0.39), c);
        } else {
            bud(
                m,
                root,
                root + out * r * (1.24 - u),
                r * (0.57 - 0.39 * u),
                mix(c, stem, u * 0.73),
            );
        }
        last = root;
    }
}

fn corolla(m: &mut Mesh, s: &Species, root: Vec3, d: Vec3, r: f32, c: Color) {
    use Head::*;
    let kind = s.inflorescence;
    let n = s
        .petals
        .unwrap_or(if kind == Standard { 5 } else { 6 })
        .clamp(3, 12);
    let smaller_sepals = kind == Star && n == 3;
    let n = if kind == Orchid || smaller_sepals {
        6
    } else {
        n
    };
    let core = s.flower_center.unwrap_or(POLLEN);
    let (lift, depth, width) = match kind {
        Star | Umbel => (1.47, 0.19, if smaller_sepals { 0.58 } else { 0.32 }),
        Cyme => (1.3, 0.44, 0.53),
        Spike => (1.08, 0.33, 0.39),
        Cup => (1.47, 0.93, 0.48),
        Lily => (1., 0.46, 0.56),
        Orchid => (0.12, 0.26, 0.47),
        _ => (0.96, 0.39, 0.65),
    };
    let normal = (d + UP * lift).normalize();
    let side = UP.cross(d);
    let up = normal.cross(side);
    let pistil = root + normal * (depth + 0.16) * r;
    for j in 0..n {
        let phase = if kind == Orchid { 0. } else { 0.5 };
        let (sin, cos) = ((j as f32 + phase) * TAU / n as f32).sin_cos();
        let outward = up * cos + side * sin;
        let across = side * cos - up * sin;
        let marked = kind == Lily && (j == 0 || j + 1 == n);
        let lip = kind == Orchid && j == n / 2;
        let petal = if lip { core } else { c };
        let inner = if marked {
            core
        } else if kind == Star && s.flowers_per_cluster == Some(1) {
            mix(core, petal, 0.54)
        } else {
            shade(petal, 0.83)
        };
        let r = if smaller_sepals && j % 2 == 1 {
            r * 0.61
        } else {
            r
        };
        let mid = root + (outward * 0.64 + normal * depth * 0.81) * r;
        let tip = root + (outward + normal * depth) * r;
        let w = across
            * r
            * width
            * if marked {
                0.72
            } else if lip {
                1.56
            } else {
                1.
            };
        if m.close {
            super::macro_view::Petal {
                origin: root,
                outward: (outward + normal * depth * 0.73) * r,
                across: w,
                axis: normal * r,
                roll: depth * 0.82,
                width: 1.,
                pointed: matches!(kind, Star | Umbel | Orchid),
                marked,
                color: petal,
                throat: inner,
            }
            .sample::<5>(m);
            continue;
        }
        let outer = mix(petal, [255, 246, 214], 0.27);
        let notch = root.lerp(tip, 0.89);
        let fold = mid - normal * r * 0.069;
        for sign in [-1., 1.] {
            let edge = mid + w * sign;
            let rim = notch
                + w * sign
                    * if matches!(kind, Star | Umbel) && !smaller_sepals {
                        0.32
                    } else {
                        0.69
                    };
            m.tri(root, edge, fold, shade(inner, 1. + sign * 0.073));
            m.tri(fold, edge, rim, petal);
            m.tri(fold, rim, tip, outer);
        }
        if marked {
            // Contrasting nectar guides on the two upper Alstroemeria tepals.
            for k in [-0.46, 0., 0.46] {
                let p = mid + w * k + normal * r * 0.025;
                m.tri(
                    p - w * 0.11,
                    p + w * 0.11,
                    p.lerp(root, 0.48) + normal * r * 0.026,
                    [111, 34, 51],
                );
            }
        }
    }
    let count = s.stamens.unwrap_or(n).min(12);
    for j in 0..count {
        let (sin, cos) = (TAU * j as f32 / count as f32).sin_cos();
        let outward = up * cos + side * sin;
        let anther =
            pistil + outward * r * 0.21 + normal * r * if kind == Cyme { 0.42 } else { 0. };
        let edge = (side * cos - up * sin) * r * 0.066;
        if m.close {
            let end = anther + normal * r * if kind == Lily { 0.26 } else { 0.05 };
            limb(
                m,
                root,
                end,
                r * 0.026,
                r * 0.016,
                3,
                mix(core, [255, 249, 193], 0.68),
            );
            bud(
                m,
                end - edge,
                end + edge,
                r * 0.054,
                if kind == Lily { [99, 51, 33] } else { POLLEN },
            );
            continue;
        }
        m.tri(
            root,
            anther - edge,
            anther + edge,
            if kind == Lily { [99, 51, 33] } else { POLLEN },
        );
    }
    bud(m, root, pistil, r * 0.178, core);
}

/// Large pleated Gunnera leaves have toothed lobes and stout, separate petioles.
fn palmately_lobed(m: &mut Mesh, s: &Species, h: f32, r: f32, phase: f32, bloom: Option<Color>) {
    let leaves = (9. * s.crown_density).clamp(4., 15.) as usize;
    for i in 0..leaves {
        let t = i as f32 / leaves as f32;
        let d = radial(phase + GOLDEN_ANGLE * i as f32);
        let base = d * r * (0.07 + t * 0.49) + UP * h * (0.88 - t * 0.54);
        limb(m, Vec3::ZERO, base, r * 0.036, r * 0.019, 5, s.bark);
        let mut last = base;
        let color = shade(s.foliage, 1.1 - t * 0.27);
        for j in 0..=30 {
            let a = TAU * j as f32 / 30.;
            let dir = d * a.cos() + UP.cross(d) * a.sin();
            let ridge = if j % 5 == 0 { 1. } else { 0.76 };
            let outline = if j % 2 == 0 { 1. } else { 0.93 };
            let p = base
                + dir * r * 0.50 * s.leaf_scale.clamp(0.88, 1.13) * ridge * outline
                + UP * h * (if j % 5 == 0 { 0.118 } else { 0.061 } - 0.17 * t * a.cos());
            if j > 0 {
                m.tri(base, last, p, shade(color, 0.69 + 0.31 * ridge));
            }
            last = p;
        }
    }
    if let Some(c) = bloom {
        for i in 0..3 {
            let d = radial(phase + i as f32 * GOLDEN_ANGLE);
            bud(m, Vec3::ZERO, d * r * 0.36 + UP * h * 0.55, r * 0.093, c);
        }
    }
}
