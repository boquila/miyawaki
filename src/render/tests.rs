use super::*;
use crate::{catalog::Season, mesh::Daylight, terrain::garden::Kind};
use egui::{Pos2, Rect, vec2};
use glam::vec3;

fn viewport() -> Rect {
    Rect::from_min_size(Pos2::ZERO, vec2(1085., 718.))
}

#[test]
fn photo_samples_preserve_depth_and_average_to_the_original_view() {
    let rect = viewport();
    for camera in [Camera::walker(), Camera::default()] {
        let vp = camera.matrix(rect);
        for depth in [0.2, 0.95, 0.999] {
            let point = vp.inverse().project_point3(vec3(0.21, 0.27, depth));
            let original = vp.project_point3(point);
            let mut center = Vec3::ZERO;
            for offset in STILL_GRID {
                let shifted = shifted_projection(vp, 1085, 718, offset);
                let sample = shifted.project_point3(point);
                assert_eq!(sample.z, original.z);
                assert!(((sample.x - original.x) * 542.5 - offset[0]).abs() < 0.02);
                assert!(((sample.y - original.y) * 359. - offset[1]).abs() < 0.02);
                center += sample;
            }
            assert!((center / STILL_GRID.len() as f32).distance(original) < 0.00005);
        }
    }
}

#[test]
fn clipped_floor_covers_exactly_the_walk_rays_that_hit_the_site() {
    use crate::planting::Site;
    use glam::{DVec2, Vec3Swizzles, dvec2};
    let rect = viewport();
    for site in [
        Site::default(),
        Site::LARGE,
        Site {
            width: 1000.,
            depth: 1000.,
        },
    ] {
        for zoom in [1., Camera::MAX_WALK_ZOOM] {
            for (yaw, tilt, x, z) in [
                (0., -1.1, 0., 0.), // Entirely sky.
                (0.32, 0.13, 0., 0.),
                (-0.62, 0.47, 0.7, 0.9),
                (2.31, 1.36, 1., 1.), // Standing at the corner.
            ] {
                let camera = Camera {
                    focus: vec3(x * site.x(), 1.63, z * site.z()),
                    yaw,
                    tilt,
                    zoom,
                    ..Camera::walker()
                };
                for sample in STILL_GRID.into_iter().chain([[0., 0.]]) {
                    let vp = shifted_projection(camera.matrix(rect), 1085, 718, sample);
                    let (floor, count) = floor::visible(vp, site, 0.25);
                    let polygon: Vec<_> = floor[..count]
                        .iter()
                        .map(|&[x, y, z, c]| {
                            assert_eq!((y, c), (0., 0.25));
                            let point = vp.project_point3(vec3(x, y, z));
                            assert!(point.abs().max_element() < 1.0002);
                            point.truncate().as_dvec2()
                        })
                        .collect();
                    let inv = vp.as_dmat4().inverse();
                    let inside = |p: DVec2| {
                        count >= 3
                            && (0..count).all(|i| {
                                let a = polygon[i];
                                let b = polygon[(i + 1) % count];
                                (b - a).perp_dot(p - a) >= -1e-8
                            })
                    };
                    for ix in -9..=9 {
                        for iy in -9..=9 {
                            let p = dvec2(ix as f64 + 0.25, iy as f64 + 0.33) / 10.;
                            let a = inv.project_point3(p.extend(-1.));
                            let b = inv.project_point3(p.extend(1.));
                            let t = a.y / (a.y - b.y);
                            let q = a.lerp(b, t).xz().abs();
                            let hit = (0. ..=1.).contains(&t)
                                && q.x <= site.x() as f64
                                && q.y <= site.z() as f64;
                            assert_eq!(inside(p), hit, "{p}, zoom {zoom}, tilt {tilt}, {site:?}");
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn reflection_keeps_the_waterline_fixed_in_both_projections() {
    let water = Kind::Water.height();
    for cam in [Camera::walker(), Camera::default()] {
        let vp = cam.matrix(viewport());
        let mirror = reflected_projection(vp);
        for height in [0., 0.1, 1.8, 8.] {
            let actual = mirror.project_point3(vec3(2., water + height, -1.));
            let expected = vp.project_point3(vec3(2., water - height, -1.));
            assert!(actual.distance(expected) < 0.0001);
        }
    }
}

#[test]
fn walking_shadows_track_light_and_remain_on_the_texel_lattice() {
    let mut scene = Scene::default();
    let mut view = View {
        lod_eye: None,
        camera: Camera::walker(),
        options: Options::detail(),
        still: false,
        focus_metres: None,
        daylight: Daylight::Day,
        water_visible: false,
        water_time: 0.,
        breeze: 0.,
        grid: false,
        selected: None,
        ghost: None,
        preview: Mesh::default(),
    };
    for season in Season::ALL {
        scene.mesh.season = season;
        for size in [shadow_resolution(true), shadow_resolution(false)] {
            let mut last = Mat4::ZERO;
            for light in [Daylight::Morning, Daylight::Day, Daylight::Golden] {
                view.daylight = light;
                let setup = |v: &View| {
                    Lighting::new(
                        &scene,
                        v,
                        v.camera.matrix(viewport()),
                        size,
                        Eye::new(v.camera, viewport()),
                    )
                };
                let lighting = setup(&view);
                let matrix = lighting.light;
                assert_ne!(last, matrix);
                last = matrix;
                view.camera.yaw += 0.35;
                view.camera.focus += Vec3::X * 0.1;
                assert_eq!(matrix, setup(&view).light);

                let sample = vec3(3.71, 1., -6.26);
                let base = matrix.project_point3(sample);
                let caster = matrix.project_point3(sample + lighting.sun * 2.);
                assert!(caster.z < base.z);
                assert!(caster.truncate().distance(base.truncate()) < 0.0001);
                for offset in [matrix.w_axis.x, matrix.w_axis.y] {
                    let texels = offset * size as f32 * 0.5;
                    assert!((texels - texels.round()).abs() < 0.001);
                }
            }
        }
    }
}

#[test]
fn occlusion_footprint_matches_one_vertical_pixel() {
    let rect = viewport();
    for cam in [Camera::walker(), Camera::default()] {
        let inverse = cam.matrix(rect).inverse();
        for z in [0., 0.8, 0.994] {
            let ndc = vec3(-0.2, 0.46, z);
            let one_pixel = Vec3::Y * (2. / rect.height());
            let actual = inverse
                .project_point3(ndc)
                .distance(inverse.project_point3(ndc + one_pixel));
            let w = (inverse * ndc.extend(1.)).w;
            // Keep the conversion in post.frag valid if projections change.
            let expected = 2. * inverse.y_axis.truncate().length() / rect.height() / w;
            assert!((actual - expected).abs() < 0.0001);
        }
    }
}
