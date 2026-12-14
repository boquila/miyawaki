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
        let search = rect(x, y + 55., w, 37.);
        p.rect(search, 8, PALE, Stroke::new(1., LINE), StrokeKind::Inside);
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
                .hint_text("Name, trait, season or mix")
                .frame(Frame::NONE)
                .desired_width(w - 64.)
                .font(FontId::proportional(14.)),
        );
        if hit(
            ui,
            rect(search.left(), search.top(), 31., search.height()),
            "search_icon",
        )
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
        }
        let query = search_key(&self.search);
        let mixes: Vec<_> = self
            .planner
            .templates
            .iter()
            .chain(&self.planner.custom)
            .filter(|t| !query.is_empty() && search_key(&t.name).contains(&query))
            .collect();
        p.line_segment(
            [pos2(x, y + 138.), pos2(x + w, y + 138.)],
            Stroke::new(1., LINE),
        );
        if query.is_empty() {
            for (j, (group, name)) in [
                (Some(Group::Tree), "Trees"),
                (Some(Group::Shrub), "Shrubs"),
                (Some(Group::Flower), "Flowers"),
                (None, "Objects"),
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
                    response.clone().on_hover_text("Flowers and grasses");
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
        } else {
            left(
                &p,
                pos2(x, y + 117.),
                "All matching assets",
                13.5,
                MUTED,
                true,
            );
        }
        let list = rect(x, y + 153., w, r.height() - 255.);
        let mut child = ui.new_child(UiBuilder::new().max_rect(list));
        child.set_clip_rect(list);
        let mut choice = None;
        let mut first = None;
        ScrollArea::vertical()
            .id_salt(("catalog", self.tab.map(|g| g as u8), query.is_empty()))
            .auto_shrink([false, false])
            .show(&mut child, |ui| {
                let mut j = 0;
                let gap = 10.;
                let tile = (w - gap) * 0.5;
                let row_h = tile * 0.91 + gap;
                let origin = ui.cursor().min;
                for (id, name, scientific, group) in self
                    .catalog
                    .plants
                    .iter()
                    .map(|s| {
                        (
                            s.id.as_str(),
                            s.name.as_str(),
                            s.scientific.as_str(),
                            Some(s.group),
                        )
                    })
                    .chain([(BENCH, "Park bench", "Wood & cast iron", None)])
                {
                    if query.is_empty() {
                        if group != self.tab {
                            continue;
                        }
                    } else if !mixes
                        .iter()
                        .any(|mix| mix.mix.iter().any(|(plant, _)| plant == id))
                        && !search_key(&format!(
                            "{name} {scientific} {id} {}",
                            self.catalog
                                .get(id)
                                .map(|s| format!(
                                    "{:?} {:?} {:?} {:?} {:?} {} {}",
                                    s.habit,
                                    s.bloom,
                                    s.leaf_shape,
                                    s.phyllotaxis,
                                    s.inflorescence,
                                    s.signature,
                                    s.rasgos_pollination.as_deref().unwrap_or("")
                                ))
                                .unwrap_or_default()
                        ))
                        .contains(&query)
                    {
                        continue;
                    }
                    let card = rect(
                        origin.x + (j % 2) as f32 * (tile + gap),
                        origin.y + (j / 2) as f32 * row_h,
                        tile,
                        row_h - gap,
                    );
                    if j == 0 {
                        first = Some(id);
                    }
                    j += 1;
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
                            if active { 1.8 } else { 1. },
                            if response.hovered() || active {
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
                    } else {
                        icon(
                            p,
                            card.right_top() + vec2(-14., 14.),
                            Icon::Plus,
                            if response.hovered() || active {
                                GREEN
                            } else {
                                Color32::from_rgb(132, 153, 140)
                            },
                        );
                    }
                    let text = p.with_clip_rect(p.clip_rect().intersect(card.shrink(2.)));
                    center(
                        &text,
                        card.center_bottom() - vec2(0., 29.),
                        name,
                        14.,
                        INK,
                        true,
                    );
                    let font =
                        ((tile - 6.) / (scientific.chars().count() as f32 * 0.5)).clamp(9., 11.8);
                    center(
                        &text,
                        card.center_bottom() - vec2(0., 13.),
                        scientific,
                        font,
                        MUTED,
                        false,
                    );
                    if response.clicked() {
                        choice = Some(id.to_string());
                    }
                    let description = self
                        .catalog
                        .get(id)
                        .map(|s| {
                            format!(
                                "{}\n{:?}   ·   {}",
                                s.signature,
                                self.season,
                                s.status(self.season, self.year)
                            )
                        })
                        .unwrap_or_else(|| "Wood & cast iron".to_owned());
                    let action = if comparing && id != BENCH {
                        "Click to compare"
                    } else {
                        "Click to place in the park"
                    };
                    response
                        .on_hover_text(format!("{name}  ·  {scientific}\n{description}\n{action}"));
                }
                if j == 0 {
                    center(
                        ui.painter(),
                        list.center_top() + vec2(0., 26.),
                        "No matches",
                        14.,
                        MUTED,
                        false,
                    );
                }
                ui.allocate_space(vec2(w, ((j + 1) / 2) as f32 * row_h));
            });
        if enter && !query.is_empty() {
            choice = first.map(str::to_owned);
            if choice.is_none() {
                field.request_focus();
            }
        }
        let footer = rect(x, r.bottom() - 46., w, 32.);
        let open = rect(x, r.bottom() - 91., w, 39.);
        let resp = hit(ui, open, "planner")
            .on_hover_text("Draw areas, edit planting rules or try a 20 ha design");
        p.rect_filled(open, 9, if resp.hovered() { INK } else { GREEN });
        icon(&p, open.left_center() + vec2(23., 0.), Icon::Patch, WHITE);
        left(
            &p,
            open.left_center() + vec2(44., -1.),
            "Patch planner",
            14.5,
            WHITE,
            true,
        );
        icon(&p, open.right_center() - vec2(21., 0.), Icon::Plus, WHITE);
        if resp.clicked() {
            self.open_planner();
            return;
        }

        p.line_segment(
            [
                pos2(0., r.bottom() - 101.),
                pos2(r.right(), r.bottom() - 101.),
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
        icon(&p, footer.left_center() + vec2(24., 0.), Icon::Patch, GREEN);
        left(
            &p,
            footer.left_center() + vec2(43., -1.),
            "Quick bed",
            14.5,
            GREEN,
            true,
        );
        left(
            &p,
            footer.right_center() - vec2(124., 1.),
            "12 plants  ·  4 m²",
            12.5,
            MUTED,
            false,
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
            if let Some(c) = &mut self.comparison
                && id != PATCH
                && id != BENCH
            {
                c.ids[c.active] = id;
                c.active = 1 - c.active;
                return;
            }
            self.comparison = None;
            let turn_off = !enter && self.brush.as_ref() == Some(&id);
            self.cancel();
            if !turn_off {
                self.brush = Some(id);
            }
        }
    }
}
