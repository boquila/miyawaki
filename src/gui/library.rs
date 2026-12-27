use super::*;

// Spanish names and mix labels are also searchable from an ASCII keyboard.
pub(super) fn search_key(text: &str) -> String {
    text.trim()
        .to_lowercase()
        .chars()
        .map(|c| match c {
            'á' => 'a',
            'é' => 'e',
            'í' => 'i',
            'ó' => 'o',
            'ú' | 'ü' => 'u',
            'ñ' => 'n',
            _ => c,
        })
        .collect()
}

// Exact common names must win over prefixes in other species' Latin names
// (e.g. Alstroemeria and Amancay / Alstroemeria aurea).
pub(super) fn name_rank(query: &str, name: &str, scientific: &str, id: &str) -> Option<u8> {
    if query.is_empty() {
        return Some(0);
    }
    [name, scientific, id]
        .into_iter()
        .filter_map(|s| {
            let key = search_key(s);
            if key == query {
                Some(0)
            } else if key.starts_with(query) {
                Some(1)
            } else if key.contains(query) {
                Some(2)
            } else {
                None
            }
        })
        .min()
}

// Habitat hits follow all name matches so an exact name still wins in
// the library, the change-plant picker and patch recipes.
pub(super) fn species_rank(query: &str, s: &Species) -> Option<u8> {
    use crate::catalog::Form;
    // Both forms share a library tab with other plants. Search for them
    // directly in either language, including the patch and swap pickers.
    let form = matches!(
        (s.form, query),
        (Form::Fern, "fern" | "ferns" | "helecho" | "helechos")
            | (Form::Cactus, "cactus" | "cacti" | "cactacea" | "cactaceas")
    );
    name_rank(query, &s.name, &s.scientific, &s.id)
        .or_else(|| (form || search_key(&s.habitat).contains(query)).then_some(3))
}

// Indices remain valid through season, age and care edits. Rebuilding the
// portraits on catalog reload also clears this cache.
#[derive(Default)]
pub(super) struct Search {
    key: Option<(String, Option<Group>, usize, bool)>,
    matches: Vec<(u8, usize)>,
    cursor: usize,
}

impl Search {
    fn sync(
        &mut self,
        catalog: &Catalog,
        planner: &planner::Planner,
        text: &str,
        tab: Option<Group>,
        comparing: bool,
    ) -> bool {
        if let Some((previous, group, mixes, compare)) = &self.key
            && previous == text
            && *group == tab
            && *mixes == planner.custom.len()
            && *compare == comparing
        {
            return false;
        }
        self.key = Some((text.to_owned(), tab, planner.custom.len(), comparing));
        self.cursor = 0;
        self.matches.clear();
        let query = search_key(text);
        let mixes: Vec<_> = planner
            .templates
            .iter()
            .chain(&planner.custom)
            .filter(|t| !query.is_empty() && search_key(&t.name).contains(&query))
            .collect();
        for (i, s) in catalog.plants.iter().enumerate() {
            if query.is_empty() {
                if tab == Some(s.group) || (comparing && tab.is_none()) {
                    self.matches.push((0, i));
                }
                continue;
            }
            // A mix title such as "dry valley" can also occur in habitat
            // notes for unrelated species. Put its members after names.
            let rank = species_rank(&query, s);
            if let Some(rank @ 0..=2) = rank {
                self.matches.push((rank, i));
            } else if mixes
                .iter()
                .any(|mix| mix.mix.iter().any(|(id, _)| id == &s.id))
            {
                self.matches.push((3, i));
            } else if rank.is_some() {
                self.matches.push((4, i));
            } else if search_key(&format!(
                "{:?} {:?} {:?} {:?} {:?} {:?} {:?} {} {}",
                s.group,
                s.form,
                s.habit,
                s.bloom,
                s.leaf_shape,
                s.phyllotaxis,
                s.inflorescence,
                s.signature,
                s.rasgos_pollination.as_deref().unwrap_or("")
            ))
            .contains(&query)
            {
                self.matches.push((5, i));
            }
        }
        // The bench follows the last plant, outside the catalog.
        if !comparing
            && (!query.is_empty() || tab.is_none())
            && let Some(rank) = name_rank(&query, "Park bench", "Wood & cast iron", BENCH)
        {
            self.matches.push((rank, catalog.plants.len()));
        }
        if !query.is_empty() {
            self.matches.sort_unstable();
        }
        true
    }
}

// Measure the actual typeface. Wide names on a laptop should fit without
// silently losing their distinguishing last word.
pub(super) fn fitted_name(p: &Painter, at: Pos2, width: f32, text: &str, scientific: bool) {
    let (mut font, color) = if scientific {
        (FontId::proportional(11.8), MUTED)
    } else {
        (FontId::new(14., FontFamily::Name("strong".into())), INK)
    };
    let mut line = p.layout_no_wrap(text.into(), font.clone(), color);
    if line.size().x > width {
        font.size = (font.size * (width - 1.) / line.size().x).max(9.);
        let mut job = egui::text::LayoutJob::simple_singleline(text.into(), font, color);
        job.wrap = egui::text::TextWrapping::truncate_at_width(width);
        line = p.layout_job(job);
    }
    p.galley(at - line.size() * 0.5, line, color);
}

impl Gui {
    pub(super) fn library(&mut self, ui: &mut Ui, r: Rect) {
        let x = r.left() + 17.;
        let y = r.top();
        let w = r.width() - 34.;
        let p = ui.painter().clone();
        p.line_segment([r.right_top(), r.right_bottom()], Stroke::new(1., LINE));
        left(&p, pos2(x, y + 30.), "Asset library", 20., INK, true);
        let btn = rect(x + w - 95., y + 15., 95., 32.);
        let toggle = hit(ui, btn, "compare_toggle");
        let comparing = self.comparison.is_some();
        p.rect_filled(
            btn,
            8,
            if comparing {
                GREEN
            } else if toggle.hovered() {
                LINE
            } else {
                TINT
            },
        );
        center(
            &p,
            btn.center(),
            if comparing { "Back to park" } else { "Compare" },
            13.,
            if comparing { WHITE } else { GREEN },
            true,
        );
        if toggle.clicked() {
            if comparing {
                self.comparison = None;
            } else {
                self.compare();
            }
        }
        let comparing = self.comparison.is_some();
        if !comparing && self.tab.is_none() && self.library_search.key.as_ref().is_some_and(|k| k.3)
        {
            // In Compare the fourth tab is "All", never land on Objects when returning.
            self.tab = self
                .selection_species()
                .map(|s| s.group)
                .or(Some(Group::Tree));
        }
        let search = rect(x, y + 55., w, 37.);
        let focus = ui
            .ctx()
            .memory(|m| m.has_focus(Id::unique("library_search")));
        p.rect(
            search,
            8,
            PALE,
            Stroke::new(1., if focus { GREEN } else { LINE }),
            StrokeKind::Inside,
        );
        let search_hit = hit(ui, search, "search_padding");
        icon(
            &p,
            search.left_center() + vec2(18., 0.),
            Icon::Search,
            MUTED,
        );
        let field = ui.place(
            search.shrink2(vec2(32., 6.)),
            TextEdit::singleline(&mut self.search)
                .id(Id::unique("library_search"))
                .hint_text("Name, habitat, trait or mix")
                .frame(Frame::NONE)
                .desired_width(w - 64.)
                .font(FontId::proportional(14.)),
        );
        if search_hit
            .on_hover_text("Search the library  (Ctrl+F)")
            .clicked()
        {
            field.request_focus();
        }
        let enter = field.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
        if !self.search.is_empty()
            && tool(
                ui,
                rect(search.right() - 31., search.top() + 4., 28., 28.),
                Icon::Close,
                "Clear search",
                false,
            )
        {
            self.search.clear();
            field.request_focus();
        }
        let searching = !self.search.trim().is_empty();
        p.line_segment(
            [pos2(x, y + 138.), pos2(x + w, y + 138.)],
            Stroke::new(1., LINE),
        );
        if !searching {
            for (j, (group, name)) in [
                (Some(Group::Tree), "Trees"),
                (Some(Group::Shrub), "Shrubs"),
                (Some(Group::Flower), "Flowers"),
                (None, if comparing { "All" } else { "Objects" }),
            ]
            .into_iter()
            .enumerate()
            {
                let tab = rect(x + j as f32 * w / 4., y + 100., w / 4., 38.);
                let response = hit(ui, tab, name);
                if response.clicked() {
                    self.tab = group;
                }
                if group == Some(Group::Flower) {
                    response.clone().on_hover_text("Flowers, grasses and ferns");
                } else if group == Some(Group::Shrub) {
                    response.clone().on_hover_text("Shrubs and cacti");
                }
                let active = self.tab == group;
                center(
                    &p,
                    tab.center(),
                    name,
                    13.4,
                    if active || response.hovered() {
                        GREEN
                    } else {
                        MUTED
                    },
                    true,
                );
                if active {
                    p.rect_filled(
                        rect(tab.left() + 4., tab.bottom() - 2., tab.width() - 8., 3.),
                        2,
                        GREEN,
                    );
                }
            }
        }
        let results = &mut self.library_search;
        let reset = results.sync(
            &self.catalog,
            &self.planner,
            &self.search,
            self.tab,
            comparing,
        );
        let count = results.matches.len();
        let keys = searching && field.has_focus();
        let down = keys && ui.input(|i| i.key_pressed(Key::ArrowDown));
        let up = keys && ui.input(|i| i.key_pressed(Key::ArrowUp));
        if down {
            results.cursor = (results.cursor + 1).min(count.saturating_sub(1));
        }
        if up {
            results.cursor = results.cursor.saturating_sub(1);
        }
        if searching {
            left(
                &p,
                pos2(x, y + 117.),
                format!("{count} found"),
                13.,
                MUTED,
                true,
            );
            if keys && count > 0 {
                label(
                    &p,
                    pos2(x + w, y + 117.),
                    if comparing {
                        "↑ ↓   Enter to compare"
                    } else {
                        "↑ ↓   Enter to place"
                    },
                    12.5,
                    GREEN,
                    true,
                    Align2::RIGHT_CENTER,
                );
            }
        }
        let list = rect(
            x,
            y + 153.,
            w,
            r.height() - if comparing { 170. } else { 215. },
        );
        let mut child = ui.new_child(UiBuilder::new().max_rect(list));
        child.set_clip_rect(list);
        let mut choice = None;
        let mut scroll = ScrollArea::vertical()
            .id_salt(("catalog", self.tab.map(|g| g as u8), searching, comparing))
            .animated(false)
            .auto_shrink([false, false]);
        if reset && searching {
            scroll = scroll.vertical_scroll_offset(0.);
        }
        scroll.show(&mut child, |ui| {
            let gap = 10.;
            let tile = (w - gap) * 0.5;
            let row_h = tile * 0.91 + gap;
            let origin = ui.cursor().min;
            // Keep Enter tied to a visible card after wheel-scrolling.
            if (keys || enter) && !reset && !up && !down {
                let top = origin.y + (results.cursor / 2) as f32 * row_h;
                if top + row_h - gap <= list.top() || top >= list.bottom() {
                    let row = ((list.top() - origin.y) / row_h).ceil().max(0.) as usize;
                    results.cursor = (row * 2).min(count.saturating_sub(1));
                }
            }
            for (j, &(_, index)) in results.matches.iter().enumerate() {
                let species = self.catalog.plants.get(index);
                let (id, name, scientific) = species
                    .map_or((BENCH, "Park bench", "Wood & cast iron"), |s| {
                        (s.id.as_str(), s.name.as_str(), s.scientific.as_str())
                    });
                let card = rect(
                    origin.x + (j % 2) as f32 * (tile + gap),
                    origin.y + (j / 2) as f32 * row_h,
                    tile,
                    row_h - gap,
                );
                let target = j == results.cursor && searching;
                if target && enter {
                    choice = Some(id.to_owned());
                }
                if target && (up || down) {
                    ui.scroll_to_rect(card, None);
                }
                if !ui.is_rect_visible(card) {
                    continue;
                }
                let response = hit(ui, card, id);
                let slot = self
                    .comparison
                    .as_ref()
                    .and_then(|c| c.ids.iter().position(|v| v == id));
                let active = slot.is_some() || self.brush.as_deref() == Some(id);
                let p = ui.painter();
                p.rect(
                    card,
                    10,
                    if active {
                        TINT
                    } else {
                        Color32::from_rgb(248, 250, 247)
                    },
                    Stroke::new(
                        if active || target && keys { 1.8 } else { 1. },
                        if response.hovered() || active || target && keys {
                            GREEN
                        } else {
                            LINE
                        },
                    ),
                    StrokeKind::Inside,
                );
                let size = card.height() - 44.;
                let at = card.center_top() + vec2(0., size / 2. + 5.);
                p.add(Shape::ellipse_filled(
                    at + vec2(0., size * 0.45),
                    vec2(size * 0.27, size * 0.043),
                    Color32::from_black_alpha(20),
                ));
                p.image(
                    self.thumbs[id].id(),
                    Rect::from_center_size(at, Vec2::splat(size)),
                    rect(0., 0., 1., 1.),
                    WHITE,
                );
                if let Some(idx) = slot {
                    let at = card.right_top() + vec2(-15., 15.);
                    p.circle_filled(at, 10., GREEN);
                    center(p, at, if idx == 0 { "A" } else { "B" }, 11.5, WHITE, true);
                } else if !active && (response.hovered() || target && keys) {
                    icon(p, card.right_top() + vec2(-14., 14.), Icon::Plus, GREEN);
                }
                fitted_name(
                    p,
                    card.center_bottom() - vec2(0., 29.),
                    tile - 8.,
                    name,
                    false,
                );
                fitted_name(
                    p,
                    card.center_bottom() - vec2(0., 13.),
                    tile - 8.,
                    scientific,
                    true,
                );
                if response.clicked() {
                    choice = Some(id.to_owned());
                } else if comparing && slot.is_none() && response.hovered() {
                    self.preview.comparison = Some(id.to_owned());
                }
                response.on_hover_ui(|ui| {
                    ui.strong(format!("{name}  ·  {scientific}"));
                    if let Some(s) = species {
                        ui.label(&s.signature);
                        if !s.habitat.is_empty() {
                            ui.label(&s.habitat);
                        }
                        ui.label(format!(
                            "{:?}   ·   {}",
                            self.season,
                            s.status(self.season, self.year)
                        ));
                    }
                    ui.label(if slot.is_some() {
                        "Select this column"
                    } else if comparing {
                        "Click to compare"
                    } else if active {
                        "Click to finish placing"
                    } else {
                        "Click to place in the park"
                    });
                });
            }
            if count == 0 {
                center(
                    ui.painter(),
                    list.center_top() + vec2(0., 26.),
                    "No matches",
                    14.,
                    MUTED,
                    false,
                );
            }
            ui.allocate_space(vec2(w, count.div_ceil(2) as f32 * row_h));
        });
        if enter && choice.is_none() {
            field.request_focus();
        }
        if let Some(c) = &mut self.comparison {
            if let Some(id) = choice {
                if let Some(slot) = c.ids.iter().position(|v| v == &id) {
                    c.active = slot;
                } else {
                    c.ids[c.active] = id;
                    c.active = 1 - c.active;
                }
            }
            return;
        }
        let footer = rect(x, r.bottom() - 49., w, 36.);
        p.line_segment(
            [
                pos2(0., r.bottom() - 61.),
                pos2(r.right(), r.bottom() - 61.),
            ],
            Stroke::new(1., LINE),
        );
        let patch = hit(ui, footer, PATCH)
            .on_hover_text("Plant 12 trees and shrubs together on a 2 × 2 m plot");
        let active = self.brush.as_deref() == Some(PATCH);
        p.rect(
            footer,
            10,
            TINT,
            Stroke::new(
                1.,
                if active || patch.hovered() {
                    GREEN
                } else {
                    TINT
                },
            ),
            StrokeKind::Inside,
        );
        icon(&p, footer.left_center() + vec2(19., 0.), Icon::Patch, GREEN);
        left(
            &p,
            footer.left_center() + vec2(36., -1.),
            "Quick bed  ·  12 plants",
            14.5,
            GREEN,
            true,
        );
        if patch.clicked() {
            let mut sample = Park::empty();
            sample.patch(0., 0.);
            if let Err(e) = sample.validate(&self.catalog) {
                self.notify(ui.ctx(), e);
            } else {
                choice = Some(PATCH.into());
            }
        }
        if let Some(id) = choice {
            let turn_off = !enter && self.brush.as_ref() == Some(&id);
            self.cancel();
            if !turn_off {
                self.brush = Some(id);
            }
        }
    }
}

#[test]
fn habitat_search_accepts_ascii_and_keeps_species_names_first() {
    let catalog = Catalog::embedded();
    let mut fern = catalog.get("ampe").unwrap().clone();
    fern.habitat = "Moist forests near Aysén".into();
    assert_eq!(species_rank("aysen", &fern), Some(3));
    assert_eq!(species_rank("ampe", &fern), Some(0));
    assert_eq!(species_rank("lophosoria", &fern), Some(1));
    assert_eq!(species_rank("desert", &fern), None);
    for (query, expected) in [
        ("helechos", "ampe"),
        ("ferns", "costilla-de-vaca"),
        ("cacti", "sandillon"),
        ("cactáceas", "quisco"),
    ] {
        let hits: Vec<_> = catalog
            .plants
            .iter()
            .filter(|s| species_rank(&search_key(query), s).is_some())
            .map(|s| s.id.as_str())
            .collect();
        assert!(hits.contains(&expected) && hits.len() >= 5);
    }
    let mut search = Search::default();
    let planner = planner::Planner::new(&catalog, None, &mut None);
    search.sync(&catalog, &planner, "valdivian", Some(Group::Flower), false);
    assert!(
        search
            .matches
            .iter()
            .any(|&(_, i)| catalog.plants[i].id == "tineo")
    );
}

#[test]
fn library_prioritizes_names_and_refreshes_for_new_mixes() {
    let catalog = Catalog::embedded();
    let mut planner = planner::Planner::new(&catalog, None, &mut None);
    let mut search = Search::default();
    let tab = Some(Group::Tree);
    assert!(search.sync(&catalog, &planner, "ALSTROEMERIA", tab, false));
    assert_eq!(catalog.plants[search.matches[0].1].name, "Alstroemeria");
    assert!(
        search
            .matches
            .iter()
            .any(|&(_, i)| catalog.plants[i].id == "amancay")
    );
    let query = "Mixed shade 17";
    assert!(search.sync(&catalog, &planner, query, tab, false));
    assert!(search.matches.is_empty());
    assert!(!search.sync(&catalog, &planner, query, tab, false));
    planner.custom.push(Recipe {
        name: query.into(),
        mix: vec![("arrayan".into(), 1)],
        density: 1.,
        cluster_m: 0.,
    });
    assert!(search.sync(&catalog, &planner, query, tab, false));
    assert_eq!(catalog.plants[search.matches[0].1].id, "arrayan");
    search.sync(&catalog, &planner, "", None, false);
    assert_eq!(search.matches, vec![(0, catalog.plants.len())]);
    search.sync(&catalog, &planner, "", None, true);
    assert_eq!(search.matches.len(), catalog.plants.len());
    assert!(
        search
            .matches
            .iter()
            .all(|&(_, i)| i < catalog.plants.len())
    );
}
