//! Gallery entries use the same JSON design format and opening path as user files.
use super::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Example {
    Native,
    Family,
    Lagoon,
    Plaza,
    Pocket,
    Reserve,
    Arrayanes,
    Tineo,
    Quisco,
    Chanar,
}
use Example::*;

pub(super) const EXAMPLES: [(Example, &str, &str, &str); 10] = [
    (
        Native,
        "native",
        "Parque Nativo",
        "Native garden  ·  Spring, year 6",
    ),
    (
        Family,
        "people",
        "Paseo en familia",
        "Family walk  ·  Spring, year 6",
    ),
    (
        Lagoon,
        "lagoon",
        "Laguna del Sur",
        "Lakeside loop  ·  Spring, year 8",
    ),
    (
        Plaza,
        "plaza",
        "Plaza del Sol",
        "Palm court  ·  Autumn, year 9",
    ),
    (
        Pocket,
        "pocket",
        "Bosque de Bolsillo",
        "Miyawaki boardwalk  ·  Spring, year 5",
    ),
    (
        Reserve,
        "reserve",
        "Reserva Central",
        "20 ha patch plan  ·  Spring, year 6",
    ),
    (
        Arrayanes,
        "arrayanes",
        "Parque Los Arrayanes",
        "80 ha lake forest  ·  Autumn, year 16",
    ),
    (
        Tineo,
        "tineo",
        "Sendero del Tineo",
        "Valdivian forest  ·  Spring, year 14",
    ),
    (
        Quisco,
        "quisco",
        "Mirador del Quisco",
        "Rocky slope  ·  Spring, year 15",
    ),
    (
        Chanar,
        "chanar",
        "Oasis del Chañar",
        "River terrace  ·  Spring, year 9",
    ),
];

struct Source {
    path: &'static str,
    bundled: &'static str,
    preview: &'static [u8],
}

impl Example {
    fn source(self) -> Source {
        macro_rules! source {
            ($file:literal, $card:literal) => {
                Source {
                    path: concat!("data/", $file, ".json"),
                    bundled: include_str!(concat!("../../data/", $file, ".json")),
                    preview: include_bytes!(concat!("../../assets/scenarios/", $card, ".png")),
                }
            };
        }
        match self {
            Native => source!("scenarios/native", "native"),
            Family => source!("scenarios/people", "people"),
            Lagoon => source!("scenarios/lagoon", "lagoon"),
            Plaza => source!("scenarios/plaza", "plaza"),
            Pocket => source!("scenarios/pocket", "pocket"),
            Arrayanes => source!("scenarios/arrayanes", "arrayanes"),
            Tineo => source!("scenarios/tineo", "tineo"),
            Quisco => source!("scenarios/quisco", "quisco"),
            Chanar => source!("scenarios/chanar", "chanar"),
            Reserve => source!("reserva-central", "reserve"),
        }
    }
}

impl Source {
    fn design(&self) -> Result<Design, String> {
        crate::catalog::load_data(self.path, self.bundled, |json| {
            serde_json::from_str(json).map_err(|e| format!("Invalid park design. {e}"))
        })
    }
}

// The repeatable graphics check always uses the same bundled garden.
pub(super) fn calibration_park() -> Result<Park, String> {
    serde_json::from_str::<Design>(Tineo.source().bundled)
        .map(|design| design.park)
        .map_err(|error| error.to_string())
}

pub(super) fn native() -> Result<Park, String> {
    Native.source().design().map(|d| d.park)
}

pub(super) fn reserve() -> Result<Park, String> {
    Reserve.source().design().map(|d| d.park)
}

impl Gui {
    pub(super) fn scenario(&mut self, example: Example) -> Result<(), String> {
        let source = example.source();
        let design = source.design()?;
        design.park.validate(&self.catalog)?;
        self.open_design(design);
        self.gallery = false;
        Ok(())
    }

    pub(super) fn grove_recipe(&self) -> Result<&Recipe, String> {
        self.planner
            .templates
            .iter()
            .find(|r| r.name == "Miyawaki grove")
            .ok_or_else(|| "Restore Miyawaki grove in data/templates.json and press F5".to_string())
    }
    pub(super) fn gallery_view(&mut self, ui: &Ui, full: Rect) {
        let p = ui.painter();
        if self.previews.is_empty() {
            for (example, id, _, _) in EXAMPLES {
                let file = example.source().preview;
                let img = image::load_from_memory(file).unwrap().to_rgba8();
                let image = ColorImage::from_rgba_unmultiplied(
                    [img.width() as usize, img.height() as usize],
                    img.as_raw(),
                );
                self.previews.push(ui.ctx().load_texture(
                    format!("gallery-{id}"),
                    image,
                    TextureOptions::LINEAR,
                ));
            }
        }
        p.rect_filled(full, 0, PALE);
        let width = (full.width() - 68.)
            .min(1460.)
            .min((full.height() - 282.) * 3.65);
        let columns = EXAMPLES.len().div_ceil(2);
        let w = (width - 16. * (columns - 1) as f32) / columns as f32;
        let h = ((full.height() - 133.) * 0.5).min(w * 0.75 + 106.);
        let x = full.center().x - width * 0.5;
        let y = full.top() + ((full.height() - 2. * h - 88.) * 0.37).max(17.);
        left(p, pos2(x, y + 15.), "Scenarios", 27., INK, true);
        left(
            p,
            pos2(x, y + 48.),
            "Choose a design to edit or start a walk. Ctrl+Z brings back your previous park.",
            14.,
            MUTED,
            false,
        );
        let back = rect(x + width - 148., y - 2., 148., 39.);
        let new = back.translate(vec2(-160., 0.));
        let resp = hit(ui, new, "blank_park");
        p.rect_filled(new, 9, if resp.hovered() { INK } else { GREEN });
        center(p, new.center(), "+ New park", 14., WHITE, true);
        if resp.clicked() {
            self.new_park();
            ui.ctx().request_repaint();
        }
        let resp = hit(ui, back, "close_gallery");
        p.rect_filled(back, 9, if resp.hovered() { LINE } else { WHITE });
        center(p, back.center(), "Back to design", 14., GREEN, true);
        if resp.clicked() {
            self.gallery = false;
            ui.ctx().request_repaint();
        }
        for (i, (example, id, title, caption)) in EXAMPLES.into_iter().enumerate() {
            let row = i / columns;
            let count = columns.min(EXAMPLES.len() - row * columns);
            let inset = (columns - count) as f32 * (w + 16.) * 0.5;
            let b = rect(
                x + inset + (i % columns) as f32 * (w + 16.),
                y + 71. + row as f32 * (h + 17.),
                w,
                h,
            );
            let walk = rect(b.right() - 70., b.bottom() - 38., 60., 28.);
            let resp = hit(ui, b, ("scenario", id));
            let enter = hit(ui, walk, ("walk_scenario", id))
                .on_hover_text("Start at eye level. Press H for a clear view.");
            panel(p, b);
            let bounds = rect(b.left() + 4., b.top() + 4., w - 8., h - 106.);
            let mut size = bounds.size();
            let walking = matches!(example, Family | Tineo | Quisco | Chanar);
            if !walking {
                size.x = size.y * 4. / 3.;
                size.y = bounds.height();
            }
            let preview = Rect::from_center_size(bounds.center(), size);
            let color = match example {
                Plaza | Arrayanes | Tineo => Color32::from_rgb(233, 231, 219),
                _ => Color32::from_rgb(222, 232, 231),
            };
            p.rect_filled(bounds, 8, color);
            let crop = if walking {
                (1. - size.y / size.x * 4. / 3.).max(0.) * 0.5
            } else {
                0.
            };
            p.with_clip_rect(bounds).image(
                self.previews[i].id(),
                preview,
                rect(0., crop, 1., 1. - 2. * crop),
                WHITE,
            );
            if resp.hovered() || enter.hovered() {
                p.rect_stroke(b, 10, Stroke::new(2., GREEN), StrokeKind::Inside);
            }
            let (description, age) = caption.split_once("  ·  ").unwrap_or((caption, ""));
            compare::fit_left(
                p,
                b.left_bottom() + vec2(12., -80.),
                w - 24.,
                title,
                17.,
                INK,
                true,
            );
            compare::fit_left(
                p,
                b.left_bottom() + vec2(12., -58.),
                w - 24.,
                description,
                13.5,
                MUTED,
                false,
            );
            compare::fit_left(
                p,
                b.left_bottom() + vec2(12., -24.),
                w - 88.,
                age,
                12.5,
                MUTED,
                false,
            );
            p.rect_filled(walk, 7, if enter.hovered() { GREEN } else { TINT });
            center(
                p,
                walk.center(),
                "Walk →",
                13.,
                if enter.hovered() { WHITE } else { GREEN },
                true,
            );
            if resp.clicked() || enter.clicked() {
                if let Err(e) = self.scenario(example) {
                    self.notify(ui.ctx(), e);
                } else if enter.clicked() {
                    self.change_view(true);
                }
                ui.ctx().request_repaint();
            }
        }
    }
}

#[test]
fn gallery_files_round_trip_as_editable_designs() {
    let catalog = Catalog::embedded();
    for (example, _, title, _) in EXAMPLES {
        let bundled = example.source().bundled;
        let mut d: Design = serde_json::from_str(bundled).unwrap();
        assert_eq!(d.park.name, title);
        d.park.validate(&catalog).unwrap();
        assert!(!d.park.surfaces.is_empty());
        let layout = crate::terrain::garden::Layout::new(&d.park.surfaces);
        for item in &d.park.items {
            assert!(
                item.id == BENCH || !layout.excludes(item.x, item.z),
                "{title} has a plant on a path or pond: {item:?}"
            );
        }
        d.park.surfaces.clear();
        d.park.name.push_str(" copy");
        d.park.add(BENCH, 0., 0., 0.);
        let saved = serde_json::to_string(&d).unwrap();
        let copy: Design = serde_json::from_str(&saved).unwrap();
        copy.park.validate(&catalog).unwrap();
        assert_eq!(copy.park, d.park);
        assert_eq!(copy.view, d.view);
        assert_eq!(copy.year, d.year);
        assert_eq!(copy.season, d.season);
    }
}
