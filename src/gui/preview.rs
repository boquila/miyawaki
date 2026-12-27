//! A hover describes a possible edit for this frame only. Build its scene
//! separately so picking, history, autosave and exports always see the design.
use super::*;
use crate::{planting::Plant, terrain::garden::Surface};
use std::sync::{Weak, mpsc};

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Target {
    Item(usize),
    Stem(Plant),
}

impl Target {
    pub fn replace(self, park: &mut Park, id: String) {
        match self {
            Self::Item(i) => park.items[i].id = id,
            Self::Stem(stem) => {
                let swaps = &mut park.patches[stem.patch].swaps;
                swaps.retain(|(seed, _)| *seed != stem.seed);
                swaps.push((stem.seed, id));
            }
        }
    }
}

#[derive(Clone, PartialEq)]
pub(super) enum Change {
    Species(Target, usize),
    Rotate(usize),
    Delete(usize),
    Season(Season),
    Year(f32),
    People(Option<(glam::Vec3, f32)>),
    Surface(Option<usize>, Surface),
    RemoveSurface(usize),
    Patch(Option<usize>, Patch),
    RemovePatch(usize),
    History(bool),
    Treatment(care::editor::Action),
}

impl Change {
    pub fn label(&self, cat: &Catalog) -> String {
        match self {
            Self::Species(_, i) => cat.plants[*i].name.clone(),
            Self::Rotate(_) => "Rotate 45°".into(),
            Self::Delete(_) => "Delete".into(),
            Self::Season(s) => format!("{s:?}"),
            Self::Year(y) => format!("Year {y:.0}"),
            Self::People(Some(_)) => "Show people".into(),
            Self::People(None) => "Hide people".into(),
            Self::Surface(_, s) => format!("{:?}", s.kind),
            Self::RemoveSurface(_) => "Remove shape".into(),
            Self::Patch(_, p) => p.recipe.name.clone(),
            Self::RemovePatch(_) => "Remove patch".into(),
            Self::Treatment(care::editor::Action::Density(_)) => "Plant spacing".into(),
            Self::Treatment(care::editor::Action::Reset) => "Reset care".into(),
            Self::Treatment(_) => "Miyawaki method".into(),
            Self::History(true) => "Redo".into(),
            Self::History(false) => "Undo".into(),
        }
    }
}

// One in-flight scene, one displayed result. A fast sweep over the library
// cannot queue a build for every row or replace the latest choice with a late one.
struct Key {
    source: Weak<Scene>,
    change: Change,
}
impl Key {
    fn matches(&self, scene: &Arc<Scene>, change: &Change) -> bool {
        self.source.as_ptr() == Arc::as_ptr(scene) && self.change == *change
    }
}
type ResultScene = (Key, Option<Arc<Scene>>);
#[derive(Default)]
pub(super) struct Preview {
    pub request: Option<Change>,
    pub dimensions: bool,
    pub grid: bool,
    pub comparison: Option<String>,
    clicked: Option<Rect>,
    pending: Option<mpsc::Receiver<ResultScene>>,
    ready: Option<ResultScene>,
}

impl Preview {
    pub fn begin(&mut self, ctx: &Context) {
        if let Some(bounds) = self.clicked
            && !ctx.input(|i| i.pointer.hover_pos().is_some_and(|p| bounds.contains(p)))
        {
            self.clicked = None;
        }
        self.comparison = None;
        self.request = None;
        self.dimensions = false;
        self.grid = false;
        if let Some(rx) = &self.pending {
            match rx.try_recv() {
                Ok(result) => self.ready = Some(result),
                Err(mpsc::TryRecvError::Empty) => return,
                Err(mpsc::TryRecvError::Disconnected) => {}
            }
            self.pending = None;
        }
    }

    // A click must leave its result on screen. Don't immediately preview
    // another rotation, deletion or undo until the pointer leaves the button.
    pub fn hovering(&mut self, response: &Response) -> bool {
        if response.clicked() {
            self.clicked = Some(response.rect);
            return false;
        }
        self.clicked.is_none()
            && response
                .hover_pos()
                .is_some_and(|p| response.rect.contains(p))
    }

    /// Return the value to draw. Persist it only on a click.
    pub fn toggle(&mut self, response: &Response, current: &mut bool) -> bool {
        let hover = self.hovering(response);
        if response.clicked() {
            *current = !*current;
        }
        *current ^ hover
    }

    /// Use the same response for hover and click. Only construct a candidate
    /// for the control under the pointer.
    pub fn choice(&mut self, response: &Response, change: impl FnOnce() -> Change) -> bool {
        if self.hovering(response) {
            self.request = Some(change());
        }
        response.clicked()
    }

    pub fn status(&self, scene: &Arc<Scene>, catalog: &Catalog) -> Option<String> {
        let change = self.request.as_ref()?;
        let label = change.label(catalog);
        Some(if self.displayed(scene).is_some() {
            if matches!(change, Change::Species(..)) {
                "Preview  ·  Click to replace  ·  Esc cancels".into()
            } else {
                format!("Preview  ·  {label}  ·  Click to apply")
            }
        } else if self.pending.is_some() {
            format!("Preparing preview  ·  {label}")
        } else {
            format!("Preview unavailable  ·  {label}")
        })
    }

    pub fn displayed(&self, scene: &Arc<Scene>) -> Option<&Arc<Scene>> {
        let (key, ready) = self.ready.as_ref()?;
        key.matches(scene, self.request.as_ref()?)
            .then_some(ready.as_ref()?)
    }
}

impl Gui {
    pub(super) fn target(&self) -> Option<Target> {
        self.selected
            .map(Target::Item)
            .or_else(|| self.selected_stem.map(Target::Stem))
    }

    pub(super) fn preview_scene(
        &mut self,
        ctx: &Context,
        camera: Camera,
        viewport: Rect,
    ) -> Option<Arc<Scene>> {
        let preview = &mut self.preview;
        if self.playing
            || self.help
            || self.project.is_some()
            || self.dirty
            || (ctx.input(|i| i.pointer.hover_pos().is_none())
                && !matches!(preview.request, Some(Change::Species(..))))
        {
            preview.request = None;
        }
        let Some(change) = &preview.request else {
            preview.ready = None;
            return None;
        };
        if let Some((key, scene)) = &preview.ready
            && key.matches(&self.scene, change)
        {
            return scene.clone();
        }
        preview.ready = None;
        if preview.pending.is_some() {
            return None;
        }
        let key = Key {
            source: Arc::downgrade(&self.scene),
            change: change.clone(),
        };
        let mut park = if let Change::History(redo) = change {
            let entry = if *redo {
                self.history.redo.last()
            } else {
                self.history.undo.back()
            }?;
            entry.park.clone()
        } else if let Change::Treatment(action) = change {
            Self::propose_treatment(&self.park, &self.catalog, &self.care.model, *action).ok()?
        } else {
            self.park.clone()
        };
        let mut scope = self.scene.scope;
        let mut season = self.season;
        let mut year = self.scene.year;
        let mut plan = self.plan.clone();
        let cat = if park.care == self.park.care {
            self.catalog.clone()
        } else {
            self.care.model.scenario(&self.care.reference, park.care)
        };
        let build = move || {
            match &key.change {
                Change::Species(target, i) => target.replace(&mut park, cat.plants[*i].id.clone()),
                Change::Rotate(i) => park.items[*i].yaw += std::f32::consts::FRAC_PI_4,
                Change::Delete(i) => {
                    park.items.remove(*i);
                }
                Change::Season(s) => season = *s,
                Change::Year(y) => year = *y,
                Change::People(p) => scope.people = *p,
                Change::Surface(Some(i), s) => park.surfaces[*i] = s.clone(),
                Change::Surface(None, s) => park.surfaces.push(s.clone()),
                Change::RemoveSurface(i) => {
                    park.surfaces.remove(*i);
                }
                Change::Patch(Some(i), p) => park.patches[*i] = p.clone(),
                Change::Patch(None, p) => park.patches.push(p.clone()),
                Change::RemovePatch(i) => {
                    park.patches.remove(*i);
                }
                Change::History(_) | Change::Treatment(_) => {}
            }
            // In particular, never generate a site-wide patch beyond the plan budget.
            if park.validate(&cat).is_err() {
                return (key, None);
            }
            plan.sync(&park, &cat);
            // A proposed mix can cross the small-park detail threshold.
            // Re-evaluate the budget using the proposed count.
            if !camera.walk {
                scope = crate::landscape::Scope {
                    people: scope.people,
                    laptop: scope.laptop,
                    economy: scope.economy,
                    grass: scope.grass,
                    ..crate::landscape::Scope::new(camera, viewport, &park, &plan)
                };
            }
            let scene = crate::landscape::Builder::snapshot(park, cat, plan, scope, season, year);
            (key, Some(Arc::new(scene)))
        };
        if self.capture.is_some() {
            preview.ready = Some(build());
            return preview.displayed(&self.scene).cloned();
        }
        let (tx, rx) = mpsc::channel();
        preview.pending = Some(rx);
        let ctx = ctx.clone();
        rayon::spawn(move || {
            if tx.send(build()).is_ok() {
                ctx.request_repaint();
            }
        });
        None
    }
}
