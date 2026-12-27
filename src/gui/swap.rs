use super::library::{fitted_name, name_rank, search_key, species_rank};
use super::*;

#[derive(Default)]
pub(super) struct Picker {
    query: String,
    opened: bool,
    keyboard: bool,
    cursor: usize,
    results: Vec<(u8, bool, usize)>,
}

impl Picker {
    pub fn example() -> Self {
        Self {
            query: "arrayan".into(),
            ..Default::default()
        }
    }

    // Order exact matches before prefixes and substrings, then prefer the current group.
    // Search only when the text changes, never on a camera or timeline tick.
    fn filter(&mut self, catalog: &Catalog, current: &Species) {
        self.cursor = 0;
        self.results.clear();
        let query = search_key(&self.query);
        for (i, s) in catalog.plants.iter().enumerate() {
            if s.id == current.id {
                continue;
            }
            let rank = if query.is_empty() {
                0
            } else if let Some(rank) = species_rank(&query, s) {
                rank
            } else {
                continue;
            };
            self.results.push((rank, s.group != current.group, i));
        }
        self.results.sort_unstable();
    }
}

impl Gui {
    fn swap_species(&mut self, species: usize) {
        self.swap = None;
        if self
            .selection_species()
            .is_none_or(|s| s.id == self.catalog.plants[species].id)
        {
            return;
        }
        let Some(target) = self.target() else {
            return;
        };
        self.edit();
        target.replace(&mut self.park, self.catalog.plants[species].id.clone());
        if let Some(stem) = &mut self.selected_stem {
            stem.species = species;
        }
    }

    pub(super) fn swap_picker(&mut self, ui: &mut Ui, bounds: Rect) {
        let Some(mut picker) = self.swap.take() else {
            return;
        };
        let Some(current) = self.selection_species() else {
            return;
        };
        let x = bounds.left() + 17.;
        let y = bounds.top();
        let w = bounds.width() - 34.;
        let p = ui.painter().clone();
        p.line_segment(
            [bounds.right_top(), bounds.right_bottom()],
            Stroke::new(1., LINE),
        );
        left(&p, pos2(x, y + 29.), "Change plant", 20., INK, true);
        let cancel = rect(x + w - 74., y + 14., 74., 32.);
        let resp = hit(ui, cancel, "cancel_swap").on_hover_text("Keep the original plant  (Esc)");
        p.rect_filled(cancel, 7, if resp.hovered() { LINE } else { PALE });
        center(&p, cancel.center(), "Cancel", 13., GREEN, true);
        if resp.clicked() {
            ui.ctx().request_repaint();
            return;
        }
        let search = rect(x, y + 259., w, 37.);
        let search_id = ui.scope_id().with("swap_search");
        let focus = ui.ctx().memory(|m| m.has_focus(search_id));
        p.rect(
            search,
            7,
            PALE,
            Stroke::new(1., if focus { GREEN } else { LINE }),
            StrokeKind::Inside,
        );
        let search_hit = hit(ui, search, "swap_padding");
        icon(
            &p,
            search.left_center() + vec2(16., 0.),
            Icon::Search,
            MUTED,
        );
        let field = ui.place(
            search.shrink2(vec2(29., 5.)),
            TextEdit::singleline(&mut picker.query)
                .id(search_id)
                .hint_text("Name or habitat")
                .font(FontId::proportional(13.))
                .frame(Frame::NONE),
        );
        let clear = !picker.query.is_empty()
            && tool(
                ui,
                rect(search.right() - 29., search.top() + 4., 27., 28.),
                Icon::Close,
                "Clear search",
                false,
            );
        if clear {
            picker.query.clear();
        }
        let reset = !picker.opened || field.changed() || clear;
        if !picker.opened
            || clear
            || search_hit.clicked()
            || ui.input(|i| i.modifiers.command && i.key_pressed(Key::F))
        {
            field.request_focus();
            picker.opened = true;
        }
        if reset {
            picker.filter(&self.catalog, current);
        }
        let results = &picker.results;
        let down = field.has_focus() && ui.input(|i| i.key_pressed(Key::ArrowDown));
        let up = field.has_focus() && ui.input(|i| i.key_pressed(Key::ArrowUp));
        if reset || up || down {
            picker.keyboard = up || down || !picker.query.is_empty();
        } else if ui.input(|i| i.pointer.delta() != Vec2::ZERO || i.smooth_scroll_delta.y != 0.) {
            picker.keyboard = false;
        }
        if down {
            picker.cursor = (picker.cursor + 1).min(results.len().saturating_sub(1));
        }
        if up {
            picker.cursor = picker.cursor.saturating_sub(1);
        }
        let mut choice = None;
        let mut candidate = None;
        let enter = field.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
        let list = rect(x - 3., y + 307., w + 8., bounds.height() - 315.);
        let mut child = ui.new_child(UiBuilder::new().id_salt("swap_list").max_rect(list));
        child.set_clip_rect(list);
        child.spacing_mut().scroll = egui::style::ScrollStyle::thin();
        child.spacing_mut().item_spacing.y = 1.;
        if results.is_empty() {
            let query = search_key(&picker.query);
            let same =
                name_rank(&query, &current.name, &current.scientific, &current.id) == Some(0);
            center(
                &p,
                list.center_top() + vec2(0., 35.),
                if same {
                    "This is the current plant"
                } else {
                    "No matching plants"
                },
                13.,
                MUTED,
                false,
            );
        }
        let mut scroll = ScrollArea::vertical()
            .animated(false)
            .auto_shrink([false, false])
            .id_salt("swap_results");
        if reset {
            scroll = scroll.vertical_scroll_offset(0.);
        }
        scroll.show(&mut child, |ui| {
            for (row, &(_, _, i)) in results.iter().enumerate() {
                let r = ui.allocate_space(vec2(ui.available_width() - 3., 54.)).1;
                if row == picker.cursor && (up || down) {
                    ui.scroll_to_rect(r, None);
                }
                if !ui.is_rect_visible(r) {
                    continue;
                }
                let s = &self.catalog.plants[i];
                let resp = hit(ui, r, ("replace_with", i));
                let p = ui.painter().with_clip_rect(ui.clip_rect().intersect(r));
                let hovering = resp.hover_pos().is_some_and(|p| r.contains(p));
                if !picker.keyboard && hovering {
                    picker.cursor = row;
                }
                let active = row == picker.cursor && (picker.keyboard || hovering);
                if active {
                    candidate = Some(i);
                    p.rect_filled(r, 7, TINT);
                }
                p.image(
                    self.thumbs[&s.id].id(),
                    Rect::from_center_size(r.left_center() + vec2(26., 0.), Vec2::splat(48.)),
                    rect(0., 0., 1., 1.),
                    WHITE,
                );
                compare::fit_left(
                    &p,
                    r.left_center() + vec2(56., -9.),
                    r.width() - 59.,
                    &s.name,
                    13.5,
                    if active { GREEN } else { INK },
                    true,
                );
                compare::fit_left(
                    &p,
                    r.left_center() + vec2(56., 9.),
                    r.width() - 59.,
                    &s.scientific,
                    11.5,
                    MUTED,
                    false,
                );
                if resp.clicked() {
                    choice = Some(i);
                }
                if !s.habitat.is_empty() {
                    resp.on_hover_text(&s.habitat);
                }
            }
        });
        let card = rect(x, y + 56., w, 190.);
        p.rect_filled(card, 10, PALE);
        let comparison = candidate.map(|i| &self.catalog.plants[i]);
        if comparison.is_none() {
            let at = pos2(x + w * 0.75, card.top() + 70.);
            center(&p, at, "Hover a plant", 12., MUTED, true);
            center(&p, at + vec2(0., 19.), "to try it here", 12., MUTED, false);
        }
        for (i, s) in [Some(current), comparison].into_iter().enumerate() {
            let at = pos2(x + w * (0.25 + i as f32 * 0.5), card.top());
            center(
                &p,
                at + vec2(0., 18.),
                if i == 0 { "Current" } else { "Preview" },
                12.,
                if i == 0 { MUTED } else { GREEN },
                true,
            );
            if let Some(s) = s {
                p.image(
                    self.thumbs[&s.id].id(),
                    Rect::from_center_size(at + vec2(0., 65.), Vec2::splat(78.)),
                    rect(0., 0., 1., 1.),
                    WHITE,
                );
                fitted_name(&p, at + vec2(0., 116.), w * 0.5 - 9., &s.name, false);
                let (h, d) = s.size(self.year);
                for (j, m) in [h, d].into_iter().enumerate() {
                    center(
                        &p,
                        at + vec2(0., 146. + 23. * j as f32),
                        format!("{m:.2} m"),
                        13.,
                        if i == 0 { INK } else { GREEN },
                        true,
                    );
                }
            }
        }
        let mid = card.center_top();
        center(&p, mid + vec2(0., 65.), "→", 19., MUTED, true);
        center(&p, mid + vec2(0., 146.), "Height", 11.8, MUTED, false);
        center(&p, mid + vec2(0., 169.), "Spread", 11.8, MUTED, false);
        if enter {
            // Never commit a stale row after the pointer has left the list.
            choice = candidate;
            if choice.is_none() {
                field.request_focus();
            }
        }
        if let Some(species) = choice {
            field.surrender_focus();
            self.swap_species(species);
            ui.ctx().request_repaint();
        } else {
            if let Some(i) = candidate
                && let Some(target) = self.target()
            {
                self.preview.request = Some(Change::Species(target, i));
            }
            self.swap = Some(picker);
        }
    }
}

#[test]
fn swap_finds_an_exact_name_before_another_species_genus() {
    let catalog = Catalog::embedded();
    let mut picker = Picker {
        query: "alstroemeria".into(),
        ..Default::default()
    };
    picker.filter(&catalog, catalog.get("quillay").unwrap());
    assert_eq!(catalog.plants[picker.results[0].2].name, "Alstroemeria");
    picker.query = "arrayan".into();
    picker.filter(&catalog, catalog.get("arrayan").unwrap());
    assert!(
        picker
            .results
            .iter()
            .all(|&(_, _, i)| catalog.plants[i].id != "arrayan")
    );
}
