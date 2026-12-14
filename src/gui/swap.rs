use super::library::search_key;
use super::*;

#[derive(Default)]
pub(super) struct Picker {
    query: String,
    opened: bool,
    keyboard: bool,
    cursor: usize,
    results: Vec<(bool, bool, usize)>,
}

impl Picker {
    // Order prefix matches before substrings, then prefer the current group.
    // Search only when the text changes, never on a camera or timeline tick.
    fn filter(&mut self, catalog: &Catalog, current: &Species) {
        self.cursor = 0;
        self.results.clear();
        let query = search_key(&self.query);
        for (i, s) in catalog.plants.iter().enumerate() {
            if s.id == current.id {
                continue;
            }
            let mut prefix = true;
            if !query.is_empty() {
                let name = search_key(&s.name);
                let scientific = search_key(&s.scientific);
                prefix = name.starts_with(&query) || scientific.starts_with(&query);
                if !prefix
                    && !name.contains(&query)
                    && !scientific.contains(&query)
                    && !s.id.contains(&query)
                {
                    continue;
                }
            }
            self.results.push((!prefix, s.group != current.group, i));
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
        let id = self.catalog.plants[species].id.clone();
        self.edit();
        if let Some(i) = self.selected {
            self.park.items[i].id = id;
        } else if let Some(stem) = &mut self.selected_stem {
            let swaps = &mut self.park.patches[stem.patch].swaps;
            swaps.retain(|(seed, _)| *seed != stem.seed);
            swaps.push((stem.seed, id));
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
        left(&p, pos2(x, y + 29.), "Swap plant", 20., INK, true);
        let cancel = rect(x + w - 74., y + 14., 74., 32.);
        let resp = hit(ui, cancel, "cancel_swap").on_hover_text("Keep the original plant  (Esc)");
        p.rect_filled(cancel, 7, if resp.hovered() { LINE } else { PALE });
        center(&p, cancel.center(), "Cancel", 13., GREEN, true);
        if resp.clicked() {
            ui.ctx().request_repaint();
            return;
        }
        let search = rect(x, y + 259., w, 37.);
        p.rect(search, 7, PALE, Stroke::new(1., LINE), StrokeKind::Inside);
        icon(
            &p,
            search.left_center() + vec2(16., 0.),
            Icon::Search,
            MUTED,
        );
        let field = ui.place(
            search.shrink2(vec2(29., 5.)),
            TextEdit::singleline(&mut picker.query)
                .id(ui.scope_id().with("swap_search"))
                .hint_text("Name or scientific name")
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
        if !picker.opened || clear {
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
            picker.keyboard = true;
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
        if field.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
            choice = results.get(picker.cursor).map(|r| r.2);
            if choice.is_none() {
                field.request_focus();
            }
        }
        let list = rect(x - 3., y + 307., w + 8., bounds.height() - 315.);
        let mut child = ui.new_child(UiBuilder::new().id_salt("swap_list").max_rect(list));
        child.set_clip_rect(list);
        child.spacing_mut().scroll = egui::style::ScrollStyle::thin();
        child.spacing_mut().item_spacing.y = 1.;
        if results.is_empty() {
            center(
                &p,
                list.center_top() + vec2(0., 35.),
                "No matching plants",
                13.,
                MUTED,
                false,
            );
        }
        ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(&mut child, |ui| {
                for (row, &(_, _, i)) in results.iter().enumerate() {
                    let r = ui.allocate_space(vec2(ui.available_width() - 3., 54.)).1;
                    if row == picker.cursor && (reset || up || down) {
                        ui.scroll_to_rect(r, reset.then_some(Align::TOP));
                    }
                    if !ui.is_rect_visible(r) {
                        continue;
                    }
                    let s = &self.catalog.plants[i];
                    let resp = hit(ui, r, ("replace_with", i));
                    let p = ui.painter().with_clip_rect(ui.clip_rect().intersect(r));
                    if !picker.keyboard && resp.hovered() {
                        picker.cursor = row;
                    }
                    let active = row == picker.cursor;
                    if active {
                        p.rect_filled(r, 7, TINT);
                    }
                    p.image(
                        self.thumbs[&s.id].id(),
                        Rect::from_center_size(r.left_center() + vec2(26., 0.), Vec2::splat(48.)),
                        rect(0., 0., 1., 1.),
                        WHITE,
                    );
                    left(
                        &p,
                        r.left_center() + vec2(56., -9.),
                        &s.name,
                        13.5,
                        if active { GREEN } else { INK },
                        true,
                    );
                    left(
                        &p,
                        r.left_center() + vec2(56., 9.),
                        &s.scientific,
                        11.5,
                        MUTED,
                        false,
                    );
                    if resp.clicked() {
                        choice = Some(i);
                    }
                }
            });
        let card = rect(x, y + 56., w, 190.);
        p.rect_filled(card, 10, PALE);
        let comparison = results
            .get(picker.cursor)
            .map(|row| &self.catalog.plants[row.2]);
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
                let name_size =
                    ((w * 0.5 - 9.) / (s.name.chars().count() as f32 * 0.54)).clamp(10., 14.);
                center(&p, at + vec2(0., 116.), &s.name, name_size, INK, true);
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
        if let Some(species) = choice {
            field.surrender_focus();
            self.swap_species(species);
            ui.ctx().request_repaint();
        } else {
            self.swap = Some(picker);
        }
    }
}
