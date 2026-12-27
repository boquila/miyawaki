use super::*;

impl Gui {
    // Hover relights the current GPU scene without rebuilding its plants
    // or committing the preview to the saved design.
    pub(super) fn daylight_bar(&mut self, ui: &Ui, r: Rect) -> Daylight {
        let bar = rect(r.right() - 337., r.top() + 66., 259., 35.);
        let p = ui.painter();
        panel(p, bar);
        let mut shown = self.daylight;
        let mut x = bar.left() + 3.;
        for (light, label, width, tip) in [
            (Daylight::Morning, "Morning", 78., "Low light from the east"),
            (Daylight::Day, "Day", 76., "Daylight with seasonal shadows"),
            (
                Daylight::Golden,
                "Golden hour",
                99.,
                "Warm light from the west",
            ),
        ] {
            let b = rect(x, bar.top() + 3., width, 29.);
            x += width;
            let response = hit(ui, b, ("light", label)).on_hover_text(tip);
            if self.preview.hovering(&response) {
                shown = light;
            }
            if response.clicked() {
                self.daylight = light;
                shown = light;
                ui.ctx().request_repaint();
            }
            let active = self.daylight == light;
            if active || response.hovered() {
                p.rect_filled(b, 7, if active { TINT } else { PALE });
            }
            let col = if active { GREEN } else { MUTED };
            if light == Daylight::Day {
                symbol(p, b.center() - vec2(15., 0.), Season::Summer, col);
            }
            let dx = if light == Daylight::Day { 10. } else { 0. };
            center(p, b.center() + vec2(dx, -0.5), label, 13., col, true);
        }
        shown
    }

    pub(super) fn season_bar(&mut self, ui: &Ui, r: Rect) {
        let p = ui.painter();
        let width = if r.width() > 850. { 101. } else { 90. };
        let bar = rect(
            r.right() - 86. - 4. * width,
            r.top() + 16.,
            width * 4. + 8.,
            43.,
        );
        panel(p, bar);
        for (i, s) in Season::ALL.into_iter().enumerate() {
            let item = rect(
                bar.left() + 4. + i as f32 * width,
                bar.top() + 4.,
                width,
                35.,
            );
            let active = self.season == s;
            let name = format!("{s:?}");
            let resp =
                hit(ui, item, &name).on_hover_text(format!("{name} in Chile   ·   {}", s.months()));
            let (col, bg) = match s {
                Season::Spring => (GREEN, TINT),
                Season::Summer => (
                    Color32::from_rgb(160, 98, 8),
                    Color32::from_rgb(255, 243, 210),
                ),
                Season::Autumn => (
                    Color32::from_rgb(168, 72, 23),
                    Color32::from_rgb(253, 232, 212),
                ),
                Season::Winter => (
                    Color32::from_rgb(44, 100, 147),
                    Color32::from_rgb(224, 239, 250),
                ),
            };
            if active || resp.hovered() {
                p.rect_filled(item, 7, if active { bg } else { PALE });
            }
            let x = item.left_center() + vec2(16. + (width - 90.) * 0.5, 0.);
            symbol(p, x, s, col);
            left(
                p,
                x + vec2(14., -0.6),
                name,
                13.4,
                if active { col } else { MUTED },
                true,
            );
            if !active && self.preview.choice(&resp, || Change::Season(s)) {
                self.season = s;
                self.dirty = true;
                ui.ctx().request_repaint();
            }
        }
    }

    pub(super) fn export_png(&mut self, ctx: &Context) {
        if self.unfinished_patch(ctx) {
            return;
        }
        self.playing = false;
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("PNG", &["png"])
            .set_file_name(format!(
                "{} - {:?} - Year {:.1}.png",
                files::file_stem(&self.park.name),
                self.season,
                self.year
            ))
            .save_file()
        {
            self.export = Some(path);
            ctx.request_repaint();
        }
    }
}

fn symbol(p: &Painter, c: Pos2, s: Season, col: Color32) {
    let stroke = Stroke::new(1.45, col);
    let ray = |i: usize, n: usize| Vec2::angled(std::f32::consts::TAU * i as f32 / n as f32);
    match s {
        Season::Spring => {
            for i in 0..5 {
                p.circle_filled(c + ray(i, 5) * 4.3, 2.9, col);
            }
            p.circle_filled(c, 1.8, WHITE);
        }
        Season::Summer => {
            p.circle_stroke(c, 4., stroke);
            for i in 0..8 {
                let d = ray(i, 8);
                p.line_segment([c + d * 6., c + d * 8.], stroke);
            }
        }
        Season::Autumn => {
            p.add(Shape::convex_polygon(
                [
                    (-5., 5.),
                    (-6., 1.),
                    (-5., -3.),
                    (-1., -5.),
                    (6., -7.),
                    (6., -2.),
                    (5., 2.),
                    (2., 5.),
                    (-2., 6.),
                ]
                .map(|(x, y)| c + vec2(x, y))
                .to_vec(),
                col,
                Stroke::NONE,
            ));
            p.line_segment(
                [c + vec2(-7., 8.), c + vec2(3., -4.)],
                Stroke::new(1.3, WHITE),
            );
            p.line_segment([c + vec2(-7., 8.), c + vec2(-4., 5.)], stroke);
        }
        Season::Winter => {
            for i in 0..6 {
                let d = ray(i, 6);
                p.line_segment([c, c + d * 8.], stroke);
                for k in [-1., 1.] {
                    p.line_segment(
                        [c + d * 4., c + d * 6. + d.rot90() * k * 2.],
                        Stroke::new(1.2, col),
                    );
                }
            }
        }
    }
}
