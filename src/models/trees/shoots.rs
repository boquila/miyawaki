//! A primary axis is born at a dated node on the leader. Annual extensions
//! add wood at its tip. Lateral axes inherit a fixed node on older wood.
use super::*;

#[derive(Clone, Copy, Debug)]
pub(super) struct Branch {
    pub(super) base: V,
    pub(super) born: f32,
    pub(super) angle: f32,
    pub(super) seed: u32,
    vigor: f32,
    slope: f32,
    pub(super) life: f32,
}

// The leader slows down after the first decade. Retain the lower
// scaffold for longer instead of moving the whole crown to the tip.
fn scaffold_clock(year: f32) -> f32 {
    year - (year - 10.).max(0.) * 0.68
}

impl Tree<'_> {
    pub(super) fn stream(&self, index: u32) -> Random {
        Random::new(self.seed ^ index.wrapping_mul(0x9e3779b9))
    }

    pub(super) fn branches(&self, stems: &[Stem]) -> impl Iterator<Item = Branch> {
        let rate = self.s.scaffold_rate();
        let lag = self.s.growth.bud_delay_years.unwrap_or(0.38);
        let life = self.s.growth.branch_life_years.unwrap_or(7.);
        let layered = self.s.architecture == Architecture::Layered;
        let nursery = self
            .s
            .growth
            .nursery_branches
            .unwrap_or(if layered { 4 } else { 5 }) as usize;
        let multi = self.s.architecture == Architecture::MultiStem;
        let count = nursery + (self.year * rate).ceil() as usize;
        (0..count).filter_map(move |i| {
            let seed = 100 + i as u32;
            let mut rng = self.stream(seed);
            // Negative dates denote shoots already present at planting.
            let (node, born) = if i < nursery {
                let t = i as f32 / nursery as f32;
                let node = -0.74 + 0.65 * t;
                (node, node + 0.035)
            } else {
                let unit = (i - nursery) as f32 / rate;
                // Acrotony concentrates long branches near the distal end
                // of a year's leader extension, leaving basal buds short.
                let zone = self.s.growth.branch_zone_start.unwrap_or(0.);
                let node = unit.floor() + zone + unit.fract() * (1. - zone);
                (node, node + lag + rng.range(0., 0.12))
            };
            let life = life
                * rng.range(0.93, 1.08)
                * if i < nursery {
                    0.72 + i as f32 * 0.022
                } else {
                    1.
                };
            if born >= self.year || scaffold_clock(self.year) - scaffold_clock(born) >= life {
                return None;
            }
            let stem_index = if multi && node >= 1. {
                if node >= 2. { i % 3 } else { i % 2 }
            } else {
                0
            };
            let stem = &stems[stem_index];
            let angle = self.phase
                + if layered {
                    (i % 3) as f32 * TAU / 3. + (i / 3) as f32 * GOLDEN_ANGLE
                } else if multi && stem_index > 0 {
                    stem_index as f32 * TAU / 3. + (i as f32 * GOLDEN_ANGLE).sin() * 1.14
                } else {
                    i as f32 * GOLDEN_ANGLE
                }
                + rng.range(-0.15, 0.15);
            let relative = self
                .s
                .growth
                .branch_zone_start
                .filter(|_| node >= 0.)
                .map_or(1., |start| {
                    0.89 + 0.15 * (node.fract() - start) / (1. - start)
                });
            Some(Branch {
                base: stem.at(node),
                born,
                angle,
                seed,
                life,
                vigor: rng.range(0.91, 1.065) * relative,
                slope: rng.range(-0.09, 0.09),
            })
        })
    }

    /// The tip at a completed date depends only on the growth history up
    /// to that date. Rewinding never resamples the bends or the parent node.
    pub(super) fn extension(&self, b: Branch, year: f32) -> V {
        let (height, diameter) = self.s.size(year);
        let r = diameter * 0.5;
        let age = (year - b.born).max(0.);
        // As the oldest branches retire, the live crown rises. Taper
        // new axes relative to that crown instead of the full trunk.
        let lift = ((year - 10.) / b.life.max(1.)).clamp(0., 1.)
            * (self.s.size((scaffold_clock(year) - b.life).max(0.)).0 / height).min(0.82);
        let t = ((b.base.y / height - lift) / (1. - lift)).max(0.);
        let mature = self.s.crown_opening(year);
        let tier = self.s.architecture == Architecture::Layered;
        let young = 1. - t.powf(1.7) * 0.64;
        let older = match self.s.form {
            Form::Column => 1. - 0.45 * t.powi(3),
            Form::Conifer if self.s.leaf_shape == LeafShape::Scale => 1. - 0.78 * t,
            Form::Conifer => 1. - 0.65 * t * t,
            Form::Spreading => 1. - 0.44 * t.powi(3),
            _ => 1. - 0.86 * (t - 0.32).powi(2),
        };
        let spread = (young + (older - young) * mature) * b.vigor;
        let delay = if b.born < 0. {
            0.38
        } else {
            if tier { 1.6 } else { 1.95 }
        };
        let expansion = (age / delay).clamp(0., 1.);
        let expansion = 1. - (1. - expansion).powi(2);
        let bend = (age * 1.67 + b.angle).sin() * if tier { 0.044 } else { 0.103 };
        let direction = radial(b.angle + bend);
        let reach = if self.s.leaf_shape == LeafShape::Scale {
            // Widest live tier migrates up the trunk as old tiers retire.
            let lowest = self.s.size((scaffold_clock(year) - b.life + 0.9).max(0.)).0 / height;
            let position = ((t - lowest) / (1. - lowest).max(0.1)).max(0.);
            (0.76 - 0.61 * position) * r * b.vigor
        } else {
            let radius = if self.s.leaf_shape == LeafShape::Compound {
                0.775 + 0.045 * (1. - mature)
            } else {
                0.746
            };
            spread * radius * r
        };
        let rise = (self.s.branch_rise(year)
            - 0.25 * (1. - self.s.crown_opening(year)) * if b.born < 0. { 1. } else { 0. }
            + b.slope
            + 0.045 * (b.angle + age).sin())
        .clamp(0.06, 0.79);
        let level = b.base.y + (height - b.base.y) * rise;
        // The width at the growing tip controls the outer silhouette. In
        // an ovoid crown, the upper branches stop well inside the equator.
        let reach = if let Some(widest) = self.s.growth.crown_widest_at {
            let t = ((level / height - lift) / (1. - lift) - widest).max(0.) / (1. - widest);
            reach * (1. - mature * t * t * 0.91).max(0.09).sqrt()
        } else {
            reach
        };
        let goal = direction * reach + V::Y * level;
        b.base.lerp(goal, expansion)
    }

    pub(super) fn grow(&self, m: &mut Mesh) {
        let single;
        let multi;
        let stems: &[Stem] = if self.s.architecture == Architecture::MultiStem {
            multi = [self.leader(0), self.leader(1), self.leader(2)];
            &multi
        } else {
            single = self.leader(0);
            std::slice::from_ref(&single)
        };
        for (i, stem) in stems.iter().enumerate() {
            if stem.emergence >= self.year {
                continue;
            }
            self.wood(m, stem, i);
            // Short axillary shoots on the current and preceding growth units.
            // Retire these as the long lateral axes take over.

            let short_count = if m.woodland || self.s.growth.shoot.is_some() {
                0
            } else {
                (self.year * 5.).ceil() as usize + 1
            };
            for j in 0..short_count {
                let born = j as f32 * 0.2 - 0.09;
                let age = self.year - born;
                if born < stem.emergence || !(0. ..2.12).contains(&age) {
                    continue;
                }
                let base = stem.at(born);
                let angle = self.phase + GOLDEN_ANGLE * j as f32;
                let growth = (age * 2.35).min(1.) * ((2.12 - age) * 2.).min(1.);
                let length = (self.s.size(born.max(0.)).1 * 0.16 * growth)
                    .min((self.h - base.y).max(0.) * 0.82);
                let shoot = base
                    + (radial(angle)
                        + V::Y
                            * self
                                .stream(700 + i as u32 * 100 + j as u32)
                                .range(0.39, 0.87))
                        * length;
                limb(
                    m,
                    base,
                    shoot,
                    self.trunk * 0.085 * growth,
                    self.trunk * 0.032 * growth,
                    3,
                    self.s.twig_color(),
                );
                if self
                    .s
                    .growth
                    .leaf_life_years
                    .is_none_or(|life| age < life.max(1.))
                {
                    self.flush(m, base, shoot, angle);
                }
            }
            let tip = stem.at(self.year);
            let fraction = (tip.y / self.h).min(1.);
            let mut rng = self.stream(300 + i as u32);
            let radius = self.r
                * fraction
                * if self.s.form == Form::Conifer {
                    0.18
                } else {
                    0.32
                };
            let size = vec3(
                radius,
                tip.y * 0.095 * (1. - (self.year - 10.).clamp(0., 10.) * 0.032),
                radius,
            );
            let origin = stem.at((self.year - 0.55).max(stem.emergence));
            let life = self.s.growth.leaf_life_years.unwrap_or(1.);
            let mut last = tip;
            for year in (stem.emergence as i32..self.year.ceil() as i32).rev() {
                if self.year - (year as f32 + 1.) >= life && self.s.growth.shoot.is_none() {
                    break;
                }
                let start = stem.at(year as f32);
                if self.s.growth.shoot.is_some() {
                    self.side_shoots(
                        m,
                        start,
                        last,
                        10000 + i as u32 * 100 + (year + 1) as u32,
                        self.year - (year as f32 + 1.),
                    );
                }
                if self.year - (year as f32 + 1.) < life {
                    self.flush(m, start, last, self.phase);
                }
                last = start;
            }
            let center = tip.lerp(
                origin,
                (tip.y * 0.094 / (tip.y - origin.y).max(0.001)).min(0.85),
            );
            self.cluster(m, &mut rng, center, size, self.phase, 1.);
            for j in 0..3 {
                let dir = radial(self.phase + j as f32 * GOLDEN_ANGLE);
                let a = origin.lerp(tip, j as f32 * 0.21);
                let b = center + dir * radius * 0.78 + V::Y * size.y * 0.16;
                self.fork(
                    m,
                    a,
                    b,
                    V::Y.cross(dir) * radius,
                    self.trunk * fraction * 0.13,
                );
            }
        }
        for b in self.branches(stems) {
            self.axis(m, b);
        }
    }

    fn side_shoots(&self, m: &mut Mesh, base: V, end: V, key: u32, age: f32) {
        if m.woodland {
            return;
        }
        let Some(profile) = self.s.growth.shoot else {
            return;
        };
        let Some(axis) = (end - base).try_normalize() else {
            return;
        };
        let len = base.distance(end);
        let class = profile.class(len);
        let mut rng = self.stream(key);
        if rng.range(0., 1.) >= profile.branch_probability[class] {
            return;
        }
        let n = profile.nodes(len);
        let preferred = match class {
            0 => n.saturating_sub(2),
            1 => (rng.range(0.35, 0.85) * n as f32) as usize,
            _ => rng.range(8., 11.) as usize,
        };
        let u = axis.cross(radial(self.phase + 1.3)).normalize_or_zero();
        let v = axis.cross(u);
        let turn = rng.range(0., 1.) > 0.5;
        for (rank, t, _) in profile.nodes_along(len) {
            if rank != preferred && !(class == 2 && rank == 18) {
                continue;
            }
            let angle = (rank + usize::from(turn) * 2) as f32 * TAU * 0.25;
            let dir = u * angle.cos() + v * angle.sin();
            let start = base.lerp(end, t);
            let d = dir * 0.72 + axis * 0.54 + V::Y * 0.18;
            let tip = start + d * (len * 0.34).min(0.135) * (1. - t * 0.56);
            let girth = (len * 0.014).min(self.trunk * 0.13);
            limb(m, start, tip, girth, girth * 0.24, 3, self.s.twig_color());
            if age < self.s.growth.leaf_life_years.unwrap_or(1.) {
                self.flush(m, start, tip, angle);
            }
        }
    }

    fn axis(&self, m: &mut Mesh, b: Branch) {
        let age = self.year - b.born;
        let strength = (age * 1.34).min(1.);
        let senescence =
            ((b.life - (scaffold_clock(self.year) - scaffold_clock(b.born))) / 1.35).min(1.);
        let girth = self.trunk
            * (0.14 + 0.36 * (age / 5.).min(1.))
            * strength.sqrt()
            * self.s.growth.branch_girth.unwrap_or(1.);
        let lateral = V::Y.cross(radial(b.angle));
        let mut a = b.base;
        let mut buds = [a; 3];
        let retention = self.s.growth.leaf_life_years.unwrap_or(1.);
        let count = age.ceil() as usize;
        // The last segment is the sole elongating internode on this axis.
        for j in 0..count {
            if m.woodland && j > 2 && j + 1 < count {
                continue;
            }
            let date = (b.born + (j + 1) as f32).min(self.year);
            let end = self.extension(b, date);
            let taper = |t: f32| girth * (1. - 0.83 * t / age);
            limb(
                m,
                a,
                end,
                taper(j as f32),
                taper(date - b.born),
                if j == 0 { 5 } else { 3 },
                self.s.bark,
            );
            if let Some(bud) = buds.get_mut(j) {
                *bud = end;
            }
            if self.s.growth.shoot.is_some() {
                self.side_shoots(m, a, end, 20000 + b.seed * 100 + j as u32, self.year - date);
            }
            // Each flush lives on the growth unit that bore it. Keep
            // leaves through successive winters on long-lived evergreens.
            if self.year - date < retention && (age < 2.35 || m.close) {
                self.flush(
                    m,
                    a,
                    end,
                    if self.s.growth.shoot.is_some() {
                        self.phase
                    } else {
                        b.angle
                    },
                );
            }
            a = end;
        }
        let mut rng = self.stream(500 + b.seed);
        let dir = radial(b.angle);
        let top = (a.y / self.h).clamp(0., 1.);
        let width = (1. - 0.38 * top.powi(2)) * self.r;
        let depth = match self.s.form {
            Form::Spreading => 0.125,
            Form::Conifer => 0.087,
            _ => 0.155,
        };
        let depth = depth * self.s.growth.spray_depth.unwrap_or(1.);
        let size = vec3(width * 0.29, self.h * depth, width * 0.29)
            * self.s.crown_density.clamp(0.65, 1.22)
            * strength
            * senescence;
        let p = a
            + (dir * width * 0.085 + V::Y * (self.h * 0.033).min((self.h - a.y).max(0.)))
                * strength;
        self.fork(m, a, p, lateral * width * strength, girth * 0.26);
        self.cluster(m, &mut rng, a, size, b.angle, top);
        if self.s.form == Form::Weeping {
            self.pendant(m, &mut rng, a, b.angle, girth * 0.57, strength);
        }
        // Branches of the second order do not precede the parent segment.
        let delay = self.s.growth.bud_delay_years.unwrap_or(0.38);
        for (j, sign) in [1., -1., 0.].into_iter().enumerate() {
            let since = age - (j as f32 + 1.) - delay;
            if since <= 0. {
                break;
            }
            let joint = buds[j];
            let extension = (since / 1.26).min(1.);
            let growth = 1. - (1. - extension).powi(2);
            let d = radial(b.angle + sign * 0.64 + rng.range(-0.18, 0.18));
            let up = rng.range(-0.57, 0.89) * depth + if sign == 0. { depth * 1.07 } else { 0. };
            let range = if sign == 0. {
                0.43
            } else {
                rng.range(0.48, 0.68)
            };
            let born = b.born + j as f32 + 1. + delay;
            let twig = girth * 0.51 * growth.sqrt();
            let mut end = joint;
            let mut elbow = joint;
            for k in 0..since.ceil() as usize {
                if m.woodland && k > 0 && k + 1 < since.ceil() as usize {
                    continue;
                }
                let time = ((k + 1) as f32).min(since);
                let date = born + time;
                let (h, dia) = self.s.size(date);
                let leader = self.extension(b, date);
                let w = (1. - 0.38 * (leader.y / h).clamp(0., 1.).powi(2)) * dia * 0.5;
                let amount = 1. - (1. - (time / 1.26).min(1.)).powi(2);
                let dir = d + lateral * (time * 1.87 + b.angle).sin() * 0.066;
                // Secondary axes can arch down from ascending limbs. The
                // drop develops after establishment and is strongest on
                // outside twigs. The upper continuation remains upright.
                let drop = self.s.growth.secondary_drop.unwrap_or(0.)
                    * (time / 2.5).min(1.).powi(2)
                    * sign.abs();
                let target = dir * w * range
                    + V::Y
                        * (leader.y + (up - drop) * h)
                            .max(joint.y * 0.86)
                            .min(h * 0.94);
                let next = joint.lerp(target, amount);
                let taper = |t: f32| twig * (1. - 0.73 * t / since);
                limb(
                    m,
                    end,
                    next,
                    taper(k as f32),
                    taper(time),
                    3,
                    self.s.twig_color(),
                );
                if k == 0 {
                    elbow = end.lerp(next, 0.52);
                }
                if k > 0 && m.close {
                    // Tertiary spurs keep the same insertion points on older wood.
                    let out = radial(b.angle + if (j + k) % 2 == 0 { 1.37 } else { -1.37 });
                    let length = (since - k as f32).min(1.) * dia * 0.075;
                    let tip = end + (out + V::Y * 0.74) * length;
                    limb(
                        m,
                        end,
                        tip,
                        twig * 0.49,
                        twig * 0.12,
                        3,
                        self.s.twig_color(),
                    );
                    if k == since.ceil() as usize - 1 {
                        self.flush(m, end, tip, b.angle);
                    }
                }
                end = next;
            }
            self.fork(
                m,
                end,
                end + (d * width * 0.11 + V::Y * self.h * 0.043) * growth,
                lateral * width * growth,
                twig * 0.57,
            );
            for k in 0..self.s.thorn_count.min(4) {
                let turn = b.angle + 1.23 + k as f32 * TAU / self.s.thorn_count as f32;
                let tip = elbow + (radial(turn) * self.r * 0.072 + V::Y * self.h * 0.019) * growth;
                let side = (end - joint).normalize_or_zero() * twig;
                m.tri(elbow - side, elbow + side, tip, shade(self.s.bark, 1.35));
                m.tri(elbow - side, elbow + V::Y * twig, tip, self.s.bark);
            }
            self.cluster(
                m,
                &mut rng,
                end,
                size * (0.98 * growth),
                b.angle + sign * 0.68,
                top,
            );
            if self.s.form == Form::Weeping {
                self.pendant(m, &mut rng, end, b.angle + sign * 0.68, twig, growth);
            }
        }
    }
}
