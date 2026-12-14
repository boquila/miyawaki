use egui::*;

pub const INK: Color32 = Color32::from_rgb(27, 52, 45);
pub const MUTED: Color32 = Color32::from_rgb(95, 114, 108);
pub const LINE: Color32 = Color32::from_rgb(219, 228, 223);
pub const TINT: Color32 = Color32::from_rgb(229, 243, 235);
pub const GREEN: Color32 = Color32::from_rgb(23, 110, 78);
pub const WHITE: Color32 = Color32::WHITE;
pub const PALE: Color32 = Color32::from_rgb(244, 247, 245);

pub fn setup(ctx: &Context) {
    ctx.set_theme(Theme::Light);
    let mut defs = FontDefinitions::default();
    for (family, name, paths) in [
        (
            FontFamily::Proportional,
            "body",
            [
                "C:/Windows/Fonts/segoeui.ttf",
                "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
                "/System/Library/Fonts/Supplemental/Arial.ttf",
            ],
        ),
        (
            FontFamily::Name("strong".into()),
            "heading",
            [
                "C:/Windows/Fonts/seguisb.ttf",
                "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
                "/System/Library/Fonts/Supplemental/Arial Bold.ttf",
            ],
        ),
    ] {
        let mut fallback = defs.families[&FontFamily::Proportional].clone();
        if let Some(data) = paths.iter().find_map(|p| std::fs::read(p).ok()) {
            defs.font_data
                .insert(name.into(), FontData::from_owned(data).into());
            fallback.insert(0, name.into());
        }
        defs.families.insert(family, fallback);
    }
    ctx.set_fonts(defs);
    let mut v = Visuals::light();
    v.selection.bg_fill = GREEN;
    v.override_text_color = Some(INK);
    v.window_fill = WHITE;
    ctx.set_visuals(v);
}
pub fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::from_min_size(pos2(x, y), vec2(w, h))
}
pub fn label(
    p: &Painter,
    pos: Pos2,
    text: impl ToString,
    size: f32,
    c: Color32,
    bold: bool,
    align: Align2,
) {
    let family = if bold {
        FontFamily::Name("strong".into())
    } else {
        FontFamily::Proportional
    };
    p.text(pos, align, text.to_string(), FontId::new(size, family), c);
}
pub fn left(p: &Painter, pos: Pos2, text: impl ToString, size: f32, c: Color32, bold: bool) {
    label(p, pos, text, size, c, bold, Align2::LEFT_CENTER);
}
pub fn center(p: &Painter, pos: Pos2, text: impl ToString, size: f32, c: Color32, bold: bool) {
    label(p, pos, text, size, c, bold, Align2::CENTER_CENTER);
}
pub fn panel(p: &Painter, r: Rect) {
    for (expand, alpha) in [(6., 3), (3., 5), (1., 10)] {
        p.rect_filled(
            r.translate(vec2(0., 2.)).expand(expand),
            12,
            Color32::from_black_alpha(alpha),
        );
    }
    p.rect_filled(r, 10, WHITE);
}

pub fn hit(ui: &Ui, r: Rect, id: impl std::hash::Hash + std::fmt::Debug) -> Response {
    ui.interact(r, ui.scope_id().with(id), Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand)
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    Camera,
    Plus,
    Minus,
    Fit,
    Grid,
    Redo,
    Undo,
    Folder,
    Save,
    Down,
    God,
    Walk,
    Search,
    Play,
    Pause,
    Close,
    Rotate,
    Trash,
    Copy,
    Patch,
    Path,
    Help,
    Tree,
}
pub fn icon(p: &Painter, at: Pos2, i: Icon, c: Color32) {
    let point = |x, y| at + vec2(x, y);
    let stroke = Stroke::new(1.65, c);
    let path = |pts: &[(f32, f32)]| {
        p.add(Shape::line(
            pts.iter().map(|&(x, y)| point(x, y)).collect(),
            stroke,
        ));
    };
    let circle = |x, y, r| {
        p.circle_stroke(point(x, y), r, stroke);
    };
    use Icon::*;
    match i {
        Path => {
            path(&[
                (-8., 8.),
                (-7., 4.),
                (-3., 1.),
                (2., -2.),
                (3., -5.),
                (2., -8.),
            ]);
            path(&[(1., 8.), (2., 5.), (6., 1.), (7., -3.), (5., -8.)]);
        }
        Camera => {
            path(&[
                (-8., -4.),
                (-4., -4.),
                (-2., -7.),
                (2., -7.),
                (4., -4.),
                (8., -4.),
                (8., 6.),
                (-8., 6.),
                (-8., -4.),
            ]);
            circle(0., 0.5, 3.);
        }
        Plus | Minus => {
            path(&[(-6., 0.), (6., 0.)]);
            if i == Plus {
                path(&[(0., -6.), (0., 6.)]);
            }
        }
        Down => path(&[(-4., -2.), (0., 2.), (4., -2.)]),
        Close => {
            path(&[(-5., -5.), (5., 5.)]);
            path(&[(-5., 5.), (5., -5.)]);
        }
        Fit => {
            for x in [-1., 1.] {
                for y in [-1., 1.] {
                    path(&[(x * 3., y * 7.), (x * 7., y * 7.), (x * 7., y * 3.)]);
                }
            }
        }
        Grid => {
            for x in [-7., 1.] {
                for y in [-7., 1.] {
                    p.rect_stroke(
                        Rect::from_min_size(point(x, y), vec2(6., 6.)),
                        1,
                        Stroke::new(1.3, c),
                        StrokeKind::Inside,
                    );
                }
            }
        }
        Undo | Redo => {
            let s = if i == Undo { 1. } else { -1. };
            path(&[(-3. * s, -7.), (-7. * s, -3.), (-3. * s, 1.)]);
            path(&[
                (-7. * s, -3.),
                (2. * s, -3.),
                (5. * s, -2.),
                (7. * s, 1.),
                (7. * s, 3.),
                (5. * s, 6.),
                (1. * s, 6.),
            ]);
        }
        Folder => path(&[
            (-8., 6.),
            (-8., -6.),
            (-2., -6.),
            (0., -4.),
            (7., -4.),
            (7., -1.),
            (-5., -1.),
            (-8., 6.),
            (6., 6.),
            (9., -1.),
            (7., -1.),
        ]),
        Save => {
            path(&[
                (-7., -7.),
                (4., -7.),
                (7., -4.),
                (7., 7.),
                (-7., 7.),
                (-7., -7.),
            ]);
            path(&[(-3., 7.), (-3., 1.), (3., 1.), (3., 7.)]);
            path(&[(-3., -7.), (-3., -3.), (2., -3.), (2., -7.)]);
        }
        God => {
            path(&[(0., -8.), (8., -4.), (0., 0.), (-8., -4.), (0., -8.)]);
            path(&[(-8., 0.), (0., 4.), (8., 0.)]);
            path(&[(-8., 4.), (0., 8.), (8., 4.)]);
        }
        Walk => {
            circle(2., -7., 1.65);
            path(&[(-6., 0.), (-4., -3.), (0., -4.), (3., 0.), (6., 1.)]);
            path(&[(0., -4.), (-1., 1.), (-5., 8.)]);
            path(&[(-1., 1.), (3., 4.), (4., 8.)]);
        }
        Search => {
            circle(-1.6, -1.6, 5.6);
            path(&[(2.4, 2.4), (7., 7.)]);
        }
        Play => {
            p.add(Shape::convex_polygon(
                vec![point(-4., -7.), point(7., 0.), point(-4., 7.)],
                c,
                Stroke::NONE,
            ));
        }
        Pause => {
            for x in [-3., 3.] {
                p.rect_filled(Rect::from_center_size(point(x, 0.), vec2(3.5, 13.)), 1, c);
            }
        }
        Rotate => {
            path(&[(7., -7.), (7., -2.), (2., -2.)]);
            let pts: Vec<_> = (0..23)
                .map(|k| {
                    let a = k as f32 * 0.24 + 0.2;
                    (6.5 * a.cos(), 6.5 * a.sin())
                })
                .collect();
            path(&pts);
        }
        Trash => {
            path(&[(-7., -5.), (7., -5.)]);
            path(&[(-5., -5.), (-4., 7.), (4., 7.), (5., -5.)]);
            path(&[(-2., -5.), (-2., -8.), (2., -8.), (2., -5.)]);
        }
        Copy => {
            for x in [-7., -3.] {
                p.rect_stroke(
                    Rect::from_min_size(point(x, x), vec2(10., 10.)),
                    2,
                    stroke,
                    StrokeKind::Inside,
                );
            }
        }
        Tree | Patch => {
            for x in if i == Patch { vec![-5., 4.] } else { vec![0.] } {
                path(&[
                    (x, -8.),
                    (x - 4., -1.),
                    (x - 2., -1.),
                    (x - 5., 4.),
                    (x + 5., 4.),
                    (x + 2., -1.),
                    (x + 4., -1.),
                    (x, -8.),
                ]);
                path(&[(x, 4.), (x, 8.)]);
            }
        }
        Help => {
            circle(0., 0., 8.);
            center(p, at, "?", 13., c, true);
        }
    }
}
pub fn tool(ui: &Ui, r: Rect, i: Icon, tip: &str, active: bool) -> bool {
    tool_response(ui, r, i, tip, active).clicked()
}
pub fn tool_response(ui: &Ui, r: Rect, i: Icon, tip: &str, active: bool) -> Response {
    let response = hit(ui, r, tip).on_hover_text(tip);
    if active || response.hovered() {
        ui.painter()
            .rect_filled(r, 7, if active { TINT } else { PALE });
    }
    icon(
        ui.painter(),
        r.center(),
        i,
        if active { GREEN } else { INK },
    );
    response
}
pub fn logo(p: &Painter, at: Pos2) {
    let pt = |x, y| at + vec2(x, y);
    for (k, col) in [(-1., GREEN), (1., Color32::from_rgb(108, 169, 66))] {
        let dy = if k > 0. { -5. } else { 0. };
        p.add(Shape::convex_polygon(
            vec![
                pt(0., 11. + dy),
                pt(-0.2 * k, 3. + dy),
                pt(2. * k, -3. + dy),
                pt(7. * k, -7. + dy),
                pt(15. * k, -9. + dy),
                pt(14. * k, 0. + dy),
                pt(10. * k, 6. + dy),
                pt(5. * k, 9. + dy),
            ],
            col,
            Stroke::NONE,
        ));
        p.line_segment(
            [pt(0., 10. + dy), pt(k * 10., -3. + dy)],
            Stroke::new(1.4, WHITE),
        );
    }
    p.line_segment([pt(0., 13.), pt(0., 5.)], Stroke::new(2., GREEN));
}
