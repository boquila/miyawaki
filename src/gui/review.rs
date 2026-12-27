//! Edit one plant without mutating the live catalog until the next reload.
use super::*;
use crate::catalog::review::{FILES, Field, Record};
use serde_json::{Value, json};
use std::path::PathBuf;

fn field_title(path: &str) -> String {
    for (prefix, title) in [("height_m[", "Height"), ("spread_m[", "Diameter")] {
        if let Some(year) = path.strip_prefix(prefix).and_then(|v| v.strip_suffix(']')) {
            return format!("Year {year}  ·  {title} (m)");
        }
    }
    let mut name = path
        .trim_start_matches("growth.")
        .replace('_', " ")
        .replace('.', " · ");
    if let Some(first) = name.get_mut(..1) {
        first.make_ascii_uppercase();
    }
    name
}

fn primary(text: &str) -> Button<'_> {
    Button::new(RichText::new(text).color(WHITE).strong())
        .fill(GREEN)
        .min_size(vec2(124., 34.))
        .corner_radius(7)
}

#[derive(Clone, PartialEq)]
struct Edit {
    path: String,
    pointer: String,
    value: String,
    basis: String,
    citation: String,
    notes: String,
    reviewer: String,
}

fn display(value: &Value) -> String {
    value
        .as_str()
        .map_or_else(|| value.to_string(), str::to_owned)
}

impl Edit {
    fn new(record: &Record, field: &Field<'_>) -> Self {
        let claim = field.claim.unwrap_or(&Value::Null);
        let text = |key: &str| claim[key].as_str().unwrap_or_default().to_owned();
        Self {
            path: field.path.clone(),
            pointer: field.pointer.clone(),
            value: display(field.value),
            basis: claim["basis"].as_str().unwrap_or("unreviewed").into(),
            citation: record.citation(claim).into(),
            notes: text("notes"),
            reviewer: text("reviewer"),
        }
    }

    fn apply(&self, original: &Record, growth: bool) -> Result<Record, String> {
        let mut next = original.clone();
        let data = if growth {
            &mut next.growth
        } else {
            &mut next.traits
        };
        let slot = data.pointer_mut(&self.pointer).ok_or("Unknown field")?;
        let input = self.value.trim();
        let value = if slot.is_string() {
            Value::String(input.into())
        } else {
            serde_json::from_str(input).map_err(|e| e.to_string())?
        };
        let field = original
            .fields(growth)
            .into_iter()
            .find(|f| f.path == self.path)
            .ok_or("Unknown field")?;
        let mut before = Self::new(original, &field);
        before.value.clone_from(&self.value);
        let unchanged = before == *self;
        if *slot != value
            && unchanged
            && matches!(self.basis.as_str(), "measured" | "reported" | "inferred")
        {
            return Err("Explain the correction in the notes or revise the evidence.".into());
        }
        if value.is_null() && !self.path.starts_with("water_response.dry[") {
            return Err("Only water response values can use null.".into());
        }
        *slot = value;
        if !unchanged || slot.is_null() {
            let evidence = next.sources["evidence"]
                .as_array_mut()
                .ok_or("Missing evidence")?;
            // A year-specific claim overrides its parent without changing other years.
            for claim in evidence.iter_mut() {
                claim["fields"]
                    .as_array_mut()
                    .ok_or("Missing fields")?
                    .retain(|f| f != &self.path);
            }
            evidence.retain(|c| {
                c["fields"]
                    .as_array()
                    .is_some_and(|fields| !fields.is_empty())
            });
            if !slot.is_null() {
                if self.basis == "unreviewed" {
                    return Err("Choose an evidence type for the review.".into());
                }
                let mut claim =
                    json!({"fields":[self.path], "basis":self.basis,"notes":self.notes.trim()});
                if !self.reviewer.trim().is_empty() {
                    claim["reviewer"] = self.reviewer.trim().into();
                }
                let citation = self.citation.trim();
                if !citation.is_empty() {
                    let refs = next.sources["references"]
                        .as_object_mut()
                        .ok_or("Missing references")?;
                    let key = refs
                        .iter()
                        .find(|(_, v)| *v == citation)
                        .map(|(k, _)| k.clone())
                        .unwrap_or_else(|| {
                            let mut n = 1;
                            while refs.contains_key(&format!("ref{n}")) {
                                n += 1;
                            }
                            format!("ref{n}")
                        });
                    refs.insert(key.clone(), citation.into());
                    claim["source"] = key.into();
                }
                next.sources["evidence"].as_array_mut().unwrap().push(claim);
            }
        }
        next.species()?;
        Ok(next)
    }

    fn form(&mut self, ui: &mut Ui) -> bool {
        ui.heading(field_title(&self.path));
        ui.small(&self.path);
        ui.label("Value");
        ui.text_edit_singleline(&mut self.value);
        if self.value.starts_with('[') {
            ui.small(r#"Use JSON arrays, e.g. [45, 80, 31] or ["Spring", "Summer"]."#);
        } else if self.path.starts_with("water_response.dry[") {
            ui.small("Enter a fraction from 0 to 1 or null for the general estimate.");
        } else if self.path.starts_with("observations[") {
            ui.small("Observations are separate from the annual design curve.");
        }
        ui.add_space(8.);
        ui.label("Evidence");
        ComboBox::from_id_salt("basis")
            .selected_text(&self.basis)
            .show_ui(ui, |ui| {
                for basis in [
                    "unreviewed",
                    "measured",
                    "reported",
                    "inferred",
                    "estimated",
                    "illustrative",
                ] {
                    ui.selectable_value(&mut self.basis, basis.into(), basis);
                }
            });
        ui.label("Source link or citation");
        ui.text_edit_singleline(&mut self.citation);
        if self.citation.starts_with("https://") || self.citation.starts_with("http://") {
            ui.hyperlink_to("Open reference", &self.citation);
        }
        ui.label("Notes · study conditions or reasoning");
        ui.text_edit_multiline(&mut self.notes);
        ui.label("Reviewer and date (optional)");
        ui.text_edit_singleline(&mut self.reviewer);
        ui.add_space(8.);
        ui.add(primary("Apply to this field")).clicked()
    }
}

#[derive(PartialEq)]
enum Tab {
    Growth,
    Traits,
    Sources,
}

pub(super) struct Review {
    folder: PathBuf,
    original: Record,
    record: Record,
    tab: Tab,
    search: String,
    gaps: bool,
    editing: Option<Edit>,
    status: String,
    portrait: Option<TextureHandle>,
}

impl Review {
    pub fn open(folder: PathBuf) -> Result<Self, String> {
        let original = Record::read(&folder)?;
        Ok(Self {
            folder,
            record: original.clone(),
            original,
            tab: Tab::Growth,
            search: String::new(),
            gaps: false,
            editing: None,
            status: String::new(),
            portrait: None,
        })
    }

    fn save(&mut self) -> Result<(), String> {
        self.record.species()?;
        if Record::read(&self.folder)? != self.original {
            return Err("Files changed on disk. Reopen the folder before saving.".into());
        }
        for (i, name) in FILES.iter().enumerate() {
            let data = self.record.documents()[i];
            if self.original.documents()[i] != data {
                let mut bytes = serde_json::to_vec_pretty(data).map_err(|e| e.to_string())?;
                bytes.push(b'\n');
                files::write_bytes(&self.folder.join(name), &bytes)
                    .map_err(|e| format!("{name}: {e}"))?;
                match i {
                    0 => self.original.traits = data.clone(),
                    1 => self.original.growth = data.clone(),
                    _ => self.original.sources = data.clone(),
                }
            }
        }
        Ok(())
    }

    fn list(&mut self, ui: &mut Ui) {
        let growth = self.tab == Tab::Growth;
        ui.horizontal(|ui| {
            ui.add(
                TextEdit::singleline(&mut self.search)
                    .hint_text("Filter fields")
                    .background_color(PALE)
                    .margin(vec2(10., 8.))
                    .desired_width(ui.available_width() - 150.),
            );
            ui.checkbox(&mut self.gaps, "Unreviewed");
        });
        let filter = self.search.trim().to_lowercase();
        let mut fields = self.record.fields(growth);
        // Pair height and spread for each year before the detailed model parameters.
        if growth {
            fields.sort_by_key(|field| {
                let year = field
                    .pointer
                    .strip_prefix("/height_m/")
                    .or_else(|| field.pointer.strip_prefix("/spread_m/"));
                year.and_then(|s| s.parse::<usize>().ok())
                    .unwrap_or(usize::MAX)
            });
        }
        ScrollArea::vertical()
            .id_salt(("fields", growth, &filter, self.gaps))
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 0.;
                let mut found = false;
                for field in fields {
                    let title = field_title(&field.path);
                    if self.gaps && field.claim.is_some()
                        || !(field.path.contains(&filter) || title.to_lowercase().contains(&filter))
                    {
                        continue;
                    }
                    found = true;
                    let (r, response) = ui
                        .allocate_exact_size(vec2(ui.available_width() - 12., 50.), Sense::click());
                    if !ui.is_rect_visible(r) {
                        continue;
                    }
                    let basis = field
                        .claim
                        .and_then(|c| c["basis"].as_str())
                        .unwrap_or("unreviewed");
                    let p = ui.painter();
                    let selected = self.editing.as_ref().is_some_and(|e| e.path == field.path);
                    if selected || response.hovered() {
                        p.rect_filled(r, 7, if selected { TINT } else { PALE });
                    }
                    let at = r.left_center() + vec2(10., 0.);
                    let w = r.width() - 126.;
                    compare::fit_left(p, at - vec2(0., 9.), w, &title, 14., INK, true);
                    let value = display(field.value);
                    compare::fit_left(p, at + vec2(0., 10.), w, &value, 13., MUTED, false);
                    let badge = r.right_center() - vec2(55., 0.);
                    let gap = field.claim.is_none();
                    p.rect_filled(
                        Rect::from_center_size(badge, vec2(100., 24.)),
                        12,
                        if gap {
                            Color32::from_rgb(255, 241, 213)
                        } else {
                            TINT
                        },
                    );
                    center(
                        p,
                        badge,
                        basis,
                        12.,
                        if gap {
                            Color32::from_rgb(135, 82, 12)
                        } else {
                            GREEN
                        },
                        true,
                    );
                    p.line_segment([r.left_bottom(), r.right_bottom()], Stroke::new(1., LINE));
                    if response
                        .on_hover_cursor(CursorIcon::PointingHand)
                        .on_hover_text(format!("{}\n{value}", field.path))
                        .clicked()
                    {
                        self.editing = Some(Edit::new(&self.record, &field));
                        self.status.clear();
                    }
                }
                if !found {
                    ui.label("No matching fields");
                }
            });
    }

    fn details(&mut self, ui: &mut Ui) {
        if let Some(edit) = &mut self.editing {
            ui.spacing_mut().text_edit_width = ui.available_width() - 12.;
            if edit.form(ui) {
                match edit.apply(&self.record, self.tab == Tab::Growth) {
                    Ok(next) => {
                        self.record = next;
                        self.editing = None;
                        self.portrait = None;
                        self.status.clear();
                    }
                    Err(e) => self.status = e,
                }
            } else if ui.button("Cancel").clicked() {
                self.editing = None;
                self.status.clear();
            }
            return;
        }
        let portrait = self.portrait.get_or_insert_with(|| {
            let species = self
                .record
                .species()
                .expect("only validated records enter review");
            let image = mesh::portrait::<384>(Some(&species), Season::Spring, 6., -0.47);
            ui.ctx()
                .load_texture("review", image, TextureOptions::LINEAR)
        });
        ui.vertical_centered(|ui| {
            let side = (ui.available_height() - 190.)
                .clamp(150., 320.)
                .min(ui.available_width());
            ui.image((portrait.id(), Vec2::splat(side)));
            ui.heading(display(&self.record.traits["name"]));
            ui.label(
                RichText::new(display(&self.record.traits["scientific"]))
                    .italics()
                    .color(MUTED),
            );
            ui.small("Spring   ·   Year 6");
        });
        ui.add_space(12.);
        ui.separator();
        ui.strong("Review a field");
        ui.label("Choose a row to inspect its evidence. Year 0 is planting. Height and full crown diameter are in metres.");
        ui.label("Apply each correction, then save the folder. Press F5 in the park to reload the library.");
    }

    fn sources(&self, ui: &mut Ui) {
        let sources = &self.record.sources;
        for (id, value) in sources["references"].as_object().unwrap() {
            ui.strong(id);
            let citation = display(value);
            if citation.starts_with("https://") || citation.starts_with("http://") {
                ui.hyperlink(citation);
            } else {
                ui.label(citation);
            }
            let fields: Vec<_> = sources["evidence"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|claim| claim["source"] == *id)
                .flat_map(|claim| claim["fields"].as_array().unwrap())
                .map(display)
                .collect();
            ui.small(if fields.is_empty() {
                "Background reading".into()
            } else {
                fields.join(", ")
            });
            ui.separator();
        }
    }

    // Return true to close this panel. Drafts are deliberately separate from park autosaves.
    pub fn show(&mut self, ui: &mut Ui) -> bool {
        let dirty = self.original != self.record;
        let mut close = false;
        Frame::new().fill(WHITE).inner_margin(24.).show(ui, |ui| {
            ui.set_min_size(ui.available_size());
            ui.spacing_mut().item_spacing = vec2(14., 8.);
            ui.horizontal(|ui| {
                let (_, r) = ui.allocate_space(vec2(30., 40.));
                logo(ui.painter(), r.center());
                ui.label(RichText::new("Plant review").size(21.).strong());
                ui.label(
                    RichText::new(display(&self.record.traits["name"]))
                        .size(16.)
                        .color(GREEN),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    close = ui
                        .add_sized([116., 34.], Button::new("Back to park").fill(PALE))
                        .clicked();
                    if ui
                        .add_enabled(dirty && self.editing.is_none(), primary("Save changes"))
                        .clicked()
                    {
                        self.status = self
                            .save()
                            .map_or_else(|e| e, |_| "Saved. Reload the catalog with F5.".into());
                    }
                });
            });
            ui.separator();
            ui.horizontal(|ui| {
                ui.add_enabled_ui(self.editing.is_none(), |ui| {
                    for (tab, name) in [
                        (Tab::Growth, "Growth"),
                        (Tab::Traits, "Traits"),
                        (Tab::Sources, "Sources"),
                    ] {
                        let active = self.tab == tab;
                        let button = Button::new(RichText::new(name).color(if active {
                            WHITE
                        } else {
                            INK
                        }))
                        .fill(if active { GREEN } else { PALE });
                        if ui.add_sized([96., 32.], button).clicked() {
                            self.tab = tab;
                            self.search.clear();
                            self.gaps = false;
                        }
                    }
                });
                if dirty {
                    ui.strong("Unsaved changes");
                }
            });
            if !self.status.is_empty() {
                ui.label(&self.status);
            }
            if self.tab == Tab::Sources {
                ScrollArea::vertical().show(ui, |ui| self.sources(ui));
            } else {
                ui.columns(2, |cols| {
                    cols[0].add_enabled_ui(self.editing.is_none(), |ui| self.list(ui));
                    Frame::new()
                        .fill(PALE)
                        .corner_radius(14)
                        .inner_margin(20.)
                        .show(&mut cols[1], |ui| {
                            ui.set_min_size(ui.available_size());
                            ScrollArea::vertical()
                                .id_salt("detail")
                                .show(ui, |ui| self.details(ui));
                        });
                });
            }
        });
        let quit = ui.input(|i| i.viewport().close_requested());
        if (close || quit) && (dirty || self.editing.is_some()) {
            let discard = rfd::MessageDialog::new()
                .set_title("Plant review")
                .set_description("Discard unsaved plant edits?")
                .set_buttons(rfd::MessageButtons::YesNo)
                .show()
                == rfd::MessageDialogResult::Yes;
            if !discard {
                if quit {
                    ui.ctx().send_viewport_cmd(ViewportCommand::CancelClose);
                }
                return false;
            }
        }
        close
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, path::Path};

    fn fixture() -> (tempfile::TempDir, Review) {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path().join("boldo");
        fs::create_dir(&dir).unwrap();
        for name in FILES {
            fs::copy(Path::new("data/plants/boldo").join(name), dir.join(name)).unwrap();
        }
        let review = Review::open(dir).unwrap();
        (temp, review)
    }

    #[test]
    fn habitat_is_editable_with_its_source() {
        let record = Record::read(Path::new("data/plants/quisco")).unwrap();
        let field = record
            .fields(false)
            .into_iter()
            .find(|f| f.path == "habitat")
            .unwrap();
        let mut edit = Edit::new(&record, &field);
        assert!(edit.citation.contains("cactaceas"));
        edit.value = "Sunny hills from Elqui to Talca".into();
        edit.notes = "Limit the label to the nominal subspecies.".into();
        let edited = edit.apply(&record, false).unwrap();
        assert_eq!(edited.species().unwrap().habitat, edit.value);
        let edited_field = edited
            .fields(false)
            .into_iter()
            .find(|f| f.path == "habitat")
            .unwrap();
        assert_eq!(Edit::new(&edited, &edited_field).citation, edit.citation);
        assert_eq!(edited.growth, record.growth);
    }

    fn edit(record: &Record, path: &str) -> Edit {
        let row = record
            .fields(true)
            .into_iter()
            .find(|f| f.path == path)
            .unwrap();
        Edit::new(record, &row)
    }

    #[test]
    fn saving_one_year_preserves_shared_evidence_and_unedited_files() {
        let (_temp, mut review) = fixture();
        let traits = review.folder.join("traits.json");
        let bytes = fs::read(&traits).unwrap();
        let mut correction = edit(&review.record, "height_m[3]");
        correction.value = "0.46".into();
        assert!(correction.apply(&review.record, true).is_err());
        correction.notes = "Independent field survey, plot 2".into();
        correction.citation = "Field notes, page 6".into();
        review.record = correction.apply(&review.record, true).unwrap();
        assert_eq!(
            Record::read(&review.folder).unwrap().growth["height_m"][3],
            0.44
        );
        review.save().unwrap();
        let saved = Record::read(&review.folder).unwrap();
        assert_eq!(saved.growth["height_m"][3], 0.46);
        assert_eq!(edit(&saved, "height_m[3]").citation, "Field notes, page 6");
        assert_eq!(edit(&saved, "spread_m[3]").basis, "measured");
        assert_eq!(edit(&saved, "height_m[4]").basis, "estimated");
        assert_eq!(fs::read(traits).unwrap(), bytes);
    }

    #[test]
    fn invalid_values_and_concurrent_edits_leave_disk_intact() {
        let (_temp, mut review) = fixture();
        let mut correction = edit(&review.record, "water_response.dry[1]");
        correction.value = "1.5".into();
        assert!(correction.apply(&review.record, true).is_err());
        correction.value = "0.75".into();
        review.record = correction.apply(&review.record, true).unwrap();
        let path = review.folder.join("traits.json");
        let mut traits = review.original.traits.clone();
        traits["name"] = json!("Alternate name");
        fs::write(path, traits.to_string()).unwrap();
        assert!(review.save().unwrap_err().contains("changed on disk"));
        let saved = Record::read(&review.folder).unwrap();
        assert_eq!(saved.traits, traits);
        assert_eq!(saved.growth, review.original.growth);
    }
}
