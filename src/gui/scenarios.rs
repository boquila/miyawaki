//! Opening a scenario is a single undoable replacement. Everything planted
//! below becomes a normal editable item or patch, including the curved beds.
use super::*;
use crate::{
    park::Random,
    terrain::garden::{Garden, deck},
};
use glam::vec3;
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Example {
    Native,
    Family,
    Lagoon,
    Plaza,
    Pocket,
    Reserve,
}
use Example::*;

pub(super) const EXAMPLES: [(Example, &str, &str, &str); 6] = [
    (
        Native,
        "native",
        "Parque Nativo",
        "Original garden  ·  Spring, year 6",
    ),
    (
        Family,
        "people",
        "Paseo en familia",
        "Walk with scale figures  ·  Spring, year 6",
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
];

fn ellipse(x: f32, z: f32, w: f32, h: f32) -> Vec<Point> {
    (0..24)
        .map(|i| {
            let a = TAU * i as f32 / 24.;
            [x + w * a.cos(), z + h * a.sin()]
        })
        .collect()
}
fn base(name: &str, garden: Garden, width: f32, depth: f32) -> Park {
    Park {
        name: name.into(),
        garden,
        path: true,
        site: Site { width, depth },
        ..Park::empty()
    }
}
fn plant(p: &mut Park, rng: &mut Random, id: &str, x: f32, z: f32) {
    if p.site.contains([x, z]) && !p.garden.excludes(p.path, p.site, x, z) {
        p.add(id, x, z, rng.range(0., TAU));
    }
}
fn lagoon() -> Park {
    let mut p = base("Laguna del Sur", Garden::Lagoon, 32., 24.);
    let mut rng = Random(72);
    for i in 0..28 {
        let a = TAU * (i as f32 + 0.28) / 28.;
        if a.sin() > 0.68 && a.cos() > -0.18 {
            continue;
        }
        let r = rng.range(9.4, 11.3);
        let id = [
            "coigue", "arrayan", "ulmo", "canelo", "notro", "fuinque", "avellano",
        ][i % 7];
        plant(&mut p, &mut rng, id, 1.35 * r * a.cos(), r * a.sin());
    }
    for i in 0..66 {
        let a = i as f32 * TAU / 66.;
        let id = [
            "chilco",
            "murtilla",
            "taique",
            "siete-camisas",
            "chaura",
            "michay",
        ][(i / 3) % 6];
        let r = rng.range(8.65, 10.1);
        plant(&mut p, &mut rng, id, 1.36 * r * a.cos(), r * a.sin());
    }
    for i in 0..174 {
        let a = i as f32 * TAU / 174.;
        let id = [
            "junquillo",
            "calle-calle",
            "amancay",
            "junquillo",
            "nalca",
            "calle-calle",
            "chilco",
            "huilli",
        ][(i / 6) % 8];
        let id = if id == "nalca" && i % 6 != 1 {
            "junquillo"
        } else {
            id
        };
        let r = rng.range(4.65, 5.86);
        plant(&mut p, &mut rng, id, 1.36 * r * a.cos(), r * a.sin());
    }
    for a in [0.12_f32, 2.38, 4.87] {
        p.add(
            BENCH,
            1.36 * 6.3 * a.cos(),
            6.3 * a.sin(),
            (-a.cos() / 1.36).atan2(-a.sin()),
        );
    }
    p
}
fn plaza() -> Park {
    let mut p = base("Plaza del Sol", Garden::Plaza, 30., 24.);
    let mut rng = Random(91);
    p.add("palma-chilena", 0., 0., 0.);
    for i in 0..48 {
        let a = TAU * i as f32 / 48.;
        let r = rng.range(0.9, 2.05);
        plant(
            &mut p,
            &mut rng,
            ["alstroemeria", "flechilla", "chagualillo", "coiron"][i % 4],
            r * a.cos(),
            r * a.sin(),
        );
    }
    for sx in [-1., 1.] {
        for sz in [-1., 1.] {
            for (id, x, z) in [
                ("palma-chilena", 5., 5.),
                ("quillay", 11.6, 3.),
                ("maiten", 3., 9.),
                ("roble", 10., 9.),
                ("hualo", 13.5, 7.),
            ] {
                plant(&mut p, &mut rng, id, sx * x, sz * z);
            }
            p.add(BENCH, sx * 4.05, sz * 4.05, (-sx).atan2(-sz));
            for i in 0..68 {
                let a = rng.range(0.2, PI * 0.5 - 0.2);
                let r = rng.range(6.7, 8.75);
                let id = [
                    "coiron",
                    "azulillo",
                    "salvia",
                    "chagual",
                    "maicillo",
                    "huilli",
                    "alstroemeria",
                    "romerillo",
                ][(i / 3) % 8];
                plant(&mut p, &mut rng, id, sx * r * a.cos(), sz * r * a.sin());
            }
        }
    }
    p
}
fn pocket(community: &Recipe) -> Park {
    let mut p = base("Bosque de Bolsillo", Garden::Boardwalk, 26., 22.);
    let mut rng = Random(947);
    for (i, (x, z, w, h)) in [
        (-7.5, -5.7, 4.3, 3.8),
        (5.8, -6.8, 5.2, 3.1),
        (-6.3, 1.6, 4.3, 3.3),
        (8.3, 0.6, 3.4, 2.9),
        (5.4, 6.8, 5.3, 3.2),
        (-5.3, 7.7, 5.2, 2.2),
    ]
    .into_iter()
    .enumerate()
    {
        let mut recipe = community.clone();
        recipe.density = 0.45;
        recipe.cluster_m = 1.5;
        p.patches.push(Patch {
            points: ellipse(x, z, w * 0.45, h * 0.39),
            recipe,
            seed: (i + 2) as u32 * 32771,
            prior_spacing: None,
            swaps: Default::default(),
        });
    }
    for (x, z, id) in [
        (-10., -7., "quillay"),
        (10., -8., "maiten"),
        (-9., 3., "quillay"),
        (11., 2., "maiten"),
        (8., 8., "quillay"),
        (-9., 8., "peumo"),
    ] {
        plant(&mut p, &mut rng, id, x, z);
    }
    for i in 0..145 {
        let z = rng.range(-10.8, 10.8);
        let x = deck(z) + if i % 2 == 0 { 1. } else { -1. } * rng.range(1.7, 2.45);
        plant(
            &mut p,
            &mut rng,
            [
                "flechilla",
                "alstroemeria",
                "maicillo",
                "salvia",
                "azulillo",
            ][(i / 4) % 5],
            x,
            z,
        );
    }
    p.add(BENCH, 0.3, 3.8, PI * 0.5);
    p.add(BENCH, -0.05, -4., -PI * 0.5);
    p
}
impl Gui {
    pub(super) fn scenario(&mut self, example: Example) -> Result<(), String> {
        let mut p = match example {
            Native | Family => Park::demo(),
            Lagoon => lagoon(),
            Plaza => plaza(),
            Pocket => pocket(self.grove_recipe()?),
            Reserve => planner::example()?,
        };
        if example == Pocket {
            p.care.dry = true;
            p.care.soil = crate::establishment::Soil::Compacted;
            let mut seasons = self.care.model.schedule(p.care);
            seasons[2].dry = true;
            p.care.schedule = Some(seasons);
            p.enable_method(&self.catalog, &self.care.model)?;
        }
        p.validate(&self.catalog)?;
        self.replace(p);
        self.gallery = false;
        self.grid = false;
        self.care.tab = care::editor::Tab::Plan;
        self.care.summer = 2;
        self.season = if example == Plaza {
            Season::Autumn
        } else {
            Season::Spring
        };
        self.set_year(match example {
            Lagoon => 8.,
            Plaza => 9.,
            Pocket => 5.,
            _ => 6.,
        });
        match example {
            Native => {}
            Family => {
                self.walking = true;
                self.set_people();
            }
            Lagoon | Plaza | Pocket => {
                self.god.tilt = if example == Pocket { 0.78 } else { 0.92 };
                self.god.yaw = if example == Plaza { 0.33 } else { -0.41 };
                self.person = garden_camera(self.park.garden);
                self.set_people();
            }
            Reserve => {
                self.open_planner();
                self.choose_patch(Some(0));
            }
        }
        Ok(())
    }
    pub(super) fn grove_recipe(&self) -> Result<&Recipe, String> {
        self.planner
            .templates
            .iter()
            .find(|r| r.name == "Miyawaki grove")
            .ok_or_else(|| "Restore Miyawaki grove in data/templates.json and press F5".to_string())
    }
}
pub(super) fn garden_camera(garden: Garden) -> Camera {
    let mut c = Camera::walker();
    match garden {
        Garden::Lagoon => {
            c.focus = vec3(3.7, 1.63, 6.7);
            c.yaw = 1.17;
        }
        Garden::Plaza => {
            c.focus = vec3(0., 1.63, 11.);
            c.yaw = -0.13;
        }
        Garden::Boardwalk => {
            c.focus = vec3(deck(10.), 1.63, 10.);
            c.yaw = -0.64;
        }
        Garden::Meadow => {}
    }
    c
}

impl Gui {
    pub(super) fn gallery_view(&mut self, ui: &Ui, full: Rect) {
        let p = ui.painter();
        if self.previews.is_empty() {
            let files: [&[u8]; 6] = [
                include_bytes!("../../assets/scenarios/native.png"),
                include_bytes!("../../assets/scenarios/people.png"),
                include_bytes!("../../assets/scenarios/lagoon.png"),
                include_bytes!("../../assets/scenarios/plaza.png"),
                include_bytes!("../../assets/scenarios/pocket.png"),
                include_bytes!("../../assets/scenarios/reserve.png"),
            ];
            for (file, (_, id, _, _)) in files.into_iter().zip(EXAMPLES) {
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
        let width = (full.width() - 84.)
            .min(1180.)
            .min((full.height() - 222.) * 2.52);
        let x = full.center().x - width * 0.5;
        let y = full.top() + 25.;
        left(p, pos2(x, y + 15.), "Scenarios", 27., INK, true);
        left(
            p,
            pos2(x, y + 48.),
            "Choose an editable design. Ctrl+Z restores your previous planting.",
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
        let w = (width - 36.) / 3.;
        let h = ((full.height() - 142.) * 0.5).min(w * 0.75 + 68.);
        for (i, (example, id, title, caption)) in EXAMPLES.into_iter().enumerate() {
            let b = rect(
                x + (i % 3) as f32 * (w + 18.),
                y + 71. + (i / 3) as f32 * (h + 17.),
                w,
                h,
            );
            let resp = hit(ui, b, ("scenario", id));
            panel(p, b);
            let bounds = rect(b.left() + 4., b.top() + 4., w - 8., h - 69.);
            let mut size = bounds.size();
            if example != Family {
                size.x = size.y * 4. / 3.;
                size.y = bounds.height();
            }
            let preview = Rect::from_center_size(bounds.center(), size);
            let color = match example {
                Plaza => Color32::from_rgb(233, 231, 219),
                _ => Color32::from_rgb(222, 232, 231),
            };
            p.rect_filled(bounds, 8, color);
            let crop = if example == Family {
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
            if resp.hovered() {
                p.rect_stroke(b, 10, Stroke::new(2., GREEN), StrokeKind::Inside);
            }
            left(p, b.left_bottom() + vec2(16., -44.), title, 17., INK, true);
            left(
                p,
                b.left_bottom() + vec2(16., -21.),
                caption,
                13.,
                MUTED,
                false,
            );
            center(p, b.right_bottom() - vec2(23., 43.), "→", 19., GREEN, true);
            if resp.clicked() {
                if let Err(e) = self.scenario(example) {
                    self.notify(ui.ctx(), e);
                }
                ui.ctx().request_repaint();
            }
        }
    }
}
