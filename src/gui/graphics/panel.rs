use super::*;

impl Graphics {
    fn choose(&mut self, mode: Mode) {
        self.prefs.mode = mode;
        self.session = None;
        self.check = mode == Mode::Auto;
        self.pace = Pace::default();
    }

    fn label(&self) -> &'static str {
        match self.prefs.mode {
            Mode::Auto => self.automatic().label(),
            Mode::Custom => "Custom",
            Mode::Fixed(p) => p.label(),
        }
    }

    pub(in crate::gui) fn controls(&mut self, ui: &mut Ui) {
        ui.visuals_mut().selection.bg_fill = TINT;
        ui.spacing_mut().interact_size.y = 25.;
        ui.spacing_mut().item_spacing.y = 6.;
        let mut mode = self.prefs.mode;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 3.;
            let mut select = |value, text, width| {
                let active = mode == value;
                let label =
                    RichText::new(text)
                        .size(13.5)
                        .strong()
                        .color(if active { WHITE } else { INK });
                let button = Button::new(label)
                    .fill(if active { GREEN } else { PALE })
                    .corner_radius(6);
                if ui.add_sized([width, 32.], button).clicked() {
                    mode = value;
                }
            };
            select(Mode::Auto, "Auto", 56.);
            for (p, width) in Preset::ALL.into_iter().zip([63., 85., 68., 52., 86.]) {
                select(Mode::Fixed(p), p.label(), width);
            }
            select(Mode::Custom, "Custom", 74.);
        });
        if mode != self.prefs.mode {
            self.choose(mode);
        }
        ui.horizontal(|ui| {
            let name = match self.prefs.mode {
                Mode::Auto if self.check && self.prefs.measured.is_none() => "Auto will test this display when you apply".to_owned(),
                Mode::Auto => format!("Auto   ·   {}   ·   Target {} fps", self.label(), self.target_fps()),
                _ => format!("{}   ·   Fixed quality", self.label()),
            };
            let status = ui.label(RichText::new(name).color(GREEN).strong());
            if let Some(result) = &self.prefs.measured && let Some(ms) = result.draw_ms {
                status.on_hover_text(format!(
                    "Sample walk on {}\n{} took {:.1} ms per park draw at the 75th percentile. Excludes menus and display time.",
                    result.adapter, result.preset.label(), ms
                ));
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let b = Button::new(RichText::new("Run auto setup").color(GREEN).strong()).fill(TINT);
                if ui.add_sized([133.,28.],b).on_hover_text("After Apply, time a short sample walk at this window size. Your design stays open.").clicked() {
                    self.choose(Mode::Auto);
                    self.check = true;
                    self.prefs.measured = None;
                }
            });
        });
        ui.separator();
        let initial = self.quality();
        let mut q = initial;
        let o = &mut q.options;
        ui.horizontal(|ui| {
            ui.strong("Plant detail");
            ui.add_space(18.);
            for (p, name) in [
                (Plants::Full, "Full"),
                (Plants::Simple, "Standard"),
                (Plants::Sparse, "Reduced"),
            ] {
                ui.selectable_value(&mut q.plants, p, name);
            }
        });
        ui.horizontal(|ui| {
            ui.strong("3D resolution");
            ui.add_space(5.);
            for scale in [50, 67, 75, 85, 100] {
                ui.selectable_value(&mut o.scale, scale, format!("{scale}%"));
            }
        });
        ui.separator();
        ui.columns(2, |cols| {
            let a = &mut cols[0];
            a.strong("Scene");
            a.checkbox(&mut o.shadows, "Sun shadows");
            a.checkbox(&mut o.reflections, "Water reflections")
                .on_hover_text("Draw reflected trees when water is visible.");
            a.checkbox(&mut o.water_motion, "Water motion")
                .on_hover_text("Animate ripples. Turn this off to let quiet pond views rest.");
            a.checkbox(&mut o.grass, "Grass blades in Walk");
            a.checkbox(&mut o.wind, "Wind in Walk");
            a.checkbox(&mut o.msaa, "Anti-aliasing (MSAA)")
                .on_hover_text(
                    "Uses multiple samples where supported. Large buffers may use a single sample.",
                );
            let b = &mut cols[1];
            b.strong("Lighting");
            b.checkbox(&mut o.post, "Cinematic lighting")
                .on_hover_text("Enables HDR lighting, lens focus and the effects below.");
            b.add_enabled_ui(o.post, |ui| {
                ui.checkbox(&mut o.occlusion, "Ambient occlusion");
                ui.add_enabled_ui(o.shadows, |ui| {
                    ui.checkbox(&mut o.sunbeams, "Sunbeams in Walk");
                })
                .response
                .on_disabled_hover_text("Turn on sun shadows to enable beams.");
                ui.checkbox(&mut o.bloom, "Bloom");
            })
            .response
            .on_disabled_hover_text("Turn on cinematic lighting to use these effects.");
            b.checkbox(&mut self.prefs.show_fps, "Show frame rate in motion");
        });
        if q != initial {
            self.prefs.custom = q;
            self.choose(Mode::Custom);
        }
        ui.separator();
        let note = if self.forced {
            "MIYAWAKI_GRAPHICS overrides saved graphics for this session."
        } else if self.prefs.mode == Mode::Auto {
            "Auto can reduce quality during slow movement. Exports keep full detail."
        } else {
            "Changing an effect selects Custom. Menus and exports stay sharp."
        };
        ui.label(RichText::new(note).size(13.).color(MUTED));
    }

    pub(in crate::gui) fn counter(&self, ui: &Ui, r: Rect) {
        if self.prefs.show_fps
            && let Some(fps) = self.pace.fps
        {
            let box_rect = rect(r.left() + 20., r.top() + 108., 163., 28.);
            ui.painter().rect_filled(
                box_rect,
                7,
                Color32::from_rgba_unmultiplied(14, 39, 33, 224),
            );
            center(
                ui.painter(),
                box_rect.center(),
                format!("{fps} fps   ·   {}", self.label()),
                13.,
                WHITE,
                true,
            );
        }
    }
}
