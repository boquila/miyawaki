//! Convert the fixed ground styles in older saves into ordinary editable paths and ponds.
//! New designs, including all gallery designs, store their control points directly.
use super::garden::{Kind, Surface};
#[derive(Default, serde::Deserialize, PartialEq)]
pub(crate) enum LegacyGarden {
    #[default]
    Meadow,
    Lagoon,
    Plaza,
    Boardwalk,
}

pub(crate) fn walking_path(site: Site) -> Surface {
    let scale = (site.depth / 18.).min(site.width / 12.).clamp(1., 24.);
    let points = winding(site, 1.6 * scale, |z| {
        -2.35 * (z / scale * 0.43).cos() * scale
    });
    route(Kind::Gravel, 2.2 * scale.powf(0.20), points, false)
}

use crate::planting::{Point, Site};
use std::f32::consts::TAU;

fn route(kind: Kind, width: f32, points: Vec<Point>, closed: bool) -> Surface {
    let smooth = points.len() > 2;
    Surface {
        kind,
        points,
        width,
        closed,
        smooth,
    }
}

fn ring(count: usize, stretch: f32, radius: impl Fn(f32) -> f32) -> Vec<Point> {
    (0..count)
        .map(|i| {
            let a = TAU * i as f32 / count as f32;
            let r = radius(a);
            [stretch * r * a.cos(), r * a.sin()]
        })
        .collect()
}

fn winding(site: Site, spacing: f32, center: impl Fn(f32) -> f32) -> Vec<Point> {
    let n = (site.depth / spacing).ceil().clamp(2., 126.) as usize;
    let n = n.next_multiple_of(2);
    (0..=n)
        .map(|i| {
            let z = (site.depth * (i as f32 / n as f32 - 0.5)).clamp(-site.z(), site.z());
            [center(z), z]
        })
        .collect()
}

pub(crate) fn legacy(name: LegacyGarden, path: bool, site: Site) -> Vec<Surface> {
    let mut surfaces = Vec::new();
    if name == LegacyGarden::Lagoon {
        let edge = ring(24, 1.36, |a| {
            4.05 + 0.38 * (a * 3.).sin() + 0.16 * (a * 5.).cos()
        });
        surfaces.push(route(Kind::Water, 2., edge, true));
    }
    if !path {
        return surfaces;
    }
    match name {
        LegacyGarden::Lagoon => {
            surfaces.push(route(Kind::Stone, 1.96, ring(16, 1.36, |_| 7.15), true));
            surfaces.push(route(
                Kind::Stone,
                2.32,
                vec![[0., 7.15], [0., site.z()]],
                false,
            ));
        }
        LegacyGarden::Plaza => {
            surfaces.push(route(Kind::Stone, 4.04, ring(16, 1., |_| 4.3), true));
            for sign in [-1., 1.] {
                for ends in [
                    [[6. * sign, 0.], [site.x() * sign, 0.]],
                    [[0., 6. * sign], [0., site.z() * sign]],
                ] {
                    surfaces.push(route(Kind::Stone, 2.32, ends.into(), false));
                }
            }
        }
        LegacyGarden::Boardwalk => {
            surfaces.push(route(
                Kind::Timber,
                2.3,
                winding(site, 1.6, |z| 2.8 * (z * 0.39).sin()),
                false,
            ));
        }
        LegacyGarden::Meadow => surfaces.push(walking_path(site)),
    }
    surfaces
}

#[test]
fn legacy_surfaces_are_editable_after_json_or_ron_import() {
    use crate::park::Park;
    for (name, count) in [("Meadow", 1), ("Boardwalk", 1), ("Plaza", 5), ("Lagoon", 3)] {
        let json = format!(r#"{{"name":"test","garden":"{name}","path":true,"items":[]}}"#);
        let ron = format!(r#"(name:"test",garden:{name},path:true,items:[])"#);
        let mut park: Park = serde_json::from_str(&json).unwrap();
        assert_eq!(park, ron::from_str(&ron).unwrap());
        assert_eq!(park.surfaces.len(), count);
        super::garden::validate(&park.surfaces, park.site).unwrap();
        park.surfaces.clear();
        let saved = serde_json::to_string(&park).unwrap();
        assert_eq!(park, serde_json::from_str(&saved).unwrap());
    }
    let pond_only = legacy(LegacyGarden::Lagoon, false, Site::default());
    assert_eq!(pond_only.len(), 1);
    assert_eq!(pond_only[0].kind, Kind::Water);
}
