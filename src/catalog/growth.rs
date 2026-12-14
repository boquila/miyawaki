//! Architectural controls describe the visible scaffold, not every bud.
//! Field measurements override defaults in the species' growth object.
use super::{Architecture, Form, Species};
use serde::Deserialize;

#[derive(Clone, Copy, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Observation {
    pub year: usize,
    pub height_m: f32,
    pub collar_mm: Option<f32>,
    /// Survey context only. Each percentage describes its own study sample.
    pub survival_pct: Option<f32>,
    /// Separate sites or cohorts must not contribute to the stem fit.
    #[serde(default)]
    pub comparison_only: bool,
}

#[derive(Clone, Copy, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Growth {
    pub shoot: Option<ShootProfile>,
    pub node_curve: Option<NodeCurve>,

    pub branch_zone_start: Option<f32>,
    pub branches_per_year: Option<f32>,
    pub nursery_branches: Option<u8>,
    pub pinnate_year: Option<u8>,
    pub bud_delay_years: Option<f32>,
    pub branch_life_years: Option<f32>,
    pub crown_opening_years: Option<f32>,
    pub crown_widest_at: Option<f32>,
    pub branch_rise: Option<f32>,
    pub leader_wave: Option<f32>,
    pub basal_splay: Option<f32>,
    pub branch_girth: Option<f32>,
    pub spray_depth: Option<f32>,
    pub secondary_drop: Option<f32>,
    pub whorl_interval_years: Option<f32>,
    pub fronds_per_year: Option<f32>,
    pub leaf_life_years: Option<f32>,
    pub leaf_length_cm: Option<f32>,
    pub leaf_width_cm: Option<f32>,
}

/// Mean node counts on short, intermediate and long annual growth units.
/// A point describes an entire shoot, including proximal scale leaves.
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NodeCurve {
    pub length_cm: [f32; 3],
    pub mean_nodes: [f32; 3],
    pub basal_scales: u8,
    pub third_rank_above_cm: Option<f32>,
}

impl NodeCurve {
    // The highest observed shoot class in Puntieri et al. (2001) ends at 41.
    const MAX_NODES: f32 = 41.;

    fn validate(self, id: &str) -> Result<(), String> {
        let increasing = |[a, b, c]: [f32; 3]| 0. < a && a < b && b < c && c.is_finite();
        if !increasing(self.length_cm)
            || !increasing(self.mean_nodes)
            || self.mean_nodes[2] > Self::MAX_NODES
            || self.basal_scales as f32 >= self.mean_nodes[0]
            || self
                .third_rank_above_cm
                .is_some_and(|x| !x.is_finite() || x <= 0.)
        {
            return Err(format!(
                "{id} growth.node_curve needs increasing positive lengths and means up to 41 nodes, fewer basal scales than short-shoot nodes, and a positive third-rank threshold"
            ));
        }
        Ok(())
    }

    fn nodes(self, metres: f32) -> usize {
        let cm = metres * 100.;
        let [a, b, c] = self.length_cm;
        let [short, middle, long] = self.mean_nodes;
        // Interpolate from zero for emerging tips. Continue the final slope
        // on vigorous leaders, with no change to the annual stem extension.
        let n = if cm <= a {
            short * cm / a
        } else if cm <= b {
            short + (middle - short) * (cm - a) / (b - a)
        } else {
            middle + (long - middle) * (cm - b) / (c - b)
        };
        n.round().clamp(0., Self::MAX_NODES) as usize
    }

    /// Green blades and the number of longitudinal rows bearing them.
    pub fn leaves(self, metres: f32) -> (usize, usize) {
        let n = self.nodes(metres);
        let vigorous = n > 20
            && self
                .third_rank_above_cm
                .is_some_and(|cm| metres * 100. > cm);
        (
            n.saturating_sub(self.basal_scales as usize),
            if vigorous { 3 } else { 2 },
        )
    }
}

/// Calibrate current-season sideshoots independently of structural axes.
/// Entries describe short (<8), intermediate and long (>20 node) shoots.
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShootProfile {
    pub length_mm: [f32; 2],
    pub long_internode_mm: f32,
    pub branch_probability: [f32; 3],
    pub reproductive_probability: [f32; 3],
}

impl ShootProfile {
    pub fn nodes(self, metres: f32) -> usize {
        let mm = metres * 1000.;
        let [a, b] = self.length_mm;
        let estimate = if mm <= a {
            7. * mm / a
        } else if mm <= b {
            7. + 13. * (mm - a) / (b - a)
        } else {
            20. + (mm - b) / self.long_internode_mm
        };
        estimate.round().clamp(2., 46.) as usize
    }
    pub fn class(self, metres: f32) -> usize {
        match self.nodes(metres) {
            0..=7 => 0,
            8..=20 => 1,
            _ => 2,
        }
    }
    // Approximate the early internode maximum and declining distal lengths
    // using piecewise linear weights. Normalize to the actual growth unit.
    pub fn nodes_along(self, metres: f32) -> impl Iterator<Item = (usize, f32, f32)> {
        let n = self.nodes(metres);
        let class = self.class(metres);
        let peak = [4, 4, 9][class].min(n);
        let profile = move |i: usize| {
            if i < peak {
                i as f32 / peak as f32
            } else {
                1. - (i - peak) as f32 / (n - peak).max(1) as f32
            }
        };
        let internode = move |i| 0.41 + 0.59 * profile(i);
        let total: f32 = (1..=n).map(internode).sum();
        let mut accumulated = 0.;
        (1..=n).map(move |i| {
            accumulated += internode(i);
            (
                i - 1,
                (accumulated - 0.18 * internode(i)) / total,
                0.56 + 0.44 * profile(i),
            )
        })
    }
}

impl Growth {
    pub(super) fn validate(&self, id: &str) -> Result<(), String> {
        if let Some(curve) = self.node_curve {
            if self.shoot.is_some() {
                return Err(format!(
                    "{id} must choose either growth.shoot or growth.node_curve"
                ));
            }
            curve.validate(id)?;
        }
        if self
            .nursery_branches
            .is_some_and(|n| !(1..=12).contains(&n))
        {
            return Err(format!("{id} needs 1 to 12 nursery branches"));
        }
        if let Some(p) = self.shoot {
            let [a, b] = p.length_mm;
            if !(0. < a && a < b && p.long_internode_mm > 0.)
                || p.branch_probability
                    .iter()
                    .chain(&p.reproductive_probability)
                    .any(|v| !(0. ..=1.).contains(v))
            {
                return Err(format!(
                    "{id} needs increasing positive shoot lengths, positive internodes and probabilities from 0 to 1"
                ));
            }
        }
        for (name, value, min, max) in [
            ("branch_zone_start", self.branch_zone_start, 0., 0.95),
            ("branches_per_year", self.branches_per_year, 0.5, 4.),
            ("bud_delay_years", self.bud_delay_years, 0., 2.),
            ("branch_life_years", self.branch_life_years, 3., 30.),
            ("crown_opening_years", self.crown_opening_years, 1., 30.),
            ("crown_widest_at", self.crown_widest_at, 0.25, 0.85),
            ("branch_rise", self.branch_rise, 0.05, 0.85),
            ("leader_wave", self.leader_wave, 0., 0.38),
            ("basal_splay", self.basal_splay, 0., 0.65),
            ("branch_girth", self.branch_girth, 0.5, 1.65),
            ("spray_depth", self.spray_depth, 0.35, 1.5),
            ("secondary_drop", self.secondary_drop, 0., 0.26),
            ("whorl_interval_years", self.whorl_interval_years, 0.75, 6.),
            ("fronds_per_year", self.fronds_per_year, 0.5, 6.),
            ("leaf_length_cm", self.leaf_length_cm, 0.05, 150.),
            ("leaf_life_years", self.leaf_life_years, 0.1, 50.),
            ("leaf_width_cm", self.leaf_width_cm, 0.01, 100.),
        ] {
            if value.is_some_and(|x| !(min..=max).contains(&x)) {
                return Err(format!(
                    "{id} growth.{name} must be between {min} and {max}"
                ));
            }
        }
        if self.leaf_width_cm.is_some() && self.leaf_length_cm.is_none() {
            return Err(format!(
                "{id} needs growth.leaf_length_cm when specifying blade width"
            ));
        }
        Ok(())
    }
}

impl Species {
    /// Radius at the primary stem base. Transition from a measured
    /// slenderness at establishment to the illustrative older habit.
    pub fn collar_radius(&self, year: f32) -> f32 {
        let (h, d) = self.size(year);
        let default = (0.012 + year * 0.0004) * h.min(d * 1.75);
        let mut last = None;
        for obs in &self.observations {
            if obs.comparison_only {
                continue;
            }
            let Some(mm) = obs.collar_mm else {
                continue;
            };
            let t = obs.year as f32;
            let radius = mm * 0.0005;
            if year <= t {
                return if let Some((prev, r)) = last {
                    r + (radius - r) * (year - prev) / (t - prev)
                } else {
                    radius * h / self.height_m[obs.year]
                };
            }
            last = Some((t, radius));
        }
        let Some((t, r)) = last else {
            return default;
        };
        let young = r * h / self.size(t).0;
        let f = ((year - t) / 5.).clamp(0., 1.);
        young + (default - young) * f * f * (3. - 2. * f)
    }
    pub fn blade_ratio(&self, default: f32) -> f32 {
        if let (Some(w), Some(l)) = (self.growth.leaf_width_cm, self.growth.leaf_length_cm) {
            w / l * 0.5
        } else {
            default
        }
    }
    /// Transition from a narrow, apically dominated sapling to its later habit.
    pub fn crown_opening(&self, year: f32) -> f32 {
        let duration = self
            .growth
            .crown_opening_years
            .unwrap_or(match self.architecture {
                Architecture::Umbrella => 7.,
                Architecture::MultiStem | Architecture::Open => 4.5,
                _ => 6.,
            });
        let t = (year / duration).clamp(0., 1.);
        t * t * (3. - 2. * t)
    }
    pub fn tier_interval(&self) -> f32 {
        self.growth.whorl_interval_years.unwrap_or(2.1)
    }
    pub fn tier_count(&self, year: f32) -> usize {
        ((year.max(0.) / self.tier_interval() + 0.62).ceil() as usize).max(1)
    }
    pub fn tier_height(&self, tier: usize) -> f32 {
        if tier == 0 {
            self.height_m[0] * 0.64
        } else {
            self.size((tier as f32 - 0.62) * self.tier_interval()).0
        }
    }
    pub fn frond_rate(&self) -> f32 {
        self.growth.fronds_per_year.unwrap_or(2.4)
    }
    pub fn scaffold_rate(&self) -> f32 {
        self.growth
            .branches_per_year
            .unwrap_or(match self.architecture {
                Architecture::Layered | Architecture::MultiStem => 2.25,
                Architecture::Umbrella | Architecture::Open => 1.75,
                Architecture::Standard => 2.,
            })
    }
    pub fn branch_rise(&self, year: f32) -> f32 {
        let rise = self
            .growth
            .branch_rise
            .unwrap_or(match (self.form, self.architecture) {
                (Form::Conifer, _) => 0.14,
                (_, Architecture::Layered) => 0.22,
                (_, Architecture::Umbrella) => 0.64,
                (Form::Column, _) => 0.49,
                (_, Architecture::MultiStem) => 0.36,
                (Form::Weeping, _) => 0.57,
                _ => 0.38,
            });
        // A leader with strong apical control keeps flatter tiers.
        if self.architecture == Architecture::Layered {
            rise
        } else {
            rise + (0.53 - rise) * (1. - self.crown_opening(year))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::Catalog;

    #[test]
    fn malformed_fields_fail_before_rendering() {
        assert!(serde_json::from_str::<Growth>(r#"{"branchs_per_year": 1.7}"#).is_err());
        for growth in [
            Growth {
                whorl_interval_years: Some(0.),
                ..Default::default()
            },
            Growth {
                leaf_width_cm: Some(2.),
                ..Default::default()
            },
            Growth {
                bud_delay_years: Some(-0.2),
                ..Default::default()
            },
        ] {
            assert!(growth.validate("test").is_err());
        }
    }

    #[test]
    fn field_records_are_ordered_and_interpolate_only_observed_diameters() {
        let c = Catalog::embedded();
        let mut s = c.get("peumo").unwrap().clone();
        for (year, mm) in [(1., 4.56), (2.5, 11.38), (4., 18.2)] {
            assert!((s.collar_radius(year) * 2000. - mm).abs() < 0.001);
        }
        let mut height_only = s.observations[0];
        height_only.year = 2;
        height_only.collar_mm = None;
        s.observations.insert(1, height_only);
        assert!(s.validate().is_ok());
        assert!((s.collar_radius(2.5) * 2000. - 11.38).abs() < 0.001);
        s.observations[1].year = 1;
        assert!(s.validate().is_err());
        s.observations[1].year = 2;
        s.observations[1].collar_mm = Some(-1.);
        assert!(s.validate().is_err());
    }

    #[test]
    fn comparisons_never_blend_unrelated_stem_measurements() {
        let c = Catalog::embedded();
        let mut s = c.get("quillay").unwrap().clone();
        let obs = s.observations.iter().find(|p| p.year == 4).unwrap();
        assert!(obs.comparison_only && s.size(4.).0 > obs.height_m);
        assert!(obs.collar_mm.is_some());
        let mut baseline = s.clone();
        baseline.observations.retain(|p| !p.comparison_only);
        for i in 0..=40 {
            let t = i as f32 * 0.5;
            assert_eq!(s.collar_radius(t), baseline.collar_radius(t));
        }
        s.observations[0].survival_pct = Some(101.);
        assert!(s.validate().is_err());
        s.observations[0].survival_pct = Some(-2.);
        assert!(s.validate().is_err());
    }

    #[test]
    fn an_intermediate_cohort_does_not_change_interpolation() {
        let c = Catalog::embedded();
        let s = c.get("peumo").unwrap();
        assert!(
            s.observations
                .iter()
                .any(|o| o.year == 3 && o.comparison_only && o.collar_mm.is_some())
        );
        assert!((s.collar_radius(3.) * 2000. - (4.56 + (18.2 - 4.56) * 2. / 3.)).abs() < 0.001);
    }

    #[test]
    fn annual_node_counts_follow_shoot_length_and_keep_bud_scales_separate() {
        let c = Catalog::embedded();
        let coigue = c.get("coigue").unwrap().growth.node_curve.unwrap();
        let lenga = c.get("lenga").unwrap().growth.node_curve.unwrap();
        assert_eq!([0.025, 0.117, 0.352].map(|m| coigue.nodes(m)), [8, 15, 26]);
        assert_eq!([0.015, 0.156, 0.38].map(|m| lenga.nodes(m)), [7, 15, 24]);
        assert_eq!(coigue.nodes(0.071), 11);
        assert_eq!(lenga.nodes(0.268), 20);
        assert_eq!(coigue.leaves(0.002), (0, 2));
        assert_eq!(coigue.leaves(0.025), (6, 2));
        assert_eq!(coigue.leaves(0.352), (24, 3));
        assert_eq!(lenga.leaves(0.38), (20, 2));
        assert_eq!(coigue.nodes(0.9), 41);
        assert!(c.get("roble").unwrap().growth.node_curve.is_none());
    }

    #[test]
    fn node_curve_rejects_bad_samples_and_conflicting_shoot_models() {
        let c = Catalog::embedded();
        let mut growth = c.get("coigue").unwrap().growth;
        let curve = growth.node_curve.unwrap();
        for invalid in [
            NodeCurve {
                length_cm: [1., 1., 12.],
                ..curve
            },
            NodeCurve {
                mean_nodes: [2., 18., 15.],
                ..curve
            },
            NodeCurve {
                basal_scales: 8,
                ..curve
            },
            NodeCurve {
                third_rank_above_cm: Some(-1.),
                ..curve
            },
        ] {
            growth.node_curve = Some(invalid);
            assert!(growth.validate("test").is_err());
        }
        growth.node_curve = Some(curve);
        growth.shoot = c.get("arrayan").unwrap().growth.shoot;
        assert!(growth.validate("test").is_err());
    }

    #[test]
    fn shoot_classes_and_diameter_calibration() {
        let catalog = Catalog::embedded();
        let s = catalog.get("arrayan").unwrap();
        assert!((s.collar_radius(1.) * 2000. - 3.24).abs() < 0.001);
        let mut p = s.growth.shoot.unwrap();
        for (len, class) in [(0.025, 0), (0.094, 1), (0.28, 2)] {
            assert_eq!(p.class(len), class);
            let mut last = 0.;
            for (_, t, scale) in p.nodes_along(len) {
                assert!(last < t && t < 1. && scale > 0. && scale <= 1.);
                last = t;
            }
        }
        let mut g = s.growth;
        p.branch_probability[0] = 1.01;
        g.shoot = Some(p);
        assert!(g.validate("test").is_err());
    }

    #[test]
    fn timing_is_independent_of_flower_and_fruit_seasons() {
        let c = Catalog::embedded();
        let mut s = c.get("arrayan").unwrap().clone();
        let flower = s.bloom[0];
        let fruit = s.fruit.as_ref().unwrap().seasons[0];
        s.first_bloom_year = Some(2);
        s.first_fruit_year = Some(4);
        assert!(!s.blooms(flower, 1.99) && s.blooms(flower, 2.));
        assert!(s.fruit_at(fruit, 3.99).is_none() && s.fruit_at(fruit, 4.).is_some());
        s.first_fruit_year = Some(1);
        assert!(s.validate().is_err());
        s.first_bloom_year = None;
        s.first_fruit_year = None;
        assert_eq!(s.bloom_start(), 3);
        assert_eq!(c.get("coigue").unwrap().bloom_start(), 18);
    }
}
