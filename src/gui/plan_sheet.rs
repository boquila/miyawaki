//! North-up presentation export. The editor camera and selected patch stay intact.
use super::*;

const KEY: f32 = 268.;
const MARGIN: f32 = 40.;
pub(super) fn camera(r: Rect, site: Site) -> Camera {
    let mut cam = Camera {
        yaw: 0.,
        tilt: 1.569,
        focus: glam::Vec3::ZERO,
        ..Default::default()
    };
    let ppm = ((r.width() - KEY - 2. * MARGIN) / site.width)
        .min((r.height() - 144.) / site.depth)
        .max(0.001);
    cam.zoom = cam.height(r) * ppm / r.height();
    cam.focus.x = -KEY / 2. / ppm;
    cam
}

fn badge(p: &Painter, at: Pos2, i: usize) {
    let b = Rect::from_center_size(at, vec2(if i >= 99 { 34. } else { 27. }, 27.));
    p.rect(b, 8, INK, Stroke::new(1.3, WHITE), StrokeKind::Inside);
    center(p, at, i + 1, 13., WHITE, true);
}

impl Gui {
    pub(super) fn export_plan_png(&mut self, ctx: &Context) {
        self.playing = false;
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("Planting plan", &["png"])
            .set_file_name(format!(
                "{} - Plan - Year {:.1}.png",
                files::file_stem(&self.park.name),
                self.year
            ))
            .save_file()
        {
            self.export = Some(path);
            self.export_plan = true;
            ctx.request_repaint();
        }
    }

    pub(super) fn plan_sheet(&self, p: &Painter, r: Rect, cam: Camera) {
        let project = |[x, z]: Point| cam.screen(r, glam::vec3(x, 0., z));
        let site = self.park.site;
        let ppm = r.height() / cam.height(r);
        let x = r.left() + 24.;
        let y = r.top();
        let col = r.left() + KEY;
        let bottom = r.bottom();
        let key = rect(r.left(), y, KEY, r.height());
        p.rect_filled(key, 0, WHITE);
        p.line_segment([key.right_top(), key.right_bottom()], Stroke::new(1., LINE));
        let heading = p.layout(
            self.park.name.clone(),
            FontId::new(22., FontFamily::Name("strong".into())),
            INK,
            KEY - 46.,
        );
        p.with_clip_rect(rect(x, y + 20., KEY - 44., 60.))
            .galley(pos2(x, y + 21.), heading, INK);
        left(
            p,
            pos2(x, y + 97.),
            format!("Year {:.1}   ·   {:?}", self.year, self.season),
            15.,
            GREEN,
            true,
        );
        let area = if site.area() >= 10_000. {
            format!("{:.2} ha", site.area() / 10000.)
        } else {
            format!("{:.1} m²", site.area())
        };
        left(
            p,
            pos2(x, y + 125.),
            format!("{} × {} m    ·    {area}", site.width, site.depth),
            13.,
            MUTED,
            true,
        );
        let count =
            self.park.items.iter().filter(|o| o.id != BENCH).count() + self.plan.plants.len();
        left(
            p,
            pos2(x, y + 155.),
            format!("{} plants", planner::quantity(count)),
            18.,
            INK,
            true,
        );
        p.line_segment(
            [pos2(x, y + 178.), pos2(col - 22., y + 178.)],
            Stroke::new(1., LINE),
        );
        left(p, pos2(x, y + 199.), "Planting patches", 14., INK, true);
        label(
            p,
            pos2(col - 22., y + 199.),
            "Plants",
            12.5,
            MUTED,
            true,
            Align2::RIGHT_CENTER,
        );
        let limit = ((r.height() - 315.) / 39.).max(0.) as usize;
        let mut occupied: Vec<Pos2> = Vec::new();
        let mut visible = 0;
        for (i, (patch, counts)) in self.park.patches.iter().zip(&self.plan.counts).enumerate() {
            let pts: Vec<_> = patch.points.iter().copied().map(project).collect();
            let at = pts.iter().fold(Vec2::ZERO, |a, q| a + q.to_vec2()) / pts.len() as f32;
            p.add(Shape::closed_line(
                pts.clone(),
                Stroke::new(3.2, Color32::from_black_alpha(96)),
            ));
            p.add(Shape::closed_line(pts, Stroke::new(1.6, WHITE)));
            if i < limit {
                let cy = y + 234. + i as f32 * 39.;
                badge(p, pos2(x + 13., cy), i);
                let name = p.with_clip_rect(rect(x + 34., cy - 17., 128., 34.));
                left(
                    &name,
                    pos2(x + 35., cy - 8.),
                    &patch.recipe.name,
                    12.8,
                    INK,
                    true,
                );
                let a = crate::planting::area(&patch.points);
                let area = if a >= 10000. {
                    format!("{:.2} ha", a / 10000.)
                } else {
                    format!("{a:.1} m²")
                };
                left(p, pos2(x + 35., cy + 8.), area, 11.8, MUTED, false);
                label(
                    p,
                    pos2(col - 22., cy),
                    planner::quantity(counts.iter().sum()),
                    12.,
                    INK,
                    true,
                    Align2::RIGHT_CENTER,
                );
            }
            if occupied
                .iter()
                .all(|other| other.distance(at.to_pos2()) > 34.)
            {
                occupied.push(at.to_pos2());
                badge(p, at.to_pos2(), i);
                visible += 1;
            }
        }
        let n = self.park.patches.len();
        if n == 0 {
            left(
                p,
                pos2(x, y + 234.),
                "Individual placements only",
                13.,
                MUTED,
                false,
            );
        } else if n > limit || visible < n {
            left(
                p,
                pos2(x, bottom - 80.),
                "See CSV for the full patch list.",
                12.,
                MUTED,
                false,
            );
        }
        if self.scene.sampled {
            left(
                p,
                pos2(x, bottom - 58.),
                "Sampled view  ·  full counts",
                12.,
                MUTED,
                false,
            );
        }
        logo(p, pos2(x + 10., bottom - 27.));
        left(p, pos2(x + 34., bottom - 28.), "Miyawaki", 16., INK, true);
        let north = pos2(r.right() - 45., y + 48.);
        center(p, north - vec2(0., 25.), "N", 13., INK, true);
        p.arrow(north + vec2(0., 12.), vec2(0., -24.), Stroke::new(2., INK));
        let metres = [0.5, 1., 2., 5., 10., 20., 50., 100., 200.]
            .into_iter()
            .rev()
            .find(|d| ppm * d <= 145.)
            .unwrap_or(0.5);
        let a = pos2(col + 32., bottom - 28.);
        let b = a + vec2(ppm * metres, 0.);
        let stroke = Stroke::new(2., INK);
        p.line_segment([a, b], stroke);
        for at in [a, b] {
            p.line_segment([at - vec2(0., 6.), at], stroke);
        }
        left(p, a - vec2(0., 18.), format!("{metres} m"), 13., INK, true);
    }
}

#[test]
fn export_fits_site_and_keeps_ground_scale() {
    for site in [
        Site::default(),
        Site::LARGE,
        Site {
            width: 24.,
            depth: 1000.,
        },
    ] {
        let r = rect(0., 0., 970., 640.);
        let cam = camera(r, site);
        let mut pts = site
            .corners()
            .into_iter()
            .map(|[x, z]| cam.screen(r, glam::vec3(x, 0., z)));
        assert!(pts.all(|p| p.x >= KEY + MARGIN - 0.1
            && p.x <= r.right() - MARGIN + 0.1
            && p.y > 65.
            && p.y < r.bottom() - 65.));
        let projected = cam.screen(r, glam::Vec3::X) - cam.screen(r, glam::Vec3::ZERO);
        assert!((projected.x - r.height() / cam.height(r)).abs() < 0.001);
    }
}
