//! Edit one plant without mutating the live catalog until the next reload.
use super::*;
use crate::catalog::review::{FILES, Field, Record};
use serde_json::{Value, json};
use std::path::PathBuf;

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
        next.validate()?;
        Ok(next)
    }

    fn form(&mut self, ui: &mut Ui) -> bool {
        ui.heading(&self.path);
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
        ui.button("Apply to this field").clicked()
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
        })
    }

    fn save(&mut self) -> Result<(), String> {
        self.record.validate()?;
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
                    .desired_width(170.),
            );
            ui.checkbox(&mut self.gaps, "Unreviewed");
        });
        let filter = self.search.trim().to_lowercase();
        ScrollArea::vertical().id_salt("fields").show(ui, |ui| {
            ui.set_width(ui.available_width());
            for field in self.record.fields(growth) {
                if self.gaps && field.claim.is_some()
                    || !field.path.to_lowercase().contains(&filter)
                {
                    continue;
                }
                let basis = field
                    .claim
                    .and_then(|c| c["basis"].as_str())
                    .unwrap_or("unreviewed");
                let label = format!("{}   ·   {basis}\n{}", field.path, display(field.value));
                if ui
                    .add_sized([ui.available_width(), 46.], Button::new(label).truncate())
                    .clicked()
                {
                    self.editing = Some(Edit::new(&self.record, &field));
                    self.status.clear();
                }
            }
        });
    }

    // Return true to close this panel. Drafts are deliberately separate from park autosaves.
    pub fn show(&mut self, ui: &mut Ui) -> bool {
        let dirty = self.original != self.record;
        let mut close = false;
        Frame::new().fill(WHITE).inner_margin(24.).show(ui, |ui| {
            ui.set_min_size(ui.available_size());
            ui.spacing_mut().item_spacing.y = 7.;
            ui.horizontal(|ui| {
                ui.heading(format!("Plant review   ·   {}", display(&self.record.traits["name"])));
                ui.label(display(&self.record.traits["scientific"]));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    close = ui.button("Back to park").clicked();
                    if ui.add_enabled(dirty && self.editing.is_none(), Button::new("Save changes")).clicked() {
                        self.status = self.save().map_or_else(|e| e, |_| "Saved. Reload the catalog with F5.".into());
                    }
                });
            });
            ui.separator();
            ui.horizontal(|ui| {
                ui.add_enabled_ui(self.editing.is_none(), |ui| {
                    ui.selectable_value(&mut self.tab, Tab::Growth, "Growth");
                    ui.selectable_value(&mut self.tab, Tab::Traits, "Traits");
                    ui.selectable_value(&mut self.tab, Tab::Sources, "Sources");
                });
                if dirty { ui.strong("Unsaved changes"); }
                ui.label(&self.status);
            });
            if self.tab == Tab::Sources {
                ScrollArea::vertical().show(ui, |ui| {
                    for (id, value) in self.record.sources["references"].as_object().unwrap() {
                        ui.strong(id);
                        let citation = display(value);
                        if citation.starts_with("https://") || citation.starts_with("http://") {
                            ui.hyperlink(citation);
                        } else { ui.label(citation); }
                        ui.separator();
                    }
                });
            } else {
                ui.columns(2, |cols| {
                    cols[0].add_enabled_ui(self.editing.is_none(), |ui| self.list(ui));
                    let panel = &mut cols[1];
                    if let Some(edit) = &mut self.editing {
                        panel.spacing_mut().text_edit_width = panel.available_width() - 12.;
                        if edit.form(panel) {
                            match edit.apply(&self.record, self.tab == Tab::Growth) {
                                Ok(next) => {
                                    self.record = next;
                                    self.editing = None;
                                    self.status.clear();
                                }
                                Err(e) => self.status = e,
                            }
                        } else if panel.button("Cancel").clicked() {
                            self.editing = None;
                            self.status.clear();
                        }
                    } else {
                        panel.heading("Review one field");
                        panel.label("Choose a row to inspect its evidence. Year 0 is planting. Height and full crown diameter are in metres.");
                        panel.label("Apply each correction, then save the folder. Press F5 in the park to reload the library.");
                    }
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
