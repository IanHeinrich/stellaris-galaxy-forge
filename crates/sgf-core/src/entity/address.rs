//! Which section holds a kind, and how to reach one entity of it.
//!
//! Two kinds sit one level deeper than the index records, so they are read through
//! [`Document::inner_index`], which scans a block body as if it were a file.
//!
//! A scenario script has no id-keyed sections: its systems are named by the anchors its
//! own index holds, so a `System` address resolves through that instead.

use crate::Span;
use crate::document::Document;
use crate::entity::EntityError;
use crate::entity::views::{EntityAddr, EntityKind};
use crate::overlay::Anchor;
use crate::validate::links::Table;

/// Where an entity's bytes stand: the anchor they are read through, and the original span
/// behind it. A statement an op inserted has no original, so it reads as entirely new.
pub(crate) struct Located {
    pub anchor: Anchor,
    pub original: Option<Span>,
}

impl Located {
    fn at(anchor: Anchor) -> Self {
        let original = match anchor {
            Anchor::Original(span) => Some(span),
            Anchor::Inserted { .. } => None,
        };
        Self { anchor, original }
    }
}

/// The statement holding `addr`, or [`EntityError::NotFound`] when the document has no
/// such section or no such id in it.
pub(crate) fn locate(doc: &Document, addr: EntityAddr) -> Result<Located, EntityError> {
    if let Some(scenario) = doc.scenario() {
        let anchor = match addr.kind {
            EntityKind::System => scenario.system(addr.id),
            _ => None,
        };
        return anchor.map(Located::at).ok_or(EntityError::NotFound(addr));
    }
    if let Some(anchor) = added(doc, addr) {
        return Ok(Located {
            anchor,
            original: None,
        });
    }
    let found = Table::from(addr.kind)
        .loaded(doc)?
        .and_then(|(index, key)| index.entity(key, u64::from(addr.id)));
    found
        .map(|entity| Located::at(Anchor::Original(entity.stmt)))
        .ok_or(EntityError::NotFound(addr))
}

/// The statement an op wrote for `addr`, which stands against no original: an inserted
/// one, or a tombstone's slot a new entity took.
fn added(doc: &Document, addr: EntityAddr) -> Option<Anchor> {
    doc.added().get(addr.kind, addr.id)
}
