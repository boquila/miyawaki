//! Retain unreadable autosaves verbatim, separate from the working park.
//! Each backup is a separate storage value so a broken one cannot mask its peers.
use super::*;

struct Backup {
    key: &'static str,
    raw: String,
    date: Option<(Season, f32)>,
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
            ui.small("These copies could not be opened at startup. Restore missing catalog entries and reload, or export the original data.");
            ScrollArea::vertical().max_height(100.).show(ui, |ui| {
                for (i,b) in self.backups.iter().enumerate().rev() {
                    let mut park = None;
                    let title = if b.key=="custom" {
                        "Planting mixes".to_owned()
                    } else if let Ok(p)=ron::from_str::<Park>(&b.raw) {
                        let name=p.name.clone();
                        match p.validate(catalog) {
                            Ok(()) => {park=Some(p);name}
                            Err(e) => format!("{name} · {e}")
                        }
                    } else {"Unreadable park".to_owned()};
                    ui.push_id(i,|ui|{
                        ui.label(title);
                        ui.horizontal(|ui|{
                            if let Some(park)=park && ui.button("Open copy").clicked() {
                                let (season,year)=b.date.unwrap_or((Season::Spring,6.));
                                chosen=Some(Design{park,view:None,year:Some(year),season});
                            }
                            if ui.button("Export original · RON").clicked()
                                && let Some(path)=rfd::FileDialog::new()
                                .add_filter("Original autosave",&["ron"])
                                .set_file_name(format!("{}-{}.ron",b.key,i+1)).save_file() {
                                *status=Some(files::write_bytes(&path,b.raw.as_bytes())
                                    .map_or_else(|e|e.to_string(),|_|"Backup exported".to_string()));
                            }
                        });
                    });
                }
            });
        });
        chosen
    }
}
