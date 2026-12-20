//! Retain unreadable autosaves verbatim, separate from the working park.
//! Each backup is a separate storage value so a broken one cannot mask its peers.
use super::*;

struct Backup {
    key: &'static str,
    raw: String,
    date: Option<(Season, f32)>,
}

impl Backup {
    fn design(&self, catalog: &Catalog) -> Result<Design, String> {
        if self.key == "custom" {
            return Err("Planting mixes".into());
        }
        let park: Park = ron::from_str(&self.raw).map_err(|_| "Unreadable park")?;
        park.validate(catalog)
            .map_err(|error| format!("{} · {error}", park.name))?;
        let (season, year) = self
            .date
            .filter(|(_, y)| y.is_finite())
            .unwrap_or((Season::Spring, 6.));
        Ok(Design {
            park,
            view: None,
            year: Some(year),
            season,
        })
    }
}

#[derive(Default)]
pub(super) struct Recovery {
    backups: Vec<Backup>,
    written: usize,
}

impl Recovery {
    pub fn load(storage: Option<&dyn eframe::Storage>, catalog: &Catalog) -> (Self, Option<Park>) {
        let mut recovery = Self::default();
        let Some(storage) = storage else {
            return (recovery, None);
        };
        for key in ["park", "custom"] {
            for i in 0.. {
                let name = format!("backup-{key}-{i}");
                let Some(raw) = storage.get_string(&name) else {
                    break;
                };
                let date = eframe::get_value(storage, &format!("{name}-date"));
                recovery.backups.push(Backup { key, raw, date });
            }
        }
        recovery.written = recovery.backups.len();
        if let Some(raw) = storage.get_string("custom")
            && ron::from_str::<Vec<Recipe>>(&raw).is_err()
        {
            recovery.keep("custom", raw, None);
        }
        let park = storage.get_string("park").and_then(|raw| {
            let date = eframe::get_value(storage, "preview");
            let saved = ron::from_str::<Park>(&raw)
                .ok()
                .filter(|p| p.validate(catalog).is_ok());
            if saved.is_none() {
                recovery.keep("park", raw, date);
            }
            saved
        });
        (recovery, park)
    }
    fn keep(&mut self, key: &'static str, raw: String, date: Option<(Season, f32)>) {
        if !self.backups.iter().any(|b| b.key == key && b.raw == raw) {
            self.backups.push(Backup { key, raw, date });
        }
    }
    pub fn has_new(&self) -> bool {
        self.written < self.backups.len()
    }
    pub fn save(&mut self, storage: &mut dyn eframe::Storage) {
        for (i, b) in self.backups.iter().enumerate().skip(self.written) {
            let n = self.backups[..i]
                .iter()
                .filter(|old| old.key == b.key)
                .count();
            let name = format!("backup-{}-{n}", b.key);
            storage.set_string(&name, b.raw.clone());
            if let Some(date) = b.date {
                eframe::set_value(storage, &format!("{name}-date"), &date);
            }
        }
        self.written = self.backups.len();
    }

    pub fn options(
        &self,
        ui: &mut Ui,
        catalog: &Catalog,
        status: &mut Option<String>,
    ) -> Option<Design> {
        if self.backups.is_empty() {
            return None;
        }
        let mut chosen = None;
        ui.collapsing("Recover autosaves", |ui| {
            ui.small("Restore missing catalog entries and reload, or export the original data.");
            ScrollArea::vertical().max_height(100.).show(ui, |ui| {
                for (i, backup) in self.backups.iter().enumerate().rev() {
                    let design = backup.design(catalog);
                    ui.push_id(i, |ui| {
                        ui.label(match &design {
                            Ok(d) => &d.park.name,
                            Err(label) => label,
                        });
                        ui.horizontal(|ui| {
                            if let Ok(design) = design
                                && ui.button("Open copy").clicked()
                            {
                                chosen = Some(design);
                            }
                            if ui.button("Export original · RON").clicked()
                                && let Some(path) = rfd::FileDialog::new()
                                    .add_filter("Original autosave", &["ron"])
                                    .set_file_name(format!("{}-{}.ron", backup.key, i + 1))
                                    .save_file()
                            {
                                let result = files::write_bytes(&path, backup.raw.as_bytes());
                                *status =
                                    Some(result.map_or_else(
                                        |e| e.to_string(),
                                        |_| "Backup exported".into(),
                                    ));
                            }
                        });
                    });
                }
            });
        });
        chosen
    }
}
