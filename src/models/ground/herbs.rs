use super::*;

#[allow(clippy::too_many_arguments)]
pub(in super::super) fn flower(
    m: &mut Mesh,
    s: &Seasonal<'_>,
    h: f32,
    r: f32,
    year: f32,
    rng: &mut Random,
    leafiness: f32,
    bloom: Option<Color>,
) {
    use Head::*;
    let phase = rng.range(0., TAU);
    let cohorts = Cohorts::new(year, rng);
    let r = r * leafiness.sqrt();
    let h = h * leafiness;
    let y = UP * h;
    let kind = s.inflorescence;
    if s.floral_detail == crate::catalog::FloralDetail::Trumpet {
        super::corm::draw(m, s, h, r, phase, bloom, &cohorts);
        return;
    }
    if kind == Panicle {
        palmately_lobed(m, s, h, r, phase, bloom, &cohorts);
        return;
    }
    if matches!(kind, Rosette | Capitulum) {
        super::rosette::draw(m, s, h, r, phase, bloom, &cohorts);
        return;
    }
    let lateral = s.phyllotaxis != Phyllotaxis::Basal;
    let count = if matches!(kind, Lily | Orchid) && lateral {
        0
    } else {
        (s.crown_density * 23.).clamp(7., 48.) as usize
    };
    let fan = s.leaf_shape == LeafShape::Strap
        && (kind == Spike || (kind == Star && s.petals == Some(3)));
    let initial = count / 2;
    for i in 0..count {
        let born = cohorts.born(i, initial, count, 6.5);
        let extension = cohorts.extension(born, 0.92);
        if extension < 0.01 {
            continue;
        }
        let mut rng = cohorts.random(i);
        let t = if i == 0 { 0. } else { rng.range(0.06, 1.) };
        let y = y * extension;
        let r = r * extension;
        let d = radial(phase + GOLDEN_ANGLE * i as f32);
        let width = UP.cross(d) * r * s.leaf_scale;
        let c = shade(s.foliage, rng.range(0.77, 1.22));
        let reach = d * r * (1. - t * 0.71);
        if kind == Cyme && s.leaf_shape == LeafShape::Lobed {
            lyrate(
                m,
                Vec3::ZERO,
                reach + y * (0.13 + t * 0.49),
                width * 0.095,
                c,
            );
        } else if fan {
            // Sword leaves in flattened fans, fanning outward in two ranks.
            let plane = radial(phase + (i % 3) as f32 * TAU / 3.);
            let side = if i % 2 == 0 { 1. } else { -1. };
            let b = plane * r * 0.17;
            let tip = plane * r * side * (1. - t) + y * (0.25 + 0.48 * t);
            let mid = b.lerp(tip, 0.54) + y * 0.047;
            blade(m, b, mid, tip, plane * r * s.leaf_scale * 0.073, c);
        } else if kind == Raceme && s.leaf_shape == LeafShape::Oval {
            // Cistanthe forms a low mound of broad, succulent leaves.
            let tip = reach + y * (0.09 + t * 0.23);
            succulent_leaf(m, Vec3::ZERO, tip, width * 0.17, c);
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
        Raceme => (3, 3, 0.19),
        Star if s.flowers_per_cluster == Some(1) => (2, 1, 0.27),
        Star | Umbel => (2, 6, 0.17),
        Pouch => (3, 1, 0.2),
        Cup => (2, 3, 0.28),
        Orchid => (1, 5, 0.215),
        Spike => (2, 6, 0.156),
        Cyme => (3, 6, 0.118),
        _ => (4, 1, 0.28),
    };
    let n = s.flowers_per_cluster.unwrap_or(count).clamp(1, 15);
    let radius = (size * r * s.flower_scale).min(h * 0.24).min(r * 0.36);
    let stalk = 0.015 * r;
    let sparse = matches!(kind, Orchid | Spike | Star | Raceme);
    let span = if kind == Orchid { 0.4 } else { 0.32 };
    let core_color = s.flower_center.unwrap_or(POLLEN);
    let open = s.architecture == crate::catalog::Architecture::Open;
    // Alternate leafy, non-flowering shoots with the flowering stems.
    let shoots: usize = if kind == Lily && lateral {
        stems + 4
    } else {
        stems
    };
    for i in 0..shoots {
        let mut rng = cohorts.random(64 + i);
        let born = if i >= stems {
            cohorts.born(i - stems, 2, shoots - stems, 7.)
        } else if kind == Pouch {
            // The median upright stalk establishes the envelope.
            cohorts.born([1, 0, 2][i], 1, stems, 6.)
        } else {
            cohorts.born(i, 1, stems, 7.)
        };
        let extension = cohorts.extension(born, rng.range(1.0, 1.7));
        if extension < 0.01 {
            continue;
        }
        let crown_radius = r;
        let h = h * extension;
        let y = y * extension;
        let r = r * extension;
        let radius = radius * extension;
        let stalk = stalk * extension;
        let d = radial(phase + i as f32 * GOLDEN_ANGLE + rng.range(-0.15, 0.15));
        let reach = if stems == 1 {
            0.042
        } else {
            0.16 + i as f32 * 0.083
        };
        let mut tilt = if i >= stems {
            d * r * 0.69
        } else if kind == Lily && open {
            d * r * (reach + 0.12)
        } else if kind == Pouch {
            Vec3::X * (i as f32 - 1.) * r * 0.43 + Vec3::Z * r * 0.12
        } else {
            d * r * reach
        } * (0.36 + extension * 0.64);
        let foot = if kind == Lily {
            // Separated basal shoots emerging along the rhizome.
            d * crown_radius * if i >= stems { 0.39 } else { 0.14 }
        } else {
            Vec3::ZERO
        };
        tilt += foot * (1. - extension);
        let stem_h = if i >= stems {
            h * if open { 0.46 } else { 0.63 } * rng.range(0.81, 1.04)
        } else if kind == Pouch {
            h * [0.87, 1., 0.79][i]
        } else {
            h * (1. - i as f32 * rng.range(0.058, 0.093))
        };
        let top_margin = match kind {
            Cup => 1.32,
            Pouch => 0.39,
            Star | Umbel => 0.72,
            Orchid => 1.0,
            _ => 1.,
        };
        let z = if i >= stems {
            stem_h
        } else {
            stem_h - radius * top_margin
        };
        let bottom = if sparse && n > 1 {
            z - span * h
        } else {
            z - 0.11 * h
        };
        let end = UP * z + tilt;
        let base = if sparse {
            end * (bottom / z)
        } else if i >= stems {
            end
        } else {
            UP * bottom + tilt * 0.74
        };
        let c = s.scape.unwrap_or_else(|| shade(s.foliage, 1.14));
        let bloom = bloom.filter(|_| extension > 0.69);
        let scape = if kind == Raceme && bloom.is_none() {
            base * 0.62
        } else if sparse {
            end
        } else {
            base
        };
        if kind == Cyme {
            if let Some(color) = bloom {
                curled_cyme(m, s, end, d, radius, color);
            }
            continue;
        }
        if lateral || bloom.is_some() {
            limb(m, foot, scape, stalk, stalk * 0.72, 4, c);
        }
        if lateral {
            let whorl = kind == Orchid && s.phyllotaxis == Phyllotaxis::Whorled;
            if whorl {
                // Two small sheathing scales below the single whorl. The
                // blades expand independently of the solitary flower.
                for k in 0..2 {
                    let growth = cohorts.extension(1.2 + k as f32 * 2.4, 1.05);
                    if growth > 0. {
                        let at = foot.lerp(scape, 0.04 + k as f32 * 0.09);
                        let dir = radial(phase + k as f32 * GOLDEN_ANGLE);
                        let tip = at + (dir * r * 0.12 + y * 0.08) * growth;
                        let w = UP.cross(dir) * r * growth * 0.052;
                        blade(m, at, at.lerp(tip, 0.43), tip, w, shade(c, 0.81));
                    }
                }
            }
            let leaves = match kind {
                Raceme => 4,
                Lily if i >= stems => 7,
                Lily => (13. * s.crown_density).round().clamp(6., 20.) as usize,
                Orchid if whorl => {
                    if year < 2.5 {
                        2
                    } else {
                        3
                    }
                }
                Orchid => {
                    // A single leafy axis. Unfold additional stem leaves instead of
                    // adding a basal rosette as the plant matures.
                    let capacity = (17. * s.crown_density).round().clamp(5., 12.) as usize;
                    capacity.min(2 + (year.max(0.) * 0.8) as usize)
                }
                _ => 13,
            };
            for k in 0..leaves {
                let (rank, a) = node(k, s.phyllotaxis);
                let u = (rank + 1) as f32 / (node(leaves - 1, s.phyllotaxis).0 + 1) as f32;
                let b = if whorl {
                    foot.lerp(scape, 1. / 3.)
                } else {
                    foot.lerp(base, u * if kind == Raceme { 0.62 } else { 1. })
                };
                let dir = if i >= stems && k + 1 == leaves {
                    d
                } else {
                    radial(phase + a + i as f32)
                };
                let reach = if whorl {
                    if k == 2 {
                        cohorts.extension(2.4, 1.28)
                    } else {
                        1.
                    }
                } else if kind == Orchid {
                    // The lower stem leaves set the spread, with shorter blades
                    // above them as the stem approaches the flowering spike.
                    1. - 0.63 * k as f32 / (leaves - 1) as f32
                } else {
                    0.52 - 0.21 * u
                };
                let tip = b + dir * r * reach + y * 0.106;
                let w = UP.cross(dir) * s.leaf_scale * r * if whorl { reach * 0.24 } else { 0.114 };
                let color = shade(s.foliage, 0.85 + 0.32 * u);
                if kind == Lily {
                    twisted_leaf(m, b, tip, w * 0.65, color);
                } else if kind == Raceme && s.leaf_shape == LeafShape::Oval {
                    succulent_leaf(m, b, tip, w * 0.84, color);
                } else if m.close && s.leaf_shape == LeafShape::Lanceolate {
                    crate::models::leaves::blade(m, s, b, tip, w * 0.69, color);
                } else {
                    leaf(m, s.leaf_shape, b, tip, w, color);
                }
            }
        }
        if i >= stems {
            continue;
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
            } else if kind == Spike {
                0.062
            } else if kind == Raceme {
                0.14 + t * 0.36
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
            if kind == Raceme && n > 1 && j == 0 && i != 0 {
                bud(
                    m,
                    root,
                    root + UP * radius * 0.72,
                    radius * 0.32,
                    mix(c, color, 0.34),
                );
            } else if kind == Pouch {
                let front = radial(-1.25 + (i as f32 - 1.) * 0.7);
                super::macro_view::pouch(m, root, front, radius, color, core_color, m.close);
            } else {
                corolla(m, s, root, dir, radius, color);
            }
        }
    }
}

/// Rounded, fleshy leaf with a narrowing base and a thick underside.
fn succulent_leaf(m: &mut Mesh, b: Vec3, tip: Vec3, w: Vec3, c: Color) {
    let normal = (tip - b).cross(w).normalize_or(UP);
    let steps = if m.close { 14 } else { 5 };
    let mut previous = [b; 4];
    for i in 1..=steps {
        let t = i as f32 / steps as f32;
        let span = (t * TAU * 0.5).sin().max(0.).sqrt() * (0.32 + t);
        let mid = b.lerp(tip, t) + UP * w.length() * t * (1. - t) * 1.53;
        let rise = normal * (w.length() * span);
        let next = [
            mid - w * span,
            mid + rise * 0.14,
            mid + w * span,
            mid - rise * 0.27,
        ];
        let edges = if m.close { 4 } else { 2 };
        for j in 0..edges {
            let k = (j + 1) % 4;
            let tint = [1.08, 0.98, 0.85, 0.79][j] * (0.79 + t * 0.28);
            m.quad(previous[j], next[j], next[k], previous[k], shade(c, tint));
        }
        previous = next;
    }
}

/// Alstroemeria leaf bases turn through half a revolution. The wider,
/// distal part of the blade presents its lower surface to the sky.
fn twisted_leaf(m: &mut Mesh, b: Vec3, tip: Vec3, w: Vec3, color: Color) {
    let d = (tip - b).normalize();
    let steps = if m.close { 14 } else { 4 };
    let mut previous = [b; 3];
    for i in 1..=steps {
        let t = i as f32 / steps as f32;
        let rot = glam::Quat::from_axis_angle(d, TAU * 0.5 * (t * 2.4).min(1.));
        let span = (t * TAU * 0.5).sin().max(0.) * (0.32 + t * 1.65).min(1.);
        let edge = (rot * w) * span;
        let center = b.lerp(tip, t) + UP * w.length() * t * (1. - t) * 3.8;
        let fold = center - (rot * UP) * w.length() * 0.21 * span;
        let next = [center - edge, fold, center + edge];
        for j in 0..2 {
            m.quad(
                previous[j],
                next[j],
                next[j + 1],
                previous[j + 1],
                shade(color, 0.87 + j as f32 * 0.22),
            );
        }
        previous = next;
    }
}

/// A scorpioid cyme with open flowers on the back of the curve and buds
/// becoming progressively smaller toward the rolled tip.
/// Long petiole, separated basal lobes and a broad terminal lobe.
fn lyrate(m: &mut Mesh, base: Vec3, tip: Vec3, w: Vec3, c: Color) {
    let axis = tip - base;
    limb(
        m,
        base,
        tip,
        w.length() * 0.057,
        w.length() * 0.023,
        3,
        shade(c, 1.18),
    );
    for j in 0..4 {
        let start = base + axis * (0.31 + 0.125 * j as f32);
        for sign in [-1., 1.] {
            let end = start + w * (0.53 + 0.14 * j as f32) * sign + axis * 0.12;
            leaf(m, LeafShape::Round, start, end, axis * 0.051, c);
            if m.close {
                let hair = UP * w.length() * 0.064;
                m.tri(end, end - axis * 0.009, end + hair, shade(c, 1.51));
            }
        }
    }
    leaf(m, LeafShape::Round, base + axis * 0.72, tip, w * 0.82, c);
}

fn curled_cyme(m: &mut Mesh, s: &Seasonal<'_>, apex: Vec3, d: Vec3, r: f32, c: Color) {
    let stem = s.scape.unwrap_or(s.foliage);
    let n = s.flowers_per_cluster.unwrap_or(7).clamp(4, 12);
    let radius = r * 1.74;
    let pivot = apex - UP * radius;
    let mut last = pivot - d * radius;
    limb(m, Vec3::ZERO, last, 0.14 * r, 0.079 * r, 4, stem);
    for j in 0..4 {
        let origin = last * (0.25 + j as f32 * 0.152);
        let side = radial(j as f32 * GOLDEN_ANGLE);
        leaf(
            m,
            LeafShape::Oval,
            origin,
            origin + (side + UP * 0.67) * r * (2.5 - j as f32 * 0.36),
            UP.cross(side) * r * 0.44,
            s.foliage,
        );
    }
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

fn corolla(m: &mut Mesh, s: &Seasonal<'_>, root: Vec3, d: Vec3, r: f32, c: Color) {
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
        let phase = if matches!(kind, Orchid | Lily | Raceme) {
            0.
        } else {
            0.5
        };
        let (sin, cos) = ((j as f32 + phase) * TAU / n as f32).sin_cos();
        let outward = up * cos + side * sin;
        let across = side * cos - up * sin;
        let marked = kind == Lily && matches!(j, 1 | 5);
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
            * if kind == Lily {
                tepal_width(s, j)
            } else if lip {
                1.56
            } else {
                1.
            };
        if m.close {
            let p = super::macro_view::Petal {
                origin: root,
                outward: (outward + normal * depth * 0.73) * r,
                across: w,
                axis: normal * r,
                roll: depth
                    * if kind == Lily && j % 2 == 1 {
                        1.13
                    } else {
                        0.82
                    },
                width: 1.,
                pointed: matches!(kind, Star | Umbel | Orchid),
                marked,
                color: petal,
                throat: inner,
            };
            if kind == Lily {
                p.tepal::<5>(m, s, j);
            } else if kind == Orchid
                && j % 2 == 0
                && let Some(ink) = s.tepal_spot
            {
                p.veined_sepal::<5>(m, ink);
            } else {
                p.sample::<5>(m);
            }
            continue;
        }
        let outer = if kind == Orchid && j % 2 == 0 {
            s.tepal_spot.unwrap_or(petal)
        } else {
            mix(petal, [255, 246, 214], 0.27)
        };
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
            let mid_tone = if kind == Lily && j % 2 == 0 {
                s.tepal_spot.unwrap_or(petal)
            } else {
                petal
            };
            m.tri(fold, edge, rim, mid_tone);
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
    if kind == Orchid {
        let tip = root + (normal * 0.48 + up * 0.25) * r;
        limb(
            m,
            root,
            tip,
            r * 0.113,
            r * 0.092,
            if m.close { 6 } else { 3 },
            core,
        );
        bud(
            m,
            tip - normal * r * 0.1,
            tip + normal * r * 0.15,
            r * 0.117,
            c,
        );
        return;
    }
    let count = s.stamens.unwrap_or(n).min(if m.close { 48 } else { 12 });
    let pollen = s
        .anther
        .unwrap_or(if kind == Lily { [99, 51, 33] } else { POLLEN });
    for j in 0..count {
        let (sin, cos) = (TAU * j as f32 / count as f32).sin_cos();
        let outward = up * cos + side * sin;
        let anther = pistil
            + outward
                * r
                * if count > 12 {
                    0.17 + (j % 4) as f32 * 0.077
                } else {
                    0.21
                }
            + normal * r * if kind == Cyme { 0.42 } else { 0. };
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
            bud(m, end - edge, end + edge, r * 0.054, pollen);
            continue;
        }
        m.tri(root, anther - edge, anther + edge, pollen);
    }
    bud(m, root, pistil, r * 0.178, core);
}

/// Large pleated Gunnera leaves have toothed lobes and stout, separate petioles.
fn palmately_lobed(
    m: &mut Mesh,
    s: &Seasonal<'_>,
    h: f32,
    r: f32,
    phase: f32,
    bloom: Option<Color>,
    cohorts: &Cohorts,
) {
    if m.season == crate::catalog::Season::Winter && s.retention(m.season) < 0.2 {
        // Resting buds in place of miniature summer leaves.
        for i in 0..5 {
            let d = radial(phase + i as f32 * GOLDEN_ANGLE);
            let foot = d * r * 0.38;
            let top = foot + UP * h * (1.15 - i as f32 * 0.086);
            bud(m, foot, top, r * 0.157, s.bark);
            for k in 0..9 {
                let v = radial(phase + k as f32 * GOLDEN_ANGLE);
                let root = foot.lerp(top, k as f32 * 0.069);
                blade(
                    m,
                    root,
                    root + v * r * 0.166 + UP * h * 0.26,
                    top + v * r * 0.114,
                    UP.cross(v) * r * 0.062,
                    mix(s.bark, [235, 166, 141], k as f32 * 0.1),
                );
            }
        }
        return;
    }
    let leaves = (9. * s.crown_density).clamp(4., 15.) as usize;
    for i in 0..leaves {
        let born = cohorts.born(i, 3, leaves, 8.5);
        let extension = cohorts.extension(born, 1.2);
        if extension < 0.01 {
            continue;
        }
        let t = if i == 0 {
            0.
        } else if i == 1 {
            0.87
        } else {
            cohorts.random(i).range(0.22, 0.85)
        };
        let h = h * extension;
        let r = r * extension;
        let d = radial(phase + GOLDEN_ANGLE * i as f32);
        let base = d * r * (0.07 + t * 0.49) + UP * h * (0.88 - t * 0.54);
        let stalk = (r * 0.028).min(0.022);
        limb(m, Vec3::ZERO, base, stalk, stalk * 0.68, 6, s.bark);
        if m.close {
            for j in 0..43 {
                let v = radial(j as f32 * GOLDEN_ANGLE + phase);
                let u = UP.cross(v);
                let a = base * ((j as f32 + 0.45) / 43.) + v * stalk * 0.68;
                let tip = a + (v * 0.93 + UP * 0.43) * stalk;
                m.tri(
                    a - u * stalk * 0.4,
                    a + u * stalk * 0.4,
                    tip,
                    shade(s.bark, 1.23),
                );
                m.tri(a - UP * stalk * 0.31, a + UP * stalk * 0.31, tip, s.bark);
            }
        }
        let mut last = base;
        let color = shade(s.foliage, 1.1 - t * 0.27);
        let lobes = 5 + i % 3;
        let steps = if m.close { 12 } else { 4 };
        for j in 0..=lobes * steps {
            let a = TAU * j as f32 / (lobes * steps) as f32;
            let dir = d * a.cos() + UP.cross(d) * a.sin();
            let ridge = 1. - 0.29 * ((j % steps) as f32 * 2. / steps as f32 - 1.).abs();
            let outline = if j % 2 == 0 { 1. } else { 0.93 };
            let p = base
                + dir * r * 0.50 * s.leaf_scale.clamp(0.88, 1.13) * ridge * outline
                + UP * h * (0.117 * ridge * ridge - 0.17 * t * a.cos());
            if m.close && j % steps == steps / 2 {
                let vein = shade(s.foliage, 1.47);
                limb(m, base, p, r * 0.009, r * 0.0016, 4, vein);
                for sign in [-1., 1.] {
                    for k in 1..=4 {
                        let t = k as f32 * 0.18;
                        let start = base.lerp(p, t);
                        let end = base.lerp(p, t + 0.045) + UP.cross(dir) * sign * r * 0.065
                            - UP * h * 0.006;
                        limb(m, start, end, r * 0.004, r * 0.001, 3, vein);
                    }
                }
            }
            if j > 0 {
                m.tri(base, last, p, shade(color, 0.69 + 0.31 * ridge));
            }
            last = p;
        }
    }
    if let Some(c) = bloom {
        for i in 0..3 {
            let d = radial(phase + i as f32 * GOLDEN_ANGLE);
            let top = d * r * 0.36 + UP * h * 0.55;
            limb(
                m,
                Vec3::ZERO,
                top,
                (r * 0.028).min(0.022),
                r * 0.006,
                5,
                s.bark,
            );
            let n = if m.close { 84 } else { 21 };
            for j in 0..n {
                let t = j as f32 / n as f32;
                let axis = radial(j as f32 * GOLDEN_ANGLE + phase);
                let root = top * (0.21 + t * 0.79);
                let out = (axis + UP * 0.48) * r * (1. - t * 0.89) * 0.073;
                bud(
                    m,
                    root,
                    root + out,
                    r * 0.016,
                    mix(c, s.flower_center.unwrap_or(c), t),
                );
            }
        }
    }
}
