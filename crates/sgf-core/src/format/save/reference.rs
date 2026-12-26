//! How a site, a deposit or a bypass says what kind of thing it is on or belongs to.

use crate::document::Document;
use crate::emit::megastructure::MEGASTRUCTURE_OWNER;
use crate::emit::system::{NATURAL_WORMHOLE_OWNER, PLANET_HOLDER};
use crate::format::save::added::{row, row_at};
use crate::keys;
use crate::overlay::Anchor;
use crate::projections::read;
use crate::validate::links::Table;

/// A `{ type=N id=M }` reference that rows of one table hold to rows of another. N is a place in
/// one of the game's own lists, which an update can move, so it is read from the save.
pub(crate) struct Reference {
    /// The table whose rows hold it, under `key`.
    from: Table,
    key: &'static str,
    /// The table whose row it names, which names the first back under `back` when that is given.
    to: Table,
    back: Option<&'static str>,
    /// N as the saves seen so far write it.
    known: &'static str,
}

/// A bypass's `owner` when that is a megastructure.
pub(crate) const MEGASTRUCTURE_BYPASS: Reference = Reference {
    from: Table::Bypass,
    key: keys::OWNER,
    to: Table::Megastructure,
    back: Some(keys::BYPASS),
    known: MEGASTRUCTURE_OWNER,
};

/// A bypass's `owner` when that is a natural wormhole.
pub(crate) const WORMHOLE_BYPASS: Reference = Reference {
    from: Table::Bypass,
    key: keys::OWNER,
    to: Table::Wormhole,
    back: Some(keys::BYPASS),
    known: NATURAL_WORMHOLE_OWNER,
};

/// A deposit's `deposit_holder` when that is a planet.
pub(crate) const DEPOSIT_ON_PLANET: Reference = Reference {
    from: Table::Deposit,
    key: keys::DEPOSIT_HOLDER,
    to: Table::Planet,
    back: Some(keys::DEPOSITS),
    known: PLANET_HOLDER,
};

/// A dig site's `location` when that is a planet, which doesn't name its site.
pub(crate) const SITE_ON_PLANET: Reference = Reference {
    from: Table::Site,
    key: keys::LOCATION,
    to: Table::Planet,
    back: None,
    known: "2",
};

impl Reference {
    /// The N this reference has in the save: that of the first live row which holds one to a live
    /// row that agrees, or the known one when no row does. A row that can't be read is passed over.
    pub(crate) fn kind_in(&self, doc: &Document) -> String {
        let loaded = self.from.loaded(doc).ok().flatten();
        let loaded = loaded
            .into_iter()
            .flat_map(|(index, key)| index.entities(key))
            .filter_map(|entity| {
                let anchor = Anchor::Original(entity.stmt);
                let id = u32::try_from(entity.id).ok()?;
                (!doc.overlay().removed(anchor, doc.original())).then_some((id, anchor))
            });
        // The rows an op wrote come first, so that a long run of adds looks one row up each.
        doc.added()
            .entries(self.from)
            .chain(loaded)
            .find_map(|(id, anchor)| self.kind_at(doc, id, anchor))
            .unwrap_or_else(|| self.known.to_owned())
    }

    fn kind_at(&self, doc: &Document, id: u32, anchor: Anchor) -> Option<String> {
        let holder = row_at(doc, self.from, id, anchor).ok()??;
        let reference = holder.node.find(self.key, holder.src)?;
        let named = read::scalar_u32(reference, keys::ID, holder.src)?;
        let named = row(doc, self.to, named).ok()??;
        let agrees = self.back.is_none_or(|back| {
            read::scalar_u32(&named.node, back, named.src) == Some(id)
                || read::ids(&named.node, back, named.src).contains(&id)
        });
        let kind = read::scalar(reference, keys::TYPE, holder.src)?;
        agrees.then(|| kind.to_owned())
    }
}
