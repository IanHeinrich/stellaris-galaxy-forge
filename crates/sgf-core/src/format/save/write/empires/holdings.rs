//! What a country's lists hold of colonies, bodies, armies and fleets it loses or gets.

use crate::Span;
use crate::cst::Node;
use crate::document::Document;
use crate::emit::{Lines, inline};
use crate::format::save::read::table_rows::{live, some_id, some_ids};
use crate::format::save::write::id_list::{append, held, missing, unlist};
use crate::format::save::write::lists;
use crate::format::save::write::place::{self, insert_key};
use crate::keys;
use crate::ops::{Edit, OpError};
use crate::projections::read;
use crate::validate::links::Table;

/// Colonies, the bodies they or its stations hold, armies and fleets, as a country lists them.
#[derive(Clone, Copy, Default)]
pub(crate) struct CountryHoldings<'a> {
    pub(crate) colonies: &'a [u32],
    pub(crate) planets: &'a [u32],
    pub(crate) armies: &'a [u32],
    pub(crate) fleets: &'a [u32],
}

impl<'a> CountryHoldings<'a> {
    pub(crate) fn planets(planets: &'a [u32]) -> Self {
        Self {
            planets,
            ..Self::default()
        }
    }

    pub(crate) fn armies(armies: &'a [u32]) -> Self {
        Self {
            armies,
            ..Self::default()
        }
    }

    pub(crate) fn fleets(fleets: &'a [u32]) -> Self {
        Self {
            fleets,
            ..Self::default()
        }
    }
}

impl CountryHoldings<'_> {
    /// Take them out of the country's lists.
    pub(crate) fn leave(&self, edit: &mut Edit) -> Result<(), OpError> {
        unlist(edit, &lists::country::OWNED_ARMIES, self.armies)?;
        unlist(edit, &lists::country::OWNED_PLANETS, self.colonies)?;
        unlist(edit, &lists::country::CONTROLLED_COLONIES, self.colonies)?;
        unlist(edit, &lists::country::CONTROLLED_PLANETS, self.planets)?;
        unlist_fleets(edit, self.fleets)
    }

    /// Put them last in the country's lists, those it lists already left where they are, and the
    /// fleets of `sensed` in its `sensor_range_fleets` too.
    pub(crate) fn join(&self, edit: &mut Edit, sensed: &[u32]) -> Result<(), OpError> {
        let sensed = missing(edit, &lists::country::SENSOR_RANGE_FLEETS, sensed)?;
        append(edit, &lists::country::SENSOR_RANGE_FLEETS, &sensed)?;
        list_fleets(edit, self.fleets)?;
        // In file order, since those the country lacks are written one after another.
        for (list, ids) in [
            (&lists::country::OWNED_ARMIES, self.armies),
            (&lists::country::OWNED_PLANETS, self.colonies),
            (&lists::country::CONTROLLED_COLONIES, self.colonies),
            (&lists::country::CONTROLLED_PLANETS, self.planets),
        ] {
            let ids = missing(edit, list, ids)?;
            append(edit, list, &ids)?;
        }
        Ok(())
    }
}

/// Whether the country has an id in each list [`CountryHoldings::join`] adds to, so that whatever
/// is added lands after the last one.
pub(crate) fn takes_more(edit: &Edit) -> Result<bool, OpError> {
    for list in [
        &lists::country::SENSOR_RANGE_FLEETS,
        &lists::country::OWNED_ARMIES,
        &lists::country::OWNED_PLANETS,
        &lists::country::CONTROLLED_COLONIES,
        &lists::country::CONTROLLED_PLANETS,
    ] {
        if held(edit, list)?.is_empty() {
            return Ok(false);
        }
    }
    let fleets = owned_fleets(edit)?;
    Ok(fleets.is_some_and(|list| !list.children().is_empty()))
}

/// The country's `fleets_manager.owned_fleets`.
fn owned_fleets(edit: &Edit) -> Result<Option<&Node>, OpError> {
    let manager = edit.entity()?.find(keys::FLEETS_MANAGER, &edit.buf);
    Ok(manager.and_then(|manager| manager.find(keys::OWNED_FLEETS, &edit.buf)))
}

/// Take `fleets` out of the country's `fleets_manager.owned_fleets` and `sensor_range_fleets`.
fn unlist_fleets(edit: &mut Edit, fleets: &[u32]) -> Result<(), OpError> {
    if fleets.is_empty() {
        return Ok(());
    }
    unlist(edit, &lists::country::SENSOR_RANGE_FLEETS, fleets)?;
    let named = |entry: &Node| {
        let fleet = read::scalar_u32(entry, keys::FLEET, &edit.buf);
        entry.key.is_none() && fleet.is_some_and(|fleet| fleets.contains(&fleet))
    };
    let entries: Vec<Span> = (owned_fleets(edit)?.into_iter())
        .flat_map(|list| list.children().iter())
        .filter(|entry| named(entry))
        .map(Node::span)
        .collect();
    for span in entries {
        edit.bytes().remove_lines(span);
    }
    Ok(())
}

/// Put `fleets` last in the country's `fleets_manager.owned_fleets`, writing the list it lacks.
fn list_fleets(edit: &mut Edit, fleets: &[u32]) -> Result<(), OpError> {
    if fleets.is_empty() {
        return Ok(());
    }
    let entries = |indent: &[u8]| {
        let mut w = Lines::new(indent);
        for fleet in fleets {
            w.line(0, "{");
            w.pair(1, keys::FLEET, &fleet.to_string());
            w.close(0);
            w.separator();
        }
        w.into_bytes()
    };
    if let Some(list) = owned_fleets(edit)?.cloned() {
        edit.require_block_shape(&list)?;
        let (at, indent) = edit.before_close(&list);
        edit.insert(at, entries(&indent));
        return Ok(());
    }
    let path = [keys::FLEETS_MANAGER];
    insert_key(edit, &path, &place::country::OWNED_FLEETS, |indent| {
        let mut w = Lines::new(indent);
        w.open(0, keys::OWNED_FLEETS);
        w.line(1, "");
        w.bytes(&entries(w.indent(1).as_bytes()));
        w.close(0);
        inline(indent, &w.into_bytes())
    })
}

/// Give a country the colony with the most pops of those it keeps as its capital, as the game
/// does, when the one it has is one of `going`, which its `owned_planets` still lists. One left
/// with no colony names no capital, as no country without colonies does.
pub(crate) fn move_capital(doc: &Document, edit: &mut Edit, going: &[u32]) -> Result<(), OpError> {
    let entity = edit.entity()?;
    let Some(line) = entity.find(keys::CAPITAL, &edit.buf).map(Node::span) else {
        return Ok(());
    };
    if !some_id(entity, keys::CAPITAL, &edit.buf).is_some_and(|capital| going.contains(&capital)) {
        return Ok(());
    }
    match capital_without(doc, entity, &edit.buf, going)? {
        Some(kept) => edit.set_scalar(&[keys::CAPITAL], kept.to_string())?,
        None => edit.bytes().remove_statement(line),
    }
    Ok(())
}

/// The capital the country whose entity is `node` has once the colonies `going` are gone.
pub(crate) fn capital_without(
    doc: &Document,
    node: &Node,
    src: &[u8],
    going: &[u32],
) -> Result<Option<u32>, OpError> {
    let capital = some_id(node, keys::CAPITAL, src);
    match capital.is_some_and(|capital| going.contains(&capital)) {
        true => most_pops(doc, &some_ids(node, keys::OWNED_PLANETS, src), going),
        false => Ok(capital),
    }
}

/// The colony with the most pops of `colonies` but those `going`, the first on a tie.
pub(crate) fn most_pops(
    doc: &Document,
    colonies: &[u32],
    going: &[u32],
) -> Result<Option<u32>, OpError> {
    let mut kept: Option<(u32, u32)> = None;
    for &id in colonies.iter().filter(|id| !going.contains(id)) {
        let pops = live(doc, Table::Colony, id)?
            .and_then(|colony| read::scalar_u32(&colony.node, keys::NUM_SAPIENT_POPS, colony.src))
            .unwrap_or(0);
        if kept.is_none_or(|(_, most)| pops > most) {
            kept = Some((id, pops));
        }
    }
    Ok(kept.map(|(id, _)| id))
}
