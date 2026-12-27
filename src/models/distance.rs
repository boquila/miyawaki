//! Middle and far meshes share a growth profile. Keep the low-cost forms
//! allocation-free because the largest site draws thousands per frame.
use super::shapes::*;
use crate::{
    catalog::{Architecture, Form, Group, Inflorescence, LeafShape, Species},
    mesh::{Material, Mesh},
};
use glam::{Vec3, vec3};
use std::f32::consts::TAU;

const GOLDEN: f32 = 2.399963;
const UP: Vec3 = Vec3::Y;

struct Proxy<'a> {
    s: &'a Species,
    base: Vec3,
    y: Vec3,
    r: f32,
    year: f32,
    phase: f32,
    leaf: Color,
    accent: Color,
    bloom: Option<Color>,
    retention: f32,
    mid: bool,
}

pub(crate) fn proxy(m: &mut Mesh, base: Vec3, s: &Species, year: f32, seed: u32, mid: bool) {
    m.material = Material::Plant;
    let (h, d) = s.size(year);
    let seasonal = super::Seasonal::new(s, m.season, year);
    let p = Proxy {
        s,
        base,
        y: UP * h,
        r: d * 0.5,
        year,
        mid,
        phase: seed as f32 * (TAU / u32::MAX as f32),
        leaf: seasonal.foliage,
        accent: seasonal.accent,
        bloom: s.flower_color().filter(|_| s.blooms(m.season, year)),
        retention: s.retention(m.season),
    };
    match s.form {
        Form::Palm => p.palm(m),
        Form::Cactus => {
            use super::ground::cacti::{self, Detail};
            cacti::draw(
                m,
                &seasonal,
                base,
                year,
                seed,
                if mid { Detail::Middle } else { Detail::Far },
            );
        }
        Form::Whorled => p.whorls(m),
        Form::Fern => super::ground::ferns::proxy(m, base, p.y, p.r, p.phase, &seasonal, mid),
        Form::Grass | Form::Flower => p.herb(m),
        _ => p.woody(m, seed),
    }
    m.material = Material::Rigid;
}

impl Proxy<'_> {
    fn trunk(&self, m: &mut Mesh, end: Vec3, width: f32) {
        if self.mid {
            limb(m, self.base, end, width, width * 0.38, 4, self.s.bark);
        } else {
            for axis in [Vec3::X, Vec3::Z] {
                m.tri(
                    self.base - axis * width,
                    self.base + axis * width,
                    end,
                    self.s.bark,
                );
            }
        }
    }

    fn woody(&self, m: &mut Mesh, seed: u32) {
        let s = self.s;
        let tree = s.group == Group::Tree;
        let cone = matches!(s.form, Form::Column | Form::Conifer);
        let umbrella = s.architecture == Architecture::Umbrella;
        let open = s.crown_opening(self.year);
        let rise = s.branch_rise(self.year);
        let fork = if !tree || s.architecture == Architecture::MultiStem {
            0.
        } else if cone {
            0.06
        } else {
            0.1 + 0.15 * open
        };
        // The widest part of an umbrella crown climbs and flattens with age.
        let shoulder = if let Some(widest) = s.growth.crown_widest_at {
            0.43 + (widest - 0.43) * open
        } else if !tree {
            0.42 + open * if umbrella { 0.24 } else { 0.06 }
        } else if cone {
            0.27 + 0.32 * rise + 0.08 * open
        } else {
            (0.38 + 0.26 * rise + open * if umbrella { 0.22 } else { 0.10 }).min(0.82)
        };
        let girth = self.r * (0.047 + 0.017 * open);
        if tree {
            self.trunk(m, self.base + self.y * 0.97, girth);
        }
        let base = self.base;
        let y = self.y;
        let retain = self.retention.sqrt();
        if !self.mid {
            let axis = radial(self.phase);
            let across = UP.cross(axis);
            let rim = [axis, across, -axis, -across];
            if retain == 0. {
                for (i, u) in rim.into_iter().enumerate() {
                    let foot = base + y * (fork + if tree { i as f32 * 0.088 } else { 0. });
                    let tip = base + y * (shoulder + 0.055 * i as f32) + u * self.r * 0.94;
                    let side = u.cross(UP);
                    m.tri(foot - side * girth, foot + side * girth, tip, s.bark);
                    if let Some(color) = self.bloom {
                        let edge = side * self.r * 0.13;
                        m.tri(
                            tip - edge,
                            tip + edge,
                            tip + y * 0.06 + u * self.r * 0.06,
                            color,
                        );
                    }
                }
                return;
            }
            // A solid shell covers the gaps between branches. Open it gradually
            // with the middle crown, more slowly on narrow conifers.
            let filling = (self.year * s.scaffold_rate() / if cone { 9. } else { 6. }).min(1.);
            if m.woodland && !tree {
                self.trunk(m, base + y * 0.28, girth);
            }
            m.material = Material::Crown;
            if m.woodland && !cone {
                let mut leaves = Random::new(seed);
                let height = if s.form == Form::Weeping {
                    0.46
                } else if tree {
                    (1. - shoulder).min(if umbrella { 0.24 } else { 0.37 })
                } else {
                    // Keep the shrub skirt near its roots, even in a thin stand.
                    0.44
                };
                let extent = self.r
                    * (0.50 + 0.50 * retain)
                    * if umbrella { 1. } else { 0.79 + filling * 0.15 };
                let tint = self.bloom.map_or_else(
                    || mix(self.leaf, self.accent, 0.2),
                    |c| mix(self.leaf, c, 0.11),
                );
                crown::<3>(
                    m,
                    &mut leaves,
                    base + y * (1. - height),
                    vec3(extent, y.y * height, extent),
                    tint,
                );
                return;
            }
            if m.woodland && cone {
                // Two overlapping skirts keep a tapered top and distinct
                // boughs in the same 16-triangle budget as other far trees.
                for (tier, (level, width, top)) in [(shoulder * 0.71, 1., 0.76), (0.55, 0.66, 1.)]
                    .into_iter()
                    .enumerate()
                {
                    let tip = base + y * top;
                    let width = width
                        * ((if s.form == Form::Column { 0.62 } else { 0.53 }) + filling * 0.22);
                    let ring = |i: usize| {
                        base + y * (level + 0.037 * (i % 3) as f32)
                            + radial(self.phase + tier as f32 * GOLDEN + (i % 6) as f32 * TAU / 6.)
                                * (self.r * width * retain)
                    };
                    let mut a = ring(0);
                    for j in 1..=6 {
                        let b = ring(j);
                        m.tri(a, b, tip, if j % 3 == 0 { self.accent } else { self.leaf });
                        a = b;
                    }
                }
                return;
            }
            let top = base + y;
            let bottom = base
                + y * if tree && umbrella {
                    fork + 0.17 * open
                } else {
                    fork
                };
            let center = base + y * (shoulder + 0.04).min(0.86);
            let radius = self.r
                * (0.53 + retain * 0.47)
                * if cone {
                    0.79 + filling * 0.045
                } else if umbrella {
                    1.
                } else {
                    0.95 + filling * 0.13
                };
            let upper = self.bloom.map_or(self.accent, |c| mix(self.leaf, c, 0.29));
            let ring = rim.map(|d| center + d * radius);
            for j in 0..4 {
                let a = ring[j];
                let b = ring[(j + 1) % 4];
                m.tri(bottom, a, b, self.leaf);
                m.tri(a, b, top, if j % 2 == 0 { upper } else { self.leaf });
            }
            return;
        }

        // Separate random streams keep bud placement and wood identical
        // through a leaf drop or a change to first flowering age.
        let mut wood = Random::new(seed);
        let extent = if cone {
            0.16
        } else if umbrella {
            0.24 - 0.09 * open
        } else {
            0.24
        };
        let count = if cone { 10 } else { 7 };
        let density = s.crown_density.sqrt().clamp(0.76, 1.08);
        for j in 0..count {
            let t = j as f32 / (count - 1) as f32;
            let u = radial(self.phase + j as f32 * GOLDEN);
            let spread = if cone {
                1. - t * (0.78 + open * 0.15)
            } else {
                1. - t * t * (1. - open) - t.powi(4) * open
            };
            let level = shoulder.min(1. - extent);
            let target = base
                + u * self.r * spread * wood.range(0.52, 0.61)
                + y * (level + (1. - extent - level) * t);
            let split = m.woodland && tree && !cone && s.architecture != Architecture::MultiStem;
            let origin = if m.woodland && tree && s.architecture == Architecture::MultiStem {
                // Three leaders carry the crown, with side branches emerging
                // above the root collar instead of seven poles from one point.
                let dir = radial(self.phase + (j % 3) as f32 * TAU / 3.);
                let joint = base + dir * self.r * 0.18 + y * (0.19 + 0.04 * (j % 3) as f32);
                if j < 3 {
                    limb(m, base, joint, girth * 0.78, girth * 0.56, 4, s.bark);
                }
                joint
            } else if split {
                // Stagger the attachment heights on the trunk. Joining all
                // seven main branches at a single point reads as a fan.
                base + y * (fork + (shoulder - fork).max(0.) * 0.56 * t)
            } else {
                base + y * (fork + if cone { t * 0.62 } else { 0. })
            };
            // A few permanent nursery branches and the leader establish the
            // envelope. Fill gaps smoothly as later scaffold branches grow.
            let growth = if j < 3 || j == count - 1 {
                1.
            } else {
                ((self.year - (j - 3) as f32 * 1.65 / s.scaffold_rate()) / 1.4).clamp(0., 1.)
            };
            if growth == 0. {
                continue;
            }
            let tip = origin.lerp(target, growth);
            let width = girth * growth;
            if split {
                let knee = origin.lerp(tip, 0.49)
                    + (u * 0.12 + UP.cross(u) * 0.10 * (self.phase + j as f32 * GOLDEN).sin())
                        * self.r
                        * growth
                        * spread;
                limb(m, origin, knee, width * 0.54, width * 0.36, 3, s.bark);
                limb(
                    m,
                    knee.lerp(origin, 0.04),
                    tip,
                    width * 0.36,
                    width * 0.16,
                    3,
                    s.bark,
                );
            } else {
                limb(m, origin, tip, width * 0.54, width * 0.16, 3, s.bark);
            }
            let reach = self.r * growth * if cone { 0.47 - 0.30 * t } else { 0.47 };
            let width = reach * retain * density;
            let twig = tip + u * reach * 0.77 + y * extent * growth * 0.73;
            let side = UP.cross(u) * girth * growth * 0.27;
            m.tri(tip - side, tip + side, twig, s.bark);
            let branch_seed = seed ^ (j as u32).wrapping_mul(0x9e3779b9);
            if retain > 0. {
                m.material = Material::Crown;
                let mut leaves = Random::new(branch_seed ^ 0x12d04c31);
                let tint = mix(self.leaf, self.accent, leaves.range(0., 0.43));
                let height = y.y * extent * retain * growth * s.growth.spray_depth.unwrap_or(1.);
                let radius = vec3(width, height, width);
                if m.woodland {
                    // Exchange one ring segment for two more folded sprays.
                    // Their silhouettes carry farther than a smooth shell.
                    crown::<3>(m, &mut leaves, tip, radius * 0.81, tint);
                    let sprays = if !tree {
                        2
                    } else if cone {
                        3
                    } else {
                        6
                    };
                    for k in 0..sprays {
                        let dir = radial(self.phase + k as f32 * GOLDEN + j as f32);
                        let side = UP.cross(dir) * width * 0.35;
                        let end = tip
                            + dir * width * leaves.range(0.82, 1.09)
                            + UP * height * leaves.range(-0.84, 0.92);
                        let start = tip.lerp(end, 0.38);
                        let fold = start + UP * height * 0.44;
                        m.tri(start - side, end, fold, shade(tint, 0.88));
                        m.tri(fold, end, start + side, shade(tint, 1.19));
                    }
                } else {
                    crown::<4>(m, &mut leaves, tip, radius, tint);
                }
                if s.form == Form::Weeping {
                    for k in 0..5 {
                        let edge = radial(self.phase + k as f32 * TAU / 5.) * width;
                        let end =
                            tip + edge - y * growth * (0.14 + open * leaves.range(0.13, 0.35));
                        m.tri(tip, tip + edge, end, self.leaf);
                    }
                }
                m.material = Material::Plant;
            }
            if let Some(color) = self.bloom {
                let mut flowers = Random::new(branch_seed ^ 0x03a56307);
                // A few petals at the twig tips instead of a single solid
                // mass. Each cluster still costs just twelve triangles.
                let size = reach * 0.067 * s.flower_scale.clamp(0.7, 1.4);
                for k in 0..4 {
                    let dir = radial(self.phase + (k + j) as f32 * GOLDEN);
                    let edge = UP.cross(dir) * size;
                    let node = tip.lerp(twig, flowers.range(0.49, 0.81));
                    let bud = node + dir * reach * flowers.range(0.04, 0.17);
                    let end = bud + UP * size;
                    m.tri(node - edge * 0.18, node + edge * 0.18, bud, s.bark);
                    m.tri(bud - edge, bud + edge, end, color);
                    m.tri(bud - dir * size, bud + dir * size, end, shade(color, 1.15));
                }
            }
        }
    }

    fn whorls(&self, m: &mut Mesh) {
        // Use the same insertion dates and fixed node heights as the full leader.
        let s = self.s;
        self.trunk(m, self.base + self.y, self.r * 0.08);
        let interval = s.tier_interval();
        let count = s.tier_count(self.year);
        // Sample at most seven tiers in the far silhouette.
        let tiers = if self.mid {
            count.min(16)
        } else {
            count.min(7)
        };
        // Each far whorl stands in for several tiers. Scale its width by the
        // square root of that ratio, continuously across tier birthdays.
        let layers = ((self.year / interval + 0.62) / 7.).clamp(1., 16. / 7.);
        let width = if self.mid {
            0.105
        } else {
            0.34 * layers.sqrt()
        };
        for i in 0..tiers {
            let tier = i * (count - 1) / (tiers - 1).max(1);
            let birth = (tier as f32 - 0.62) * interval;
            let level = s.tier_height(tier);
            let vigor = if tier == 0 {
                1.
            } else {
                1. - ((birth - self.year) / 1.82).exp()
            };
            let node = self.base + UP * level;
            let lift = UP * ((self.y.y - level) * 0.82).min(self.y.y * 0.15) * vigor;
            let spokes = if !self.mid {
                2
            } else if tier.is_multiple_of(3) {
                5
            } else {
                6
            };
            for j in 0..spokes {
                let a = self.phase + tier as f32 * GOLDEN + j as f32 * TAU / spokes as f32;
                let axis = radial(a) * self.r * vigor;
                let tip = node + axis + lift;
                let w = UP.cross(axis) * width;
                if self.mid {
                    let knee = node + axis * 0.72 + lift * 0.24;
                    let ridge = knee + UP * w.length();
                    for edge in [knee + w, knee - w] {
                        m.tri(node, edge, ridge, self.leaf);
                        m.tri(ridge, edge, tip, self.accent);
                    }
                } else {
                    // Preserve the upturned profile even when seen edge-on.
                    let rise =
                        (w.length() * (0.25 + 0.23 * (layers - 1.))).min((self.y.y - level) * 0.24);
                    m.tri(
                        node,
                        node + axis * 0.77 - w,
                        tip + w + UP * rise,
                        if j == 0 { self.leaf } else { self.accent },
                    );
                }
            }
        }
    }

    fn palm(&self, m: &mut Mesh) {
        let stem = self.base + self.y * (0.038 + 0.004 * self.year);
        self.trunk(m, stem, self.r * 0.09);
        let rate = self.s.frond_rate();
        let pinnate = self.s.growth.pinnate_year.unwrap_or(1) as f32;
        // Six nursery leaves, then each new spear unfolds for part of its life.
        let newest = (self.year * rate).floor() as i32;
        let life = self.s.growth.leaf_life_years.unwrap_or(5.8);
        let oldest = (((self.year - life) * rate).floor() as i32 + 1).max(-6);
        for j in oldest..=newest {
            let born = j as f32 / rate;
            let age = self.year - born;
            if age <= 0. {
                continue;
            }
            let opening = (age / life * 1.19).min(1.);
            let vigor = (age * rate).min(1.) * ((life - age) * rate).clamp(0., 1.).sqrt();
            let axis = radial(self.phase + j as f32 * 139.5_f32.to_radians());
            let reach = axis * self.r * opening.sqrt() * vigor;
            let tip =
                stem + reach + (self.base + self.y - stem) * (1. - opening.powi(2) * 0.86) * vigor;
            let mid = stem.lerp(tip, 0.5) + self.y * opening * 0.28 * vigor;
            let divided = born >= pinnate;
            let width = UP.cross(axis) * self.r * vigor * if divided { 0.24 } else { 0.13 };
            if !self.mid {
                m.tri(
                    stem,
                    mid - width * if m.woodland { 0.64 } else { 1.27 },
                    tip + width * 0.48,
                    if divided { self.leaf } else { self.accent },
                );
                continue;
            }
            let edge = if divided { width * 0.24 } else { width };
            m.tri(stem, mid - edge, mid + edge, self.leaf);
            m.tri(mid - edge, mid + edge, tip, self.accent);
            if divided {
                for (a, b) in [(stem, mid), (mid, tip)] {
                    for sign in [-1., 1.] {
                        let span = width * sign + reach * 0.11;
                        m.tri(
                            a.lerp(b, 0.28),
                            a.lerp(b, 0.64),
                            a.lerp(b, 0.61) + span,
                            self.leaf,
                        );
                        m.tri(
                            a.lerp(b, 0.64),
                            b,
                            a.lerp(b, 0.85) + span * 0.77,
                            self.accent,
                        );
                    }
                }
            }
        }
    }

    // Keep broad fans above the flower spikes as in the detailed model.
    // Three petioles and three four-sided leaves fit in the far budget.
    fn lobed_leaves(&self, m: &mut Mesh) {
        let r = self.r * self.retention.sqrt();
        let y = self.y * self.retention;
        if self.retention < 0.2 {
            for j in 0..5 {
                let dir = radial(self.phase + j as f32 * GOLDEN) * r;
                let base = self.base + dir * 0.38;
                let half = UP.cross(dir) * 0.17;
                m.tri(base - half, base + half, base + y, self.s.bark);
            }
            return;
        }
        let (leaves, segments) = if self.mid { (7, 10) } else { (3, 4) };
        for j in 0..leaves {
            let t = (j * 3 % 7) as f32 / 7.;
            let d = radial(self.phase + j as f32 * GOLDEN);
            let center = self.base + d * r * (0.08 + 0.5 * t) + y * (0.88 - t * 0.54);
            let edge = UP.cross(d) * r * 0.03;
            m.tri(self.base - edge, self.base + edge, center, self.s.bark);
            let rim = |i| {
                let a = TAU * (i % segments) as f32 / segments as f32;
                let u = d * a.cos() + UP.cross(d) * a.sin();
                let ridge = if self.mid && i % 2 == 0 { 0.68 } else { 1. };
                center + u * r * 0.55 * ridge + y * (0.11 * ridge - 0.17 * t * a.cos())
            };
            let mut last = rim(0);
            for k in 1..=segments {
                let next = rim(k);
                m.tri(center, last, next, shade(self.leaf, 1.14 - t * 0.32));
                last = next;
            }
        }
        if self.mid
            && let Some(color) = self.bloom
        {
            for j in 0..3 {
                let d = radial(self.phase + j as f32 * GOLDEN);
                let at = self.base + d * r * 0.32 + y * 0.32;
                let w = UP.cross(d) * r * 0.05;
                m.tri(self.base - w * 0.32, self.base + w * 0.32, at, self.s.bark);
                m.tri(at - w, at + w, at + y * 0.31, color);
            }
        }
    }

    fn herb(&self, m: &mut Mesh) {
        let s = self.s;
        let compact = s.inflorescence == Inflorescence::Capitulum;
        let rosette = s.inflorescence == Inflorescence::Rosette;
        let grass = s.form == Form::Grass;
        if s.leaf_shape == LeafShape::Lobed && s.inflorescence == Inflorescence::Panicle {
            return self.lobed_leaves(m);
        }
        let rush = s.inflorescence == Inflorescence::Rush;
        let foliage = self.retention.max(0.06);
        let (initial, blades) = if grass {
            (12, 31)
        } else if self.mid {
            (7, 15)
        } else {
            (6, 6)
        };
        let mature = s.crown_opening(self.year);
        // Flower data often uses the accent color. Keep it off juvenile leaves.
        let light = shade(self.leaf, 1.14);
        // Widen the six surviving blades as the middle tuft fills in. From
        // ground level the curved blades already cover more of the view.
        let blade_width = if !self.mid && grass {
            let width = if rush { 0.12 } else { 0.21 };
            width * (0.45 + 0.55 * mature) * if m.woodland { 0.58 } else { 1. }
        } else if !self.mid {
            (if m.woodland { 0.28 } else { 0.38 }) * (0.72 + 0.28 * mature)
        } else if rosette || compact {
            0.15
        } else if grass {
            if rush { 0.019 } else { 0.041 }
        } else {
            0.12
        };
        // Take alternate grass blades so surviving stems keep their heading and pitch.
        let stride = if !self.mid && grass { 2 } else { 1 };
        for i in 0..if self.mid { blades } else { 6 } {
            let j = i * stride;
            let t = (j % initial) as f32 / (initial - 1) as f32;
            let growth = if j < initial {
                1.
            } else {
                (mature * (blades - initial) as f32 - (j - initial) as f32).clamp(0., 1.)
            };
            if growth == 0. {
                break;
            }
            let y = self.y * foliage * growth;
            let radius = self.r * foliage.sqrt() * growth;
            let u = radial(self.phase + j as f32 * GOLDEN);
            let edge = u.cross(UP) * radius * blade_width;
            let rise = if compact {
                0.13 + 0.85 * t
            } else if grass {
                0.35 + 0.54 * t
            } else if rosette {
                0.09 + 0.42 * t
            } else {
                0.14 + 0.45 * t
            };
            let reach = if rush { 0.74 - t * 0.47 } else { 1. - t * 0.79 };
            let tip = self.base + u * radius * reach + y * rise;
            let mid = self.base.lerp(tip, 0.54) + y * if grass && !rush { 0.21 } else { 0.098 };
            if self.mid {
                m.tri(self.base, mid + edge, mid - edge, self.leaf);
                m.tri(mid + edge, mid - edge, tip, light);
            } else {
                m.tri(
                    self.base,
                    mid - edge,
                    tip + edge * 0.70,
                    if i % 2 == 0 { self.leaf } else { light },
                );
            }
        }
        let Some(color) = self.bloom else {
            return;
        };
        let stalk = s.scape.unwrap_or(self.leaf);
        let full = self.y;
        let axis = radial(self.phase);
        if compact {
            let at = if s.architecture == Architecture::Open {
                self.base + axis * self.r * 0.46 + full * 0.47
            } else {
                self.base + full * 0.63
            };
            let width = self.r.min(full.y) * 0.23;
            for i in 0..4 {
                let dir = radial(self.phase + i as f32 * GOLDEN);
                let p = at + dir * width;
                let w = UP.cross(dir) * width;
                m.tri(at - w, at + w, p + full * 0.08, stalk);
                m.tri(
                    at - w * 0.58,
                    at + w * 0.58,
                    at + dir * width * 0.5 + full * 0.19,
                    color,
                );
            }
        } else if rosette {
            let stem = self.base + full * 0.94;
            let width = axis * self.r * 0.061;
            if self.mid {
                limb(
                    m,
                    self.base,
                    stem,
                    width.length(),
                    width.length() * 0.72,
                    4,
                    stalk,
                );
            } else {
                m.tri(self.base - width, self.base + width, stem, stalk);
            }
            let heads = if self.mid {
                s.flowers_per_cluster.unwrap_or(9).clamp(4, 12)
            } else {
                3
            };
            let open = s.architecture == Architecture::Open;
            for k in 0..heads {
                let t = k as f32 / (heads - 1) as f32;
                let arm = radial(self.phase + k as f32 * GOLDEN) * self.r;
                let base = self.base + full * (0.6 + 0.27 * t);
                let tip = base + arm * if open { 0.33 } else { 0.21 } + full * 0.13;
                let side = UP.cross(arm) * if self.mid { 0.078 } else { 0.16 };
                m.tri(base - side, base + side, tip, color);
                if self.mid {
                    m.tri(base, tip - side, tip + side, color);
                    if !open {
                        m.tri(base, base + side * 0.42, tip + full * 0.038, stalk);
                    }
                }
            }
        } else {
            let (n, step) = if self.mid { (5, 0.058) } else { (2, 0.116) };
            let mut rng = Random::new(42);
            for j in 0..n {
                let u = radial(self.phase + j as f32 * GOLDEN);
                let edge = u.cross(UP) * self.r;
                let at = self.base + u * self.r * 0.34 + full * (0.9 - step * j as f32);
                let w = edge * if self.mid { 0.025 } else { 0.055 };
                m.tri(self.base - w, self.base + w, at, stalk);
                if grass {
                    let width = edge * if rush { 0.049 } else { 0.075 };
                    let top = at + full * if rush { 0.057 } else { 0.099 };
                    m.tri(at - width, at + width, top, color);
                    if self.mid {
                        let across = u * width.length();
                        m.tri(at - across, at + across, top, shade(color, 1.18));
                    }
                } else if self.mid {
                    let r = self.r * 0.16 * s.flower_scale.clamp(0.6, 1.5);
                    crown::<3>(m, &mut rng, at, vec3(r, full.y * 0.092, r), color);
                } else {
                    let spread = s.flower_scale.clamp(0.6, 1.5);
                    let side = edge * (0.40 * spread);
                    m.tri(
                        at - side - full * 0.085,
                        at + side - full * 0.085,
                        at + full * 0.092 + u * self.r * 0.23 * spread,
                        color,
                    );
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::{Catalog, LAST_YEAR, Season};
    use crate::mesh::Vertex;

    fn draw_at(s: &Species, year: f32, season: Season, mid: bool, woodland: bool) -> Vec<Vertex> {
        let mut mesh = Mesh::new(season);
        mesh.woodland = woodland;
        proxy(&mut mesh, Vec3::ZERO, s, year, 0x43581213, mid);
        mesh.vertices
    }

    fn draw(s: &Species, year: f32, season: Season, mid: bool) -> Vec<Vertex> {
        draw_at(s, year, season, mid, false)
    }

    #[test]
    fn distant_whorls_keep_their_side_profile() {
        use glam::vec2;
        let catalog = Catalog::embedded();
        let s = catalog.get("araucaria").unwrap();
        for year in [10., 20.] {
            let (h, d) = s.size(year);
            let coverage = |mid| {
                // Count each pixel only once, even where tiers overlap.
                let mut pixels = [false; 48 * 48];
                let vertices = draw_at(s, year, Season::Spring, mid, true);
                for tri in vertices.as_chunks::<3>().0 {
                    let [a, b, c] = tri.map(|v| vec2(v[0] / d + 0.5, v[1] / h) * 48.);
                    let det = (b - a).perp_dot(c - a);
                    if det.abs() < 1e-6 {
                        continue;
                    }
                    for (i, covered) in pixels.iter_mut().enumerate() {
                        let p = vec2((i % 48) as f32 + 0.5, (i / 48) as f32 + 0.5) - a;
                        let u = p.perp_dot(c - a) / det;
                        let v = (b - a).perp_dot(p) / det;
                        *covered |= u >= 0. && v >= 0. && u + v <= 1.;
                    }
                }
                pixels.into_iter().filter(|v| *v).count() as f32
            };
            let ratio = coverage(false) / coverage(true);
            assert!(
                (0.65..1.35).contains(&ratio),
                "year {year}, far/middle area {ratio}"
            );
        }
    }

    #[test]
    fn catalog_proxies_stay_in_budget() {
        for s in &Catalog::embedded().plants {
            for season in Season::ALL {
                for year in [0., 1.5, 4., 7.75, LAST_YEAR as f32] {
                    let (h, d) = s.size(year);
                    for (mid, woodland) in
                        [(true, true), (true, false), (false, true), (false, false)]
                    {
                        let v = draw_at(s, year, season, mid, woodland);
                        let limit = if mid { 400 } else { 16 };
                        assert!(
                            !v.is_empty() && v.len() <= 3 * limit,
                            "{} {} triangles",
                            s.id,
                            v.len() / 3
                        );
                        assert!(
                            v.iter().any(|p| p[1] <= 0.001)
                                && v.iter().all(|p| p.iter().all(|n| n.is_finite())
                                    && p[0].hypot(p[2]) < d * 0.62
                                    && p[1] >= -h * 0.05
                                    && p[1] < h * 1.10),
                            "{} {season:?} year {year} mid {mid} woodland {woodland}",
                            s.id
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn winter_blooms_survive_leaf_drop_without_reseeding_wood() {
        let catalog = Catalog::embedded();
        let s = catalog.get("espino").unwrap();
        assert_eq!(s.retention(Season::Winter), 0.);
        let mut sterile = s.clone();
        sterile.bloom.clear();
        for mid in [true, false] {
            for season in [Season::Winter, Season::Spring] {
                let flowering = draw(s, 9., season, mid);
                let bare = draw(&sterile, 9., season, mid);
                assert_ne!(bare, flowering);
                // Only flower triangles may be added to the middle or bare tree.
                if mid || season == Season::Winter {
                    assert!(flowering.len() > bare.len());
                    let mut iter = flowering.iter();
                    assert!(bare.iter().all(|p| iter.any(|v| v == p)));
                }
            }
        }
    }

    #[test]
    fn rosette_stays_low_until_first_flowering_season() {
        let catalog = Catalog::embedded();
        for s in catalog
            .plants
            .iter()
            .filter(|s| s.inflorescence == Inflorescence::Rosette)
        {
            let age = s.bloom_start() as f32;
            for mid in [true, false] {
                let height = |year, season| {
                    draw(s, year, season, mid)
                        .iter()
                        .map(|p| p[1])
                        .fold(0., f32::max)
                        / s.size(year).0
                };
                assert!(height(age - 0.01, Season::Spring) < 0.6);
                assert!(height(age, Season::Winter) < 0.6);
                assert!(height(age, Season::Spring) > 0.98);
            }
        }
    }

    #[test]
    fn growth_controls_change_structure_even_with_fixed_size() {
        let catalog = Catalog::embedded();
        for id in ["araucaria", "palma-chilena", "quillay"] {
            let mut s = catalog.get(id).unwrap().clone();
            s.bloom.clear();
            if s.form != Form::Whorled {
                s.height_m.fill(1.);
                s.spread_m.fill(1.);
            }
            for mid in [true, false] {
                let a = draw(&s, 0., Season::Spring, mid);
                let b = draw(&s, 2., Season::Spring, mid);
                let c = draw(&s, 9., Season::Spring, mid);
                assert!(a != b && b != c, "{} mid={mid}", s.id);
                if s.form == Form::Whorled {
                    assert!(a.len() < b.len() && b.len() < c.len());
                }
            }
        }
    }
}
