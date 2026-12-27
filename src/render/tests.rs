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
fn ground_reprojection_tracks_window_origin_zoom_and_each_photo_sample() {
    let rect = viewport();
    for zoom in [1., Camera::MAX_WALK_ZOOM] {
        let camera = Camera {
            focus: vec3(487., 1.63, -446.),
            zoom,
            ..Camera::walker()
        };
        let forward = -vec3(camera.yaw.sin(), 0., camera.yaw.cos());
        for (left, bottom) in [(0, 0), (43, 83)] {
            for sample in STILL_GRID.into_iter().chain([[0., 0.]]) {
                let vp = shifted_projection(camera.matrix(rect), 1085, 718, sample);
                let plane = ground_from_pixel(vp, 1085, 718, left, bottom);
                for d in [6., 23., 88.] {
                    let p = camera.focus.with_y(0.) + forward * d + Vec3::X;
                    let screen = vp.project_point3(p).truncate() + glam::Vec2::ONE;
                    let pixel =
                        screen * glam::vec2(542.5, 359.) + glam::vec2(left as f32, bottom as f32);
                    let h = plane * pixel.extend(1.);
                    let error = (h.truncate() / h.z).distance(glam::vec2(p.x, p.z));
                    assert!(error < 0.00015 * d, "{error} m at {d} m, zoom {zoom}");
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
        camera: Camera::walker(),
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
