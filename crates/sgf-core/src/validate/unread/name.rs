//! What an entry that can't be read is called: by its own name while its bytes still show one, and
//! otherwise by its kind and id. Each stands at the head of a sentence.

use crate::cst::{self, Node};
use crate::document::Document;
use crate::emit::coord;
use crate::entity::facts::planet::is_star_class;
use crate::format::save::added::row_anchor;
use crate::keys;
use crate::lexer::{self, TokenKind};
use crate::message::Message;
use crate::ops::rules::{
    called_country, called_system, name_and_id, named_megastructure, shown_name,
};
use crate::projections::galaxy::{GalaxyGraph, Skip};
use crate::projections::read;
use crate::validate::links::Table;

/// What `skip` is called: an entry, a nebula or a whole section.
pub(crate) fn entry(doc: &Document, g: &GalaxyGraph, skip: &Skip) -> Message {
    let (section, id) = skip.error.place();
    match (section, id, Table::in_section(section)) {
        (keys::NEBULA, Some(at), _) => nebula(doc, g, usize::try_from(at).unwrap_or(usize::MAX)),
        (_, Some(id), Some(table)) => match u32::try_from(id) {
            Ok(id) => row(doc, g, table, id),
            Err(_) => Message::new(kind(table)).arg("id", id.to_string()),
        },
        _ => self::section(section),
    }
}

/// What row `id` of `table` is called: "Ferragon #489", or "System #489".
pub(crate) fn row(doc: &Document, g: &GalaxyGraph, table: Table, id: u32) -> Message {
    let anchor = row_anchor(doc, table, id).ok().flatten();
    let bytes = anchor.and_then(|at| doc.current(at).ok());
    called(g, table, id, bytes.unwrap_or_default())
        .unwrap_or_else(|| Message::new(kind(table)).arg("id", id.to_string()))
}

/// What row `id` of `table`, which `bytes` stand for, is called where they say so. Only a row that
/// shows its name on a page or in a list goes by it.
fn called(g: &GalaxyGraph, table: Table, id: u32, bytes: &[u8]) -> Option<Message> {
    let text = |key: &str| {
        let (root, src) = statement(bytes, key)?;
        Some(read::text(&root, key, src)).filter(|text| !text.is_empty())
    };
    let named = statement(bytes, keys::NAME).map(|(root, src)| read::name(&root, src));
    let filled = || {
        let shown = g.names.filled(named.as_ref()?)?;
        let reads = !shown.is_empty() && !shown.contains(['%', '$', '[', ']', '_']);
        reads.then(|| name_and_id(shown, id))
    };
    // A name put together from others reads as one only with the game's text for it.
    let spelt = || {
        let name = named.as_ref().filter(|name| name.variables.is_empty())?;
        let shown = shown_name(&g.names, name);
        (!shown.is_empty()).then(|| name_and_id(shown, id))
    };
    let star = || {
        let class = text(keys::PLANET_CLASS)?;
        is_star_class(&class)
            .then(|| Message::new("validation.damaged.star").arg("id", id.to_string()))
    };
    match table {
        Table::System => {
            let name = named?;
            called_system(g, &name.key, name.literal, id)
        }
        Table::Country => filled().or_else(|| called_country(g, named.as_ref()?, id)),
        Table::Megastructure => Some(named_megastructure(&g.names, &text(keys::TYPE)?, id)),
        Table::Planet => filled().or_else(spelt).or_else(star),
        Table::Fleet | Table::Leader | Table::Species => filled().or_else(spelt),
        _ => None,
    }
}

/// What the nebula at place `at` of the save's is called: its name, or where it is, or its place.
pub(crate) fn nebula(doc: &Document, g: &GalaxyGraph, at: usize) -> Message {
    let bytes = (doc.nebulae().get(at)).and_then(|&anchor| doc.current(anchor).ok());
    let bytes = bytes.unwrap_or_default();
    let named = statement(bytes, keys::NAME).map(|(root, src)| read::name(&root, src));
    let shown = named.map(|name| shown_name(&g.names, &name));
    if let Some(shown) = shown.filter(|shown| !shown.is_empty()) {
        return Message::text(shown);
    }
    let place = statement(bytes, keys::COORDINATE);
    match place.and_then(|(root, src)| read::coordinate(&root, src).ok()) {
        Some((x, y)) => Message::new("validation.damaged.nebula_at")
            .arg("x", coord(x))
            .arg("y", coord(y)),
        None => Message::new("validation.damaged.nebula").arg("n", (at + 1).to_string()),
    }
}

/// The first statement of `key` directly in the block `bytes` hold, read on its own, with the bytes
/// it was read from; `None` when it can't be read either, or the next key stands for its value.
pub(crate) fn statement<'b>(bytes: &'b [u8], key: &str) -> Option<(Node, &'b [u8])> {
    let mut depth = 0_usize;
    let mut found: Option<usize> = None;
    let mut before = None;
    let mut tokens = lexer::tokens(bytes, 0).peekable();
    while let Some(token) = tokens.next() {
        let last = before.replace(token);
        match token.kind {
            TokenKind::LBrace => depth += 1,
            TokenKind::RBrace => depth = depth.saturating_sub(1),
            TokenKind::Eq if depth == 1 && found.is_none() => {
                let key_at = last.filter(|last| last.span.slice(bytes) == key.as_bytes());
                found = key_at.map(|last| last.span.start);
                continue;
            }
            _ => {}
        }
        if let Some(start) = found
            && depth <= 1
        {
            let next_is_eq = tokens.peek().is_some_and(|next| next.kind == TokenKind::Eq);
            if token.kind != TokenKind::RBrace && next_is_eq {
                return None;
            }
            let src = bytes.get(start..token.span.end)?;
            return cst::parse(src, 0).ok().map(|root| (root, src));
        }
    }
    None
}

/// What a section that is no list of rows, or whose rows can't be told apart, is called.
pub(crate) fn section(section: &str) -> Message {
    Message::new(match section {
        keys::GALAXY => "validation.damaged.section.galaxy",
        keys::GALAXY_RADIUS => "validation.damaged.section.galaxy_radius",
        keys::PLAYER => "validation.damaged.section.player",
        keys::FLAGS => "validation.damaged.section.flags",
        keys::PLANETS => "validation.damaged.section.planets",
        keys::STARBASE_MGR => "validation.damaged.section.starbases",
        keys::CONSTRUCTION => "validation.damaged.section.queues",
        keys::COUNCIL_POSITIONS => "validation.damaged.section.council_positions",
        keys::SECTORS => "validation.damaged.section.sectors",
        _ => return Message::new("validation.damaged.section.other").arg("section", section),
    })
}

/// The message that calls a row of `table` by its id, each table's its own.
const fn kind(table: Table) -> &'static str {
    match table {
        Table::Agreement => "validation.damaged.agreement",
        Table::AmbientObject => "validation.damaged.ambient_object",
        Table::Army => "validation.damaged.army",
        Table::Asset => "validation.damaged.asset",
        Table::Building => "validation.damaged.building",
        Table::Bypass => "validation.damaged.bypass",
        Table::Colony => "validation.damaged.colony",
        Table::CouncilPosition => "validation.damaged.council_position",
        Table::Country => "validation.damaged.empire",
        Table::Debris => "validation.damaged.debris",
        Table::Deposit => "validation.damaged.deposit",
        Table::Design => "validation.damaged.design",
        Table::District => "validation.damaged.district",
        Table::Exhibit => "validation.damaged.exhibit",
        Table::Federation => "validation.damaged.federation",
        Table::FirstContact => "validation.damaged.first_contact",
        Table::Fleet => "validation.damaged.fleet",
        Table::FleetTemplate => "validation.damaged.fleet_template",
        Table::Focus => "validation.damaged.focus",
        Table::Ideology => "validation.damaged.ideology",
        Table::Leader => "validation.damaged.leader",
        Table::Megastructure => "validation.damaged.megastructure",
        Table::Missile => "validation.damaged.missile",
        Table::Mission => "validation.damaged.mission",
        Table::Operation => "validation.damaged.operation",
        Table::OrbitalLine => "validation.damaged.orbital_line",
        Table::PatronRelation => "validation.damaged.patron_relation",
        Table::Planet => "validation.damaged.planet",
        Table::Pop => "validation.damaged.pop",
        Table::PopFaction => "validation.damaged.pop_faction",
        Table::PopGroup => "validation.damaged.pop_group",
        Table::PopJob => "validation.damaged.pop_job",
        Table::PsionicAura => "validation.damaged.psionic_aura",
        Table::Queue => "validation.damaged.queue",
        Table::QueueItem => "validation.damaged.queue_item",
        Table::Resolution => "validation.damaged.resolution",
        Table::Rift => "validation.damaged.rift",
        Table::Sector => "validation.damaged.sector",
        Table::Ship => "validation.damaged.ship",
        Table::Site => "validation.damaged.site",
        Table::Situation => "validation.damaged.situation",
        Table::Species => "validation.damaged.species",
        Table::SpyNetwork => "validation.damaged.spy_network",
        Table::Starbase => "validation.damaged.starbase",
        Table::Storm => "validation.damaged.storm",
        Table::StormField => "validation.damaged.storm_field",
        Table::StrikeCraft => "validation.damaged.strike_craft",
        Table::System => "validation.damaged.system",
        Table::TradeRoute => "validation.damaged.trade_route",
        Table::Truce => "validation.damaged.truce",
        Table::War => "validation.damaged.war",
        Table::WaystationNetwork => "validation.damaged.waystation_network",
        Table::Wormhole => "validation.damaged.wormhole",
        Table::Zone => "validation.damaged.zone",
        Table::ZoneSlot => "validation.damaged.zone_slot",
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::kind;
    use crate::message::Message;
    use crate::validate::links::Table;

    #[test]
    fn no_two_tables_call_a_row_the_same() {
        let called = |table| Message::new(kind(table)).arg("id", "0").to_string();
        let names: BTreeSet<String> = Table::all().map(called).collect();
        assert_eq!(names.len(), Table::all().count(), "{names:?}");
    }
}
