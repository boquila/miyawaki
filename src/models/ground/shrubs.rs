use super::*;
use crate::catalog::{Architecture, FloralDetail};
use crate::models::shapes::crown;
use glam::vec3;

/// Each cane carries two lateral shoots and a leader. Keep branch networks
/// independent of flowering and defoliation so winter retains the same wood.
#[allow(clippy::too_many_arguments)]
pub(in super::super) fn shrub(
    m: &mut Mesh,
    s: &Seasonal<'_>,
    h: f32,
    r: f32,
    year: f32,
    rng: &mut Random,
    leafiness: f32,
    bloom: Option<Color>,
) {
    use Architecture::*;
    let phase = rng.range(0., TAU);
    let cohorts = Cohorts::new(year, rng);
    let y = UP * h;
    let twiggy = matches!(s.leaf_shape, LeafShape::Linear | LeafShape::Scale);
    let blade_ratio = s.growth.leaf_width_cm.map(|_| s.blade_ratio(0.));
    let (canes, base, fork, outward, mass) = match s.architecture {
        // Number of canes, basal spread, fork height, fork spread, clump size.
        MultiStem => (11, 0.22, 0.28, 0.46, 0.105),
        Open => (8, 0.11, 0.44, 0.32, 0.109),
        Layered => (9, 0.07, 0.41, 0.37, 0.153),
        Umbrella => (8, 0.05, 0.51, 0.29, 0.128),
        Standard => (10, 0.16, 0.275, 0.39, 0.156),
    };
    let initial = if s.architecture == MultiStem { 5 } else { 4 };
    let span = if s.architecture == Open { 8.6 } else { 7.8 };
    for i in 0..canes {
        let mut rng = cohorts.random(i);
        let born = cohorts.born(i, initial, canes, span);
        let extension = cohorts.extension(born, rng.range(1.6, 2.45));
        if extension < 0.01 {
            continue;
        }
        let angle = phase + GOLDEN_ANGLE * i as f32 + rng.range(-0.26, 0.26);
        let dir = radial(angle);
        // Nursery canes include one leader, one low arching cane and one
        // intermediate cane. Successive cohorts fill in between them.
        let t = match i {
            0 => 0.,
            1 => 0.88,
            2 => rng.range(0.44, 0.71),
            3 => rng.range(0.30, 0.48),
            // Sample height independently of azimuth. Tying the two
            // together puts all the low branches on one side of the bush.
            _ if i % 2 == 0 => rng.range(0.13, 0.46),
            _ => rng.range(0.46, 0.94),
        };
        let age = cohorts.extension(born, 6.);
        let w = r * 0.012 * extension.sqrt() * (0.66 + 0.45 * age);
        let axis = dir * r;
        let foot = axis * base;
        let y = y * extension;
        let spread = extension * (0.64 + 0.36 * age);
        let joint =
            foot.lerp(axis * outward * t.sqrt(), spread) + y * (fork - t * rng.range(0.07, 0.19));
        limb(m, foot, joint, w * 1.35, w * 0.76, 4, s.bark);
        let level = match s.architecture {
            Layered => 0.86 - (t * 3.).floor() * 0.19,
            Umbrella => 0.87 - t * 0.21,
            Open => 0.87 - t * 0.47,
            MultiStem => 0.87 - t * 0.41,
            _ => 0.88 - t * 0.52,
        };
        let reach = if i == 1 {
            0.797
        } else {
            0.19 + 0.60 * t.sqrt()
        };
        let top = if i == 0 {
            0.96
        } else {
            level + rng.range(-0.06, 0.035)
        };
        let end = foot.lerp(axis * reach, if i == 1 { 1. } else { spread }) + y * top;
        let elbow = joint.lerp(end, rng.range(0.48, 0.70))
            + UP.cross(axis) * spread * rng.range(-0.091, 0.091)
            + y * if s.architecture == Open { 0.10 } else { 0.018 };
        limb(m, joint, elbow, w * 0.82, w * 0.58, 4, s.bark);
        limb(m, elbow, end, w * 0.59, w * 0.14, 3, s.twig_color());
        for j in 0..3 {
            let mut rng = cohorts.random(16 + 3 * i + j);
            let delay = match j {
                0 => rng.range(0.78, 1.63),
                1 => 0.,
                _ => rng.range(2.34, 3.97),
            };
            let branch = if j == 1 {
                1.
            } else {
                cohorts.extension(born + delay, rng.range(1.4, 2.2))
            };
            if branch < 0.01 {
                continue;
            }
            let maturity = branch * extension;
            let crown_radius = r;
            let r = r * maturity;
            let y = y * branch;
            let sign = j as f32 - 1.;
            let a = angle
                + sign
                    * (0.44 + 0.56 * branch)
                    * if twiggy {
                        rng.range(0.24, 0.65)
                    } else {
                        rng.range(0.56, 1.17)
                    };
            let origin = if j == 1 {
                elbow
            } else if j == 2 {
                joint.lerp(elbow, rng.range(0.16, 0.46))
            } else {
                joint.lerp(foot, rng.range(0.08, 0.39))
            };
            let mut point = if j == 1 {
                end
            } else {
                let lateral = radial(a) * r * (reach - 0.04);
                let rise = match s.architecture {
                    Open => -0.145,
                    MultiStem if twiggy => -0.054,
                    MultiStem => -0.1,
                    Layered => -0.024,
                    _ => -0.115,
                };
                origin * (1. - maturity)
                    + lateral
                    + y * (top + rise + rng.range(-0.07, 0.02)).max(0.156)
            };
            if j != 1 {
                if i == 0 {
                    point += radial(a) * r * 0.31;
                }
                let radius = w * branch.sqrt();
                limb(
                    m,
                    origin,
                    point,
                    radius * 0.48,
                    radius * 0.11,
                    3,
                    s.twig_color(),
                );
            }
            let seed = rng.range(1., 1e8) as u32;
            let mut local = Random::new(seed);
            // Woody spines remain through winter. Model a longer central arm
            // flanked by the shorter laterals at each node.
            if s.thorn_count > 0 && maturity > 0.22 {
                for rank in [0.27, 0.61, 0.89] {
                    let b = origin.lerp(point, rank);
                    for j in 0..s.thorn_count.min(5) {
                        let deviation = j as f32 - (s.thorn_count.min(5) - 1) as f32 * 0.5;
                        let u = radial(a + 0.69 * deviation);
                        let d = (u * r * 0.19 - y * 0.041) * (1. - deviation.abs() * 0.22);
                        let edge = UP.cross(u) * r * 0.012;
                        m.tri(b - edge, b + edge, b + d, shade(s.bark, 1.57));
                    }
                }
            }

            // Small, dark clumps sit behind the individually modelled leaves.
            let t = local.range(0.44, 0.78);
            if leafiness > 0.15 && s.architecture != Open && !twiggy {
                let at = origin.lerp(point, t);
                let width = mass * r * leafiness;
                let rise = match s.architecture {
                    MultiStem => 0.086,
                    Layered | Umbrella => 0.051,
                    _ => 0.085,
                };
                let size = vec3(width, h * leafiness * rise * maturity, width);
                crown::<4>(
                    m,
                    &mut Random::new(seed),
                    at,
                    size,
                    shade(s.foliage, 0.71 + t * 0.29),
                );
            }
            // Complementary leaf spacing along lateral and terminal shoots.
            let compound = s.leaf_shape == LeafShape::Compound;

            let leaves = match s.leaf_shape {
                LeafShape::Compound => 4.,
                LeafShape::Linear | LeafShape::Scale => 18.,
                LeafShape::Spiny | LeafShape::Lobed => 6.,
                LeafShape::Heart => 8.,
                _ => 12.,
            };
            let capacity = (leaves * s.crown_density).round().clamp(1., 18.) as usize;
            let n = (capacity as f32 * leafiness * maturity * (0.76 + 0.24 * age)).ceil() as usize;
            let steps = node(capacity - 1, s.phyllotaxis).0 + 1;
            for k in 0..n {
                let (rank, rotation) = node(k, s.phyllotaxis);
                let progress = 1. - rank as f32 / steps as f32;
                let b = origin.lerp(point, progress);
                let d = radial(a + rotation + local.range(-0.11, 0.11));
                let length = (if compound { 0.37 } else { 0.24 }) * s.leaf_scale.sqrt();
                let dir = d * local.range(0.8, 1.14) * length.min(0.39);
                let c = shade(
                    s.foliage,
                    local.range(0.78, 1.28) * (0.85 + progress * 0.27),
                );
                if s.leaf_shape == LeafShape::Scale {
                    // Imbricate, sessile scales hugging the twig.
                    let mid = b + (point - origin) * 0.064 + dir * r * 0.26;
                    let side = UP.cross(d) * r * 0.048;
                    let tip = b + (point - origin) * 0.112 + dir * r * 0.46;
                    let tip = tip.with_y(tip.y.min(h));
                    m.tri(b - side, mid, tip, c);
                    m.tri(b + side, mid, tip, shade(c, 0.79));
                    m.tri(b - side, b + side, mid, c);
                    continue;
                }
                let tip = if twiggy {
                    b + dir * r * 0.77 + y * local.range(0.039, 0.136)
                } else {
                    b + dir * r + y * local.range(-0.064, 0.117)
                };
                let tip = (tip * vec3(1., 0., 1.)).clamp_length_max(crown_radius * 1.04)
                    + UP * tip.y.min(h * 1.004);
                let width = UP.cross(d) * r * length * if twiggy { 0.52 } else { 0.395 };
                if m.close {
                    // The dimensions describe the blade alone, excluding the petiole.
                    let blade_fraction = if s.petiole.is_some() { 0.8 } else { 1. };
                    let width = if let Some(ratio) = blade_ratio {
                        UP.cross(d) * tip.distance(b) * blade_fraction * ratio
                    } else {
                        width
                            * match s.leaf_shape {
                                LeafShape::Lanceolate => 0.63,
                                LeafShape::Linear | LeafShape::Needle => 0.26,
                                _ => 1.,
                            }
                    };
                    let root = if let Some(color) = s.petiole {
                        let joint = b.lerp(tip, 0.2);
                        let girth = width.length() * 0.047;
                        limb(m, b, joint, girth, girth * 0.8, 3, color);
                        joint
                    } else {
                        b
                    };
                    if compound {
                        crate::models::leaves::draw_compound(m, s, root, tip - root, width, c);
                    } else {
                        crate::models::leaves::blade(m, s, root, tip, width, c);
                    }
                    continue;
                }
                leaf(m, s.leaf_shape, b, tip, width, c);
                if s.apiculate && k < 5 {
                    let w = width * 0.073;
                    let offset = tip - b;
                    m.tri(tip - w, tip + w, tip + offset * 0.185, mix(c, s.bark, 0.39));
                }
                // A few exposed leaf margins carry teeth, retaining the mesh
                // budget on inner leaves.
                if s.leaf_teeth > 0
                    && k == 0
                    && matches!(s.leaf_shape, LeafShape::Oval | LeafShape::Lanceolate)
                {
                    let half = if s.leaf_shape == LeafShape::Lanceolate {
                        0.63
                    } else {
                        1.
                    };
                    let ridge = b.lerp(tip, if half == 1. { 0.56 } else { 0.43 })
                        + UP * width.length() * 0.55 * half;
                    let teeth = s.leaf_teeth.min(4);
                    for sign in [-1., 1.] {
                        let edge = ridge + width * half * sign;
                        for j in 0..teeth {
                            let start = edge.lerp(tip, j as f32 / teeth as f32);
                            let end = edge.lerp(tip, (j + 1) as f32 / teeth as f32);
                            m.tri(start, end, end + width * sign * 0.18, c);
                        }
                    }
                }
            }
            if let Some(color) = bloom
                && maturity > 0.83
                && (i != 0 || j != 1)
                && (j != 2 || i % 3 == 0)
            {
                let start = if s.inflorescence == Head::Pendant && s.petals == Some(4) {
                    origin.lerp(point, 0.8)
                } else {
                    point
                };
                let rad =
                    ((r * 0.076).min(h * 0.044) * s.flower_scale).min((h * 1.04 - start.y) / 3.7);
                let d = radial(a);
                cluster(m, s, start, d, rad, color);
            }
            if let Some(fruit) = s.fruit
                && maturity > 0.90
                && (j == 1 || (j == 0 && s.inflorescence != Head::Raceme))
            {
                let size = (r * 0.051).min(h * 0.031) * fruit.scale;
                let d = radial(a);
                if s.inflorescence == Head::Raceme {
                    // The hanging axis supports berries at successive nodes.
                    let end = point + (d * 2.8 - UP * 5.2) * size;
                    limb(m, point, end, size * 0.12, size * 0.07, 3, s.bark);
                    let n = s.flowers_per_cluster.unwrap_or(4).clamp(2, 5);
                    for k in 0..n {
                        let at = point.lerp(end, (k + 1) as f32 / n as f32);
                        let dir = radial(a + k as f32 * GOLDEN_ANGLE) - UP * 0.65;
                        crate::models::fruit::draw(m, fruit, at, dir, size, m.close);
                    }
                } else {
                    crate::models::fruit::draw(m, fruit, point, d - UP * 0.81, size, m.close);
                }
            }
        }
    }
}

fn cluster(m: &mut Mesh, s: &Seasonal<'_>, origin: Vec3, dir: Vec3, scale: f32, c: Color) {
    use Head::*;
    let axis = match s.inflorescence {
        _ if s.floral_detail == FloralDetail::Urn
            || s.thorn_count > 0 && s.inflorescence != Raceme =>
        {
            dir * 1.9 - UP * 0.62
        }
        Pendant if s.petals == Some(5) => dir * 2.45 - UP * 0.49,
        Pendant => dir * 0.9 - UP * 0.86,
        Raceme => dir * 0.9 - UP * 2.9,
        Spike => UP * 2.75 + dir * 0.49,
        _ => UP * 0.82 + dir * 0.74,
    };
    let default = match s.inflorescence {
        Raceme | Spike => 5,
        Tube => 3,
        _ => 1,
    };
    let n = s.flowers_per_cluster.unwrap_or(default).clamp(1, 8);
    let radius = scale * if n > 1 { 0.58 } else { 0.9 };
    let core = s.flower_center.unwrap_or(POLLEN);
    let end = origin + axis * scale;
    limb(m, origin, end, scale * 0.12, scale * 0.069, 3, s.foliage);
    let petal_count = s.petals.unwrap_or(5).min(9);
    if s.floral_detail == FloralDetail::Globe {
        let mut rng = Random::new(73);
        let center = end + UP * scale * 0.66;
        crown::<6>(m, &mut rng, center, Vec3::splat(scale * 1.19), c);
        for i in 0..n * 3 {
            let y = 2. * (i as f32 + 0.5) / (n * 3) as f32 - 1.;
            let d = radial(i as f32 * GOLDEN_ANGLE) * (1. - y * y).sqrt() + UP * y;
            let edge = d.cross(UP).normalize() * scale * 0.27;
            let p = center + d * scale;
            m.tri(p - edge, p + edge, center + d * scale * 1.34, core);
        }
        return;
    }
    if s.floral_detail == FloralDetail::Urn {
        let stem = end + dir * scale * 0.24 - UP * scale * 0.77;
        let rim = stem - UP * scale * 1.05;
        limb(m, end, stem, scale * 0.39, scale * 0.93, 6, c);
        limb(m, stem, rim, scale * 0.93, scale * 0.43, 6, core);
        rosette(
            m,
            rim,
            (dir * 0.32 - UP).normalize(),
            scale * 0.67,
            petal_count,
            c,
        );
        return;
    }
    if petal_count == 0 && s.stamens.is_some() {
        // The small flowers are read together as a golden tuft, without petals.
        for i in 0..s.stamens.unwrap_or(0).min(52) {
            let d = radial(i as f32 * GOLDEN_ANGLE);
            let tip = end
                + (d * (0.62 + (i % 6) as f32 * 0.153) + UP * (0.69 + (i % 4) as f32 * 0.21))
                    * scale;
            let w = UP.cross(d) * scale * 0.16;
            m.tri(
                origin.lerp(end, 0.76),
                tip - w,
                tip + w,
                if i % 2 == 0 { core } else { c },
            );
        }
        return;
    }
    for j in 0..n {
        let t = (j as f32 + 1.) / n as f32;
        let side = radial(j as f32 * GOLDEN_ANGLE);
        let d = if n > 1 { side } else { dir };
        let p = origin.lerp(end, t);
        match s.inflorescence {
            Pendant if petal_count == 5 => {
                let flower = p - UP * radius * 1.92;
                bud(m, p, flower, radius * 1.21, c);
                rosette(
                    m,
                    flower,
                    (d * 0.35 - UP).normalize(),
                    radius * 1.14,
                    petal_count,
                    core,
                );
            }
            Pendant => {
                if m.close {
                    lantern(m, s, p, d, radius, c);
                    continue;
                }
                let top = p + d * radius * 0.29;
                let neck = top - UP * radius * 0.86;
                let bowl = neck - UP * radius * 1.28;
                limb(m, p, neck, radius * 0.17, radius * 0.4, 4, c);
                // Recurved sepals around a pendant bell and projecting stamens.
                for k in 0..petal_count {
                    let e = radial(TAU * k as f32 / petal_count as f32);
                    let w = UP.cross(e) * radius * 0.36;
                    let root = neck + e * radius * 0.31;
                    let tip = neck + (e * 0.91 - UP * 0.62) * radius;
                    m.tri(root - w, root + w, tip, shade(c, 1.12));
                }
                bud(m, neck, bowl, radius * 0.61, s.flower_center.unwrap_or(c));
                bud(
                    m,
                    bowl + UP * radius * 0.33,
                    bowl - UP * radius * 0.48,
                    radius * 0.13,
                    c,
                );
            }
            Spike => {
                let end = p + (d * 0.78 + UP) * radius;
                bud(m, p, end, radius * 0.64, c);
                let wing = UP.cross(d) * radius * 0.41;
                m.tri(end - wing, end + wing, end + UP * radius * 0.49, core);
            }
            Tube => {
                let normal = (d + UP * 0.35).normalize();
                let tip = p + normal * radius * 2.3;
                limb(m, p, tip, radius * 0.24, radius * 0.46, 4, c);
                if s.floral_detail == FloralDetail::TwoLipped {
                    let w = UP.cross(d) * radius * 0.6;
                    let lip = tip + d * radius * 0.74 - UP * radius * 0.46;
                    m.quad(tip - w, lip - w, lip + w, tip + w, core);
                    m.tri(
                        tip - w,
                        tip + w,
                        tip + normal * radius * 0.72 + UP * radius * 0.58,
                        c,
                    );
                } else {
                    rosette(m, tip, normal, radius * 0.8, petal_count, core);
                }
            }
            Raceme => {
                let b = p + d * radius * 0.88 - UP * radius * 0.69;
                bud(m, p, b, radius * 0.74, c);
                if s.floral_detail == FloralDetail::Pea {
                    let w = UP.cross(d) * radius * 0.96;
                    let banner = b + d * radius * 0.61 + UP * radius * 0.96;
                    m.tri(b, banner - w, banner + w, c);
                    m.tri(
                        banner - w,
                        banner + w,
                        banner + UP * radius * 0.53,
                        shade(c, 1.19),
                    );
                    m.tri(b - w * 0.41, b + w * 0.41, b + d * radius * 1.08, core);
                } else {
                    m.tri(b, b + d * radius, b - UP * radius * 0.75, shade(c, 1.18));
                }
            }
            _ => {
                let normal = (UP * 0.87 + d).normalize();
                let tip = p + normal * radius * if s.inflorescence == Cup { 1.33 } else { 0.64 };
                bud(m, p, tip, 0.57 * radius, c);
                rosette(m, tip, normal, radius, petal_count, c);
                m.tri(
                    tip - d * radius * 0.3,
                    tip + UP.cross(d) * radius * 0.36,
                    tip + normal * radius * 0.51,
                    core,
                );
            }
        }
    }
}

fn rosette(m: &mut Mesh, p: Vec3, n: Vec3, r: f32, count: u8, c: Color) {
    let a = n.cross(UP).normalize_or_zero();
    let b = n.cross(a);
    for k in 0..count {
        let (sin, cos) = (TAU * k as f32 / count as f32).sin_cos();
        let tip = p + ((a * cos + b * sin) + n * 0.34) * r;
        let edge = (b * cos - a * sin) * r * 0.49;
        let mid = p.lerp(tip, 0.68);
        m.tri(p, mid - edge, mid + edge, c);
        m.tri(tip, mid - edge, mid + edge, shade(c, 1.13));
    }
}

/// The four-part pendant form has a red hypanthium, reflexed sepals,
/// a separate bell of petals, exserted stamens and a long central style.
fn lantern(m: &mut Mesh, s: &Seasonal<'_>, p: Vec3, d: Vec3, r: f32, c: Color) {
    let throat = p + (d * 0.19 - UP * 0.97) * r;
    let end = throat - UP * r * 1.04;
    let inner = s.flower_center.unwrap_or(c);
    limb(m, p, throat, r * 0.15, r * 0.38, 7, c);
    for j in 0..4 {
        let out = radial(j as f32 * TAU * 0.25);
        let side = UP.cross(out) * r;
        let base = throat + out * r * 0.28;
        let knee = throat + (out * 0.76 - UP * 0.51) * r;
        let tip = throat + (out * 1.11 - UP * 0.54) * r;
        for sign in [-1., 1.] {
            let edge = side * sign;
            m.quad(base, base + edge * 0.31, knee + edge * 0.2, knee, c);
            m.tri(knee, knee + edge * 0.2, tip, shade(c, 1.22));
            let skirt = end + out * r * 0.41;
            let mid = throat.lerp(end, 0.54) + out * r * 0.57;
            m.quad(base, base + edge * 0.33, mid + edge * 0.5, mid, inner);
            m.quad(
                mid,
                mid + edge * 0.5,
                skirt + edge * 0.47 + UP * r * 0.18,
                skirt,
                shade(inner, 1.18),
            );
        }
    }
    let count = s.stamens.unwrap_or(8).min(12);
    for i in 0..count {
        let out = radial(i as f32 * TAU / count as f32);
        let anther = end + (out * 0.37 - UP * (0.39 + 0.16 * (i % 2) as f32)) * r;
        limb(m, throat, anther, r * 0.029, r * 0.021, 3, c);
        bud(m, anther, anther - UP * r * 0.135, r * 0.065, POLLEN);
    }
    let style = end - UP * r * 0.87;
    limb(m, throat, style, r * 0.045, r * 0.035, 4, c);
    bud(m, style, style - UP * r * 0.14, r * 0.081, shade(c, 1.26));
}
