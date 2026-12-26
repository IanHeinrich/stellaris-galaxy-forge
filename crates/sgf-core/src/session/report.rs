use std::collections::HashSet;

use super::{OpResult, Session};
use crate::document::{self, Document, SaveOutcome};
use crate::entity::views::{EntityAddr, EntityKind};
use crate::format::save::alloc::entity_id;
use crate::library;
use crate::ops::{Applied, Recorded, Replaced, Subject};
use crate::overlay::Anchor;
use crate::projections::galaxy::{BypassLink, Wayline, Waystation};
use crate::span::Span;
use crate::validate::links::Table;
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
        let touched_entities = touched_entities(&result);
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
                    delta.kaleidoscope = Some(self.graph.kaleidoscope);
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

/// The entities an edit rewrote, as the app addresses them: its systems, then the planets and
/// countries among its subjects, then the save's rows it wrote.
fn touched_entities(result: &OpResult) -> Vec<EntityAddr> {
    let systems = result
        .touched
        .iter()
        .map(|&id| EntityAddr::new(EntityKind::System, id));
    let subjects = result.subjects.iter().filter_map(|subject| match *subject {
        Subject::Planet { id, .. } => Some(EntityAddr::new(EntityKind::Planet, id)),
        Subject::Country(id) => Some(EntityAddr::new(EntityKind::Country, id)),
        _ => None,
    });
    let rows = result.rows.iter().copied();
    let mut listed = HashSet::new();
    systems
        .chain(subjects)
        .chain(rows)
        .filter(|&entity| listed.insert(entity))
        .collect()
}

/// The rows `applied` added, rewrote or emptied, in file order. A slot is read as it stood both
/// before and after, because one side of an add or a removal holds no row, and a row that took a
/// dead one's slot has an id of its own. A move of the date, which writes only values into
/// thousands of rows, names none.
pub(super) fn rows_written(doc: &Document, applied: &Applied) -> Vec<EntityAddr> {
    let tables: Vec<(Span, EntityKind)> = EntityKind::ALL
        .into_iter()
        .filter_map(|kind| Some((doc.index().section(Table::from(kind).section())?.stmt, kind)))
        .collect();
    let kind_at = |slot: Anchor| {
        let mut tables = tables.iter();
        let table = tables.find(|(table, _)| (table.start..table.end).contains(&slot.start()));
        table.map(|&(_, kind)| kind)
    };
    let mut rows = Vec::new();
    for Replaced {
        slot,
        before,
        after,
    } in &applied.slots
    {
        let (Recorded::Slot(before), Recorded::Slot(after)) = (before, after) else {
            continue;
        };
        let loaded = match slot {
            Anchor::Original(span) => Some(span.slice(doc.original())),
            Anchor::Inserted { .. } => None,
        };
        let Some(kind) = kind_at(*slot) else {
            continue;
        };
        let stood = [before, after].map(|slot| slot.as_deref().or(loaded));
        if stood[0] == stood[1] {
            continue;
        }
        for id in stood.into_iter().flatten().filter_map(entity_id) {
            rows.push((*slot, EntityAddr::new(kind, id)));
        }
    }
    rows.sort_unstable();
    rows.into_iter().map(|(_, row)| row).collect()
}
