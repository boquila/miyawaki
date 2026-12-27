//! Reproducible starting views for screenshots and performance measurements.
use super::*;

fn number(key: &str) -> Option<f32> {
    std::env::var(key)
        .ok()?
        .parse::<f32>()
        .ok()
        .filter(|v| v.is_finite())
}

pub(super) fn motion_times() -> (f32, f32) {
    (
        number("MIYAWAKI_WATER_TIME").unwrap_or_default(),
        number("MIYAWAKI_WIND_TIME").unwrap_or_default(),
    )
}

impl Gui {
    pub(super) fn prepare_sample(&mut self, view: &str) -> Result<(), String> {
        let capture = self.capture.is_some();
        let year = view
            .parse::<f32>()
            .ok()
            .filter(|v| v.is_finite())
            .or_else(|| {
                if capture {
                    number("MIYAWAKI_YEAR")
                } else {
                    None
                }
            });
        self.export_plan = capture && view == "plan";

        let scenario = view.strip_prefix("walk:").unwrap_or(view);
        if let Some((example, _, _, _)) = scenarios::EXAMPLES
            .iter()
            .find(|(_, id, _, _)| *id == scenario)
        {
            self.scenario(*example)?;
            if view.starts_with("walk:") || (capture && view == "people") {
                self.change_view(true);
                if let Some(yaw) = number("MIYAWAKI_YAW") {
                    self.person.yaw = yaw;
                }
            }
        } else {
            match view {
                "walk" => self.walking = true,
                "site" | "plan" | "forest" | "dense" | "grove" | "trail" => {
                    self.reserve_sample(view)?
                }
                "care" | "costs" | "evidence" | "carestart" | "method" | "water" | "soil"
                    if capture =>
                {
                    self.care_sample(view)?
                }
                "new" if capture => self.new_park(),
                "settings" if capture => self.open_settings(),
                "graphics" if capture => self.open_graphics(),
                "placing" if capture => self.brush = Some("arrayan".into()),
                "gallery" => self.gallery = true,
                "review" if capture => {
                    self.review = Some(review::Review::open(
                        crate::catalog::plant_directory().join("boldo"),
                    )?);
                }
                "paths" => {
                    self.scenario(scenarios::Example::Lagoon)?;
                    self.open_ground();
                }
                "help" => self.help = true,
                "inspect" | "dimensions" => {
                    self.selected = self.park.items.iter().rposition(|i| i.id == "arrayan");
                    if view == "dimensions" {
                        self.scale.dimensions = true;
                        self.restore_view(DesignView {
                            people: true,
                            ..self.design_view()
                        });
                    }
                }
                "neighbors" if capture => {
                    let mut grove: Design =
                        serde_json::from_str(include_str!("../../data/quillay-grove.json"))
                            .map_err(|e| e.to_string())?;
                    grove.park.validate(&self.catalog)?;
                    grove.year = year.or(grove.year);
                    self.open_design(grove);
                    self.god.focus = glam::vec3(-2.6, 4.2, 0.);
                    self.god.zoom = 1.05;
                    self.selected = Some(1);
                }
                "swap" if capture => {
                    self.selected = self.park.items.iter().rposition(|i| i.id == "quillay");
                    if let Some(i) = self.selected {
                        self.god.focus = self.park.items[i].center().with_y(1.7);
                        self.god.zoom = 3.1;
                        self.god.yaw = -2.6;
                        self.swap = Some(swap::Picker::example());
                    }
                }
                "compare" | "flowers" => {
                    self.compare();
                    if view == "flowers" {
                        self.tab = Some(Group::Flower);
                        if let Some(c) = &mut self.comparison {
                            c.ids = ["amancay".into(), "capachito".into()];
                        }
                    }
                }
                _ => self.specimen_sample(view),
            }
        }
        // Opening a scenario restores its own preview. Apply explicit
        // overrides last so the same shot can be compared across seasons.
        if let Ok(name) = std::env::var("MIYAWAKI_SEASON")
            && let Some(season) = Season::ALL
                .into_iter()
                .find(|s| format!("{s:?}").eq_ignore_ascii_case(&name))
        {
            self.season = season;
        }
        if let Some(year) = year {
            self.set_year(year);
        }
        if self.walking && capture {
            // Capture the same single frame as H in Walk. Clean PNG exports
            // have their own full-detail, multi-sample rendering path.
            self.hide_controls = std::env::var_os("MIYAWAKI_HIDE_CONTROLS").is_some();
            if let Some(zoom) = number("MIYAWAKI_ZOOM") {
                self.person.zoom = zoom.clamp(1., Camera::MAX_WALK_ZOOM);
            }
            self.focus_metres = number("MIYAWAKI_FOCUS_M")
                .filter(|&m| m > 0.)
                .map(|m| m.clamp(0.35, 120.));
        }
        self.daylight = match std::env::var("MIYAWAKI_LIGHT").as_deref() {
            Ok("morning") => Daylight::Morning,
            Ok("day") => Daylight::Day,
            Ok("golden") => Daylight::Golden,
            _ => self.daylight,
        };
        self.history = History::default();
        Ok(())
    }

    fn specimen_sample(&mut self, view: &str) {
        let id = match view {
            "spines" => "espino",
            "lily" => "amancay",
            "needle" => "araucaria",
            "blind" => "fuinque",
            "study" => "chilco",
            _ => match view.strip_prefix("plant:") {
                Some(id) if self.catalog.get(id).is_some() => id,
                _ => return,
            },
        };
        let mut study = study::Study::new(id, 87);
        study.blind = view == "blind";
        if self.capture.is_some() && !study.blind {
            study.mode.wood_only = std::env::var_os("MIYAWAKI_WOOD").is_some();
            study.mode.fixed = std::env::var_os("MIYAWAKI_FIXED").is_some();
        }
        self.study = Some(study);
    }

    fn reserve_sample(&mut self, view: &str) -> Result<(), String> {
        let mut p = scenarios::reserve()?;
        if view == "dense" {
            p.surfaces.clear();
            if let Some(recipe) = p.patches.last().map(|b| b.recipe.clone()) {
                p.patches[0].recipe = recipe;
            }
            p.patches.truncate(1);
            if let Some(b) = p.patches.first_mut() {
                b.points = p.site.corners();

                b.recipe.density = 3.;
            }
        }
        p.validate(&self.catalog)?;
        self.replace(p);
        if view == "grove" || view == "trail" {
            self.god.focus = glam::vec3(-114., 1.05, -14.);
            self.person.focus = glam::vec3(-114., 1.63, -14.);
            self.walking = view == "trail";
            self.god.zoom = 0.92;
        } else if view != "forest" {
            self.open_planner();
            self.choose_patch(Some(0));
        }

        Ok(())
    }

    fn care_sample(&mut self, view: &str) -> Result<(), String> {
        if matches!(view, "care" | "costs" | "evidence") {
            let dry = self.care.model.dry_site(
                Default::default(),
                crate::establishment::Soil::Compacted,
                0,
            );
            self.care.remember(Some(dry));
            self.park.care =
                self.care
                    .model
                    .dry_site(dry, crate::establishment::Soil::Compacted, 2);
            self.apply_care();
            self.care.open = true;
            self.year = 5.;
            if view == "costs" {
                self.park.pricing = crate::budget::Pricing {
                    water: 1000,
                    round: 15000,
                    annual_m3: 3.,
                    budget_clp: 800_000,
                    ..Default::default()
                };
                self.care.tab = care::editor::Tab::Budget;
            } else if view == "evidence" {
                self.care.tab = care::editor::Tab::Evidence;
            }
        }
        if view == "carestart" {
            self.care.open = true;
        }
        if matches!(view, "method" | "water" | "soil") {
            if view == "method" {
                self.scenario(scenarios::Example::Pocket)?;
                self.care.tab = care::editor::Tab::Changes;
            } else {
                self.park.care = self.care.model.dry_site(
                    Default::default(),
                    crate::establishment::Soil::Compacted,
                    2,
                );
                self.care.remember(Some(self.park.care));
                self.care.tab = care::editor::Tab::Water;
                if view == "water" {
                    self.park.care = self.care.model.dry_site(
                        self.park.care,
                        crate::establishment::Soil::Compacted,
                        3,
                    );
                }
                if view == "soil" {
                    self.park.care.soil = crate::establishment::Soil::Rebuilt;
                    self.care.tab = care::editor::Tab::Soil;
                }
                self.apply_care();
            }
            self.care.open = true;
            self.year = if view == "water" { 3. } else { 5. };
        }

        Ok(())
    }
}
