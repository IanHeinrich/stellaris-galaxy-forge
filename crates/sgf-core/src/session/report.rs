use std::collections::HashSet;

use super::{OpResult, Session};
use crate::document::{self, Document, SaveOutcome};
use crate::entity::address;
use crate::entity::views::{EntityAddr, EntityKind};
use crate::library;
use crate::ops::Subject;
use crate::overlay::Anchor;
use crate::projections::galaxy::{BypassLink, Wayline, Waystation};
use crate::views::{
    Capabilities, EditResult, GalaxyDelta, GalaxyView, OpenResult, SaveReply, SaveResult, SgfError,
};

impl Session {
    /// What opening the document reports to the app: where it is, what it is, its galaxy,
    /// its issues and what it supports.
    pub fn open_result(&self) -> Result<OpenResult, SgfError> {
        Ok(OpenResult {
            path: self.path().map(|p| p.to_string_lossy().into_owned()),
            cloud: self.path().is_some_and(library::is_cloud_save),
            kind: self.kind(),
            painted: self.format().painted(&self.doc),
            title: self.title(),
            meta: self.format().meta(&self.doc)?,
            galaxy: GalaxyView::from(&self.graph),
            issues: self.validate(),
            capabilities: Capabilities::of(&self.doc),
        })
    }

    /// What `apply_op`, `undo` and `redo` report to the app.
    pub fn edit_result(&self, result: OpResult) -> EditResult {
        let touched_entities = touched_entities(&self.doc, &result.touched, &result.subjects);
        EditResult {
            entry: result.entry,
            delta: self.delta(
                &result.subjects,
                result.waystations,
                result.waylines,
                result.bypasses,
                result.renumbered,
            ),
            issues: result.issues,
            history: self.history(),
            dirty: self.is_dirty(),
            touched_entities,
            details_stale: result.details_stale,
            keeps_bodies: result.keeps_bodies,
            reclassifies: result.reclassifies,
            title: self.title(),
            meta: self.format().meta(&self.doc).ok().flatten(),
            warning: result.warning,
        }
    }

    /// What `save` and `save_as` report to the app. A save its findings held back is an answer,
    /// because the player has a question to settle.
    pub fn save_reply(
        &self,
        saved: Result<SaveOutcome, document::Error>,
    ) -> Result<SaveReply, SgfError> {
        match saved {
            Ok(outcome) => Ok(SaveReply::Saved(self.save_result(outcome))),
            Err(document::Error::LinksBroken { findings, .. }) => {
                Ok(SaveReply::LinksBroken { findings })
            }
            Err(document::Error::LinksDisagree { findings, .. }) => {
                Ok(SaveReply::LinksDisagree { findings })
            }
            Err(e) => Err(e.into()),
        }
    }

    /// What `save_copy` reports to the app, and the part of a [`SaveReply`] a landed save fills.
    pub fn save_result(&self, outcome: SaveOutcome) -> SaveResult {
        SaveResult {
            path: outcome.path.to_string_lossy().into_owned(),
            cloud: library::is_cloud_save(&outcome.path),
            backup_path: outcome.backup.map(|p| p.to_string_lossy().into_owned()),
            dirty: self.is_dirty(),
        }
    }

    /// What the map must replace after an edit of `subjects`: the systems and countries as
    /// they now project, and the systems the document no longer holds so the map drops them.
    fn delta(
        &self,
        subjects: &[Subject],
        waystations: Option<Vec<Waystation>>,
        waylines: Option<Vec<Wayline>>,
        bypasses: Option<Vec<BypassLink>>,
        renumbered: Vec<(u32, Option<u32>)>,
    ) -> GalaxyDelta {
        let mut delta = GalaxyDelta {
            waystations,
            waylines,
            bypasses,
            renumbered,
            ..GalaxyDelta::default()
        };
        let mut listed = HashSet::new();
        for subject in subjects {
            match *subject {
                Subject::Nebula(_) if delta.nebulae.is_none() => {
                    delta.nebulae = Some(self.graph.nebulae.clone());
                }
                Subject::Nebula(_) => {}
                Subject::Header(_) if delta.header.is_none() => {
                    delta.header = Some(self.graph.header.clone());
                }
                Subject::Header(_) => {}
                Subject::Flags => {
                    delta.lgate = self.graph.lgate;
                    delta.global_flags = Some(self.graph.global_flags.clone());
                }
                Subject::Settings => delta.settings.clone_from(&self.graph.settings),
                Subject::Country(id) => match self.graph.countries.iter().find(|c| c.id == id) {
                    Some(country) => delta.countries.push(country.clone()),
                    None => delta.removed_countries.push(id),
                },
                subject => {
                    for id in subject.systems() {
                        if !listed.insert(id) {
                            continue;
                        }
                        match self.system(id) {
                            Some(system) => delta.systems.push(system.clone()),
                            None => delta.removed.push(id),
                        }
                    }
                }
            }
        }
        delta
    }
}

/// The entities an edit rewrote, as the app addresses them: its `systems`, then the planets,
/// countries, megastructure rows, leaders, species, fleets and ships among its `subjects`.
fn touched_entities(doc: &Document, systems: &[u32], subjects: &[Subject]) -> Vec<EntityAddr> {
    let systems = systems
        .iter()
        .map(|&id| EntityAddr::new(EntityKind::System, id));
    let others = subjects.iter().filter_map(|subject| match *subject {
        Subject::Planet { id, .. } => Some(EntityAddr::new(EntityKind::Planet, id)),
        Subject::Country(id) => Some(EntityAddr::new(EntityKind::Country, id)),
        Subject::Record(anchor) => [
            EntityKind::Megastructure,
            EntityKind::Leader,
            EntityKind::Species,
            EntityKind::Fleet,
            EntityKind::Ship,
        ]
        .into_iter()
        .find_map(|kind| row_at(doc, kind, anchor)),
        _ => None,
    });
    systems.chain(others).collect()
}

/// The row of `kind` standing at `anchor`, an added one or one the file held.
fn row_at(doc: &Document, kind: EntityKind, anchor: Anchor) -> Option<EntityAddr> {
    let added = doc
        .added()
        .entries(kind)
        .find(|&(_, slot)| slot == anchor)
        .map(|(id, _)| EntityAddr::new(kind, id));
    added.or_else(|| loaded_at(doc, kind, anchor))
}

/// The row of `kind`, whose table is a top-level section, that the file held at `anchor`.
fn loaded_at(doc: &Document, kind: EntityKind, anchor: Anchor) -> Option<EntityAddr> {
    let Anchor::Original(stmt) = anchor else {
        return None;
    };
    let section = address(kind).section;
    let table = doc.index().section(section)?.stmt;
    if !(table.start..table.end).contains(&stmt.start) {
        return None;
    }
    let rows = doc.index().entities(section);
    let row = rows.iter().find(|row| row.stmt == stmt)?;
    Some(EntityAddr::new(kind, u32::try_from(row.id).ok()?))
}
