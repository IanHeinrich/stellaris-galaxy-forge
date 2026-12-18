//! A `megastructures` row and what names it: its system's `megastructures`, its owner's
//! `owned_megastructures`, what its body names and its flags, and the `bypasses` row
//! it brings with it, which other bypasses name in their connections.
//!
//! A bypass row the file held is emptied rather than erased, so that its slot stays where
//! an inverse can write it back; one an op wrote is erased. Either way nothing is left in
//! the table, since a tombstone there shows a broken bypass on the galaxy map.

use crate::NULL_ID;
use crate::Span;
use crate::cst::Node;
use crate::document::Document;
use crate::emit::megastructure::{MegastructureRow, megastructure_row};
use crate::entity::facts::{megastructure, planet};
use crate::entity::views::EntityKind;
use crate::format::save::added::{Table, row, rows, rows_containing};
use crate::format::save::alloc::SlotTable;
use crate::format::save::write::flags;
use crate::format::save::write::id_list::{Emptied, append, unlist};
use crate::format::save::write::place;
use crate::format::save::write::restore::{Gone, Saved, live};
use crate::format::save::write::shared::{unname_rows, write_slot};
use crate::format::save::{
    entity_at, planet_entity, planet_statement, planet_system, system_statement,
};
use crate::keys;
use crate::message::Message;
use crate::ops::rules::FURNACE_ENTITY;
use crate::ops::{
    BodyMarks, Emitted, MegastructureRefusal, OpError, Plan, RefusedStructure, SavedTable, Subject,
};
use crate::overlay::Anchor;
use crate::projections::name::NameTemplate;
use crate::projections::read;
use crate::session::Session;

/// The `megastructures` table.
pub(crate) const MEGASTRUCTURES: Table = Table::Entity(EntityKind::Megastructure);

/// The bypass types a row the editor adds or moves may stand for: those tried in game.
pub const BYPASS_KINDS: [&str; 3] = [GATEWAY, RELAY, LGATE];
/// The bypass types a row the editor deletes may stand for: those whose row links nothing
/// but the row, or a gateway's or relay's partners.
pub(crate) const DELETED_BYPASS_KINDS: [&str; 4] = [GATEWAY, RELAY, LGATE, QUANTUM_CATAPULT];
pub(crate) const GATEWAY: &str = "gateway";
pub(crate) const RELAY: &str = "relay_bypass";
pub(crate) const LGATE: &str = "lgate";
pub(crate) const QUANTUM_CATAPULT: &str = "quantum_catapult";

/// The system flag a system needs for a bypass of type `kind` in it to work.
pub(crate) fn system_flag(kind: &str) -> Option<&'static str> {
    // The game links an L-Gate to the L-Cluster only in a system with the flag `lgate`.
    (kind == LGATE).then_some(LGATE)
}

/// The planet flag the game's habitat orbitals set on their body when they are spawned.
pub(crate) const HAS_ORBITAL: &str = "has_orbital";

/// Whether body `node` takes an orbital: it lacks [`HAS_ORBITAL`], as the game keeps one orbital
/// to a body and lets it share with any other megastructure.
pub(crate) fn takes_orbital(node: &Node, src: &[u8]) -> bool {
    !read::has_flag(node, src, HAS_ORBITAL)
}

/// Whether save body `body` takes an orbital, as [`takes_orbital`] says.
pub(crate) fn body_takes_orbital(doc: &Document, body: u32) -> Result<bool, OpError> {
    let (node, src) = planet_entity(doc, body)?;
    Ok(takes_orbital(&node, src))
}

/// The planet flags a built or ruined megastructure leaves on its body.
pub(crate) const BODY_FLAGS: [&str; 4] = [
    keys::HAS_MEGASTRUCTURE,
    keys::HAS_ARC_FURNACE,
    keys::RUINED_ORBITAL_RING_PLANET,
    HAS_ORBITAL,
];

/// The planet flags the game sets with `has_megastructure` on the body under a Galactic Hall,
/// and takes off with the Hall.
const HALL_FLAGS: [&str; 2] = [keys::MEGASTRUCTURE, keys::HAS_GALACTIC_HALL];

/// What refuses an add of `kind`, for the reason it is given.
pub(crate) fn refuse(kind: RefusedStructure) -> impl Fn(Message) -> OpError {
    move |reason| refused(&kind, MegastructureRefusal::Other(reason))
}

/// The refusal of an add of `kind` for `reason`.
pub(crate) fn refused(kind: &RefusedStructure, reason: MegastructureRefusal) -> OpError {
    OpError::MegastructureRefused {
        kind: kind.clone(),
        reason: Box::new(reason),
    }
}

/// Whether body `body`, whose entry is `node`, names a row that holds it: a `megastructure` key,
/// whatever it names, or a list with the id of a live row on the body. 0.27.8 left ids of rows
/// it deleted or moved away in the list.
pub(crate) fn names_holder(
    doc: &Document,
    body: u32,
    node: &Node,
    src: &[u8],
) -> Result<bool, OpError> {
    let listed = read::ids(node, keys::MEGASTRUCTURES, src);
    Ok(node.find(keys::MEGASTRUCTURE, src).is_some()
        || (!listed.is_empty() && rows_on(doc, body)?.iter().any(|id| listed.contains(id))))
}

/// The live rows whose `planet` is body `body`, in table order.
pub(crate) fn rows_on(doc: &Document, body: u32) -> Result<Vec<u32>, OpError> {
    Ok(typed_rows_on(doc, body)?
        .into_iter()
        .map(|(id, _)| id)
        .collect())
}

/// The live rows whose `planet` is body `body`, each with its `type`, in table order.
pub(crate) fn typed_rows_on(doc: &Document, body: u32) -> Result<Vec<(u32, String)>, OpError> {
    // A row's planet is written in decimal, so a row without the body's digits is not on it.
    let digits = body.to_string();
    Ok(rows_containing(doc, MEGASTRUCTURES, digits.as_bytes())?
        .iter()
        .filter(|row| read::scalar_u32(&row.node, keys::PLANET, row.src) == Some(body))
        .map(|row| (row.id, read::text(&row.node, keys::TYPE, row.src)))
        .collect())
}

/// The live rows whose system and owner, as `coordinate.origin` and `owner` name them, `keep`
/// picks, each with its `type`, in table order.
pub(crate) fn typed_rows_where(
    doc: &Document,
    keep: impl Fn(Option<u32>, Option<u32>) -> bool,
) -> Result<Vec<(u32, String)>, OpError> {
    Ok(rows(doc, MEGASTRUCTURES)?
        .iter()
        .filter_map(|row| {
            let facts = megastructure::read(&row.node, row.src);
            keep(facts.origin, facts.owner).then_some((row.id, facts.kind))
        })
        .collect())
}

/// The live row on body `body` besides those in `going` that a 4.5 body's `megastructure` key
/// names when its row goes, taken as the newest: the last added since the file was opened,
/// else the one with the highest id. Slots are reused and an upgrade keeps its id, so the id is
/// a guess until a save the game wrote shows which row it names.
pub(crate) fn newest_besides(
    doc: &Document,
    body: u32,
    going: &[u32],
) -> Result<Option<u32>, OpError> {
    let left: Vec<u32> = rows_on(doc, body)?
        .into_iter()
        .filter(|id| !going.contains(id))
        .collect();
    // An added row takes the slot past the highest, so the last added has the highest id.
    let added = |id: &u32| doc.added().get(EntityKind::Megastructure, *id).is_some();
    let newest_added = left.iter().copied().filter(added).max();
    Ok(newest_added.or_else(|| left.iter().copied().max()))
}

/// The flags of body `node` that may go with rows `ids`: [`BODY_FLAGS`], and [`HALL_FLAGS`]
/// from under a Hall unless the rows were added since the file was opened. An add writes
/// neither of those, so taking its row out again leaves a Hall's on the body.
pub(crate) fn left_flags(
    doc: &Document,
    node: &Node,
    src: &[u8],
    ids: &[u32],
) -> impl Fn(&str) -> bool + use<> {
    let hall = read::has_flag(node, src, keys::HAS_GALACTIC_HALL)
        && ids
            .iter()
            .any(|&id| doc.added().get(EntityKind::Megastructure, id).is_none());
    move |flag| BODY_FLAGS.contains(&flag) || (hall && HALL_FLAGS.contains(&flag))
}

/// Whether a row of type `kind` leaves the planet flag `flag` on its body, as `marks` say; `None`
/// for a type they hold nothing of. A Hall's own flags go with `has_megastructure`.
pub(crate) fn leaves(marks: &BodyMarks, kind: &str, flag: &str) -> Option<bool> {
    let flag = match HALL_FLAGS.contains(&flag) {
        true => keys::HAS_MEGASTRUCTURE,
        false => flag,
    };
    marks
        .of(kind)
        .map(|own| own.flags.iter().any(|set| set == flag))
}

/// Whether a row of type `kind` hides its body under an Arc Furnace's model, as `marks` say;
/// `None` for a type they hold nothing of.
pub(crate) fn hides(marks: &BodyMarks, kind: &str) -> Option<bool> {
    marks.of(kind).map(|own| own.furnace_model)
}

/// Whether a mark goes from a body that rows of the types `staying` keep: a row of `going`
/// leaves it, and every staying row is known not to. `mark` says whether a type leaves it.
fn goes_from_shared(going: &[&str], staying: &[&str], mark: impl Fn(&str) -> Option<bool>) -> bool {
    going.iter().any(|kind| mark(kind) == Some(true))
        && staying.iter().all(|kind| mark(kind) == Some(false))
}

/// One live `megastructures` row and what it names.
#[derive(Debug, Clone)]
pub(crate) struct Tied {
    pub(crate) id: u32,
    pub(crate) anchor: Anchor,
    /// The `type`, such as `think_tank_3`.
    pub(crate) kind: String,
    /// `coordinate.origin`; `None` when the row names no system.
    pub(crate) system: Option<u32>,
    pub(crate) owner: Option<u32>,
    /// `graphical_culture`.
    pub(crate) culture: Option<String>,
    pub(crate) planet: Option<u32>,
    pub(crate) bypass: Option<u32>,
    /// `save_on_death=1`: the game logs the row in `dead_mega_structure` when it goes.
    pub(crate) save_on_death: bool,
}

impl Tied {
    /// Its `graphical_culture`, unless that is its owner's.
    pub(crate) fn own_culture(&self, doc: &Document) -> Result<Option<String>, OpError> {
        let owner = match self.owner {
            Some(owner) => live(doc, SavedTable::Country, owner)?,
            None => None,
        };
        let owners = owner
            .as_ref()
            .and_then(|owner| read::scalar(&owner.node, keys::GRAPHICAL_CULTURE, owner.src));
        Ok(self
            .culture
            .clone()
            .filter(|culture| owners != Some(culture.as_str())))
    }
}

/// Row `id` as the bytes now standing for it hold it; `None` when the save holds no such
/// row, holds its tombstone, or an op took it out.
pub(crate) fn read(doc: &Document, id: u32) -> Result<Option<Tied>, OpError> {
    let Some(row) = row(doc, MEGASTRUCTURES, id)? else {
        return Ok(None);
    };
    let facts = megastructure::read(&row.node, row.src);
    Ok(Some(Tied {
        id,
        anchor: row.anchor,
        kind: facts.kind,
        system: facts.origin,
        owner: facts.owner,
        culture: facts.graphical_culture,
        planet: facts.planet,
        bypass: facts.bypass,
        save_on_death: read::scalar(&row.node, keys::SAVE_ON_DEATH, row.src) == Some("1"),
    }))
}

/// A `megastructures` row [`write_rows`] writes finished.
pub(crate) struct NewRow<'a> {
    pub(crate) name: Option<&'a NameTemplate>,
    pub(crate) kind: &'a str,
    pub(crate) at: (f64, f64),
    pub(crate) owner: Option<u32>,
    pub(crate) culture: Option<&'a str>,
    pub(crate) planet: Option<u32>,
    pub(crate) bypass: Option<u32>,
}

/// Write `rows` of system `system`, each in the slot past the highest the table has used,
/// and list them in the system's `megastructures` and each owner's `owned_megastructures`.
/// Returns their ids. The counterpart of [`unlink_all`].
pub(crate) fn write_rows(
    plan: &mut Plan,
    s: &Session,
    system: u32,
    rows: &[NewRow],
) -> Result<Vec<u32>, OpError> {
    let mut table = SlotTable::megastructures(&s.doc)?;
    let mut ids = Vec::with_capacity(rows.len());
    for new in rows {
        let slot = table.append();
        let id = slot.id();
        let row = MegastructureRow {
            id,
            name: new.name,
            kind: new.kind,
            at: new.at,
            system,
            owner: new.owner,
            culture: new.culture,
            planet: new.planet.unwrap_or(NULL_ID),
            bypass: new.bypass,
        };
        write_slot(plan, &s.doc, slot, &mut table, Emitted::Record, |indent| {
            megastructure_row(indent, &row)
        })?;
        ids.push(id);
    }
    append(
        plan.edit(&s.doc, system)?,
        &place::system::MEGASTRUCTURES,
        &ids,
    )?;
    let mut owners: Vec<u32> = rows.iter().filter_map(|new| new.owner).collect();
    owners.sort_unstable();
    owners.dedup();
    for owner in owners {
        let owned: Vec<u32> = rows
            .iter()
            .zip(&ids)
            .filter(|(new, _)| new.owner == Some(owner))
            .map(|(_, &id)| id)
            .collect();
        append(
            plan.edit_country(&s.doc, owner)?,
            &place::country::OWNED_MEGASTRUCTURES,
            &owned,
        )?;
    }
    Ok(ids)
}

/// Take row `tied`'s id out of its system's `megastructures` and its owner's
/// `owned_megastructures`, each list going with its last id, and what its body names. The
/// body also loses each flag the structure left and an Arc Furnace's hiding model, as
/// [`unlink_body`] takes them. The row itself is the caller's. With `saved`, each entity
/// rewritten is kept for the inverse.
pub(crate) fn unlink(
    plan: &mut Plan,
    s: &Session,
    tied: &Tied,
    saved: Option<&mut Saved>,
) -> Result<(), OpError> {
    unlink_all(plan, s, std::slice::from_ref(tied), saved)
}

/// [`unlink`] for rows that go together, so that a list goes with the last of them and a
/// body they all name keeps nothing they left.
pub(crate) fn unlink_all(
    plan: &mut Plan,
    s: &Session,
    rows: &[Tied],
    saved: Option<&mut Saved>,
) -> Result<(), OpError> {
    unlink_beside(plan, s, rows, saved, Gone::default(), Takes::KNOWN_NONE)
}

/// [`unlink_all`] but for the lists of what `gone` takes whole.
pub(crate) fn unlink_beside(
    plan: &mut Plan,
    s: &Session,
    rows: &[Tied],
    mut saved: Option<&mut Saved>,
    gone: Gone,
    takes: Takes,
) -> Result<(), OpError> {
    let doc = &s.doc;
    let naming = |pick: fn(&Tied) -> Option<u32>, id: u32| -> Vec<u32> {
        rows.iter()
            .filter(|tied| pick(tied) == Some(id))
            .map(|tied| tied.id)
            .collect()
    };
    for system in distinct(rows, |tied| tied.system) {
        if gone.system == Some(system) {
            continue;
        }
        let anchor = system_statement(doc, system).ok_or(OpError::UnknownSystem(system))?;
        keep(&mut saved, doc, SavedTable::System, system, anchor)?;
        unlist(
            plan.edit(doc, system)?,
            keys::MEGASTRUCTURES,
            &naming(|tied| tied.system, system),
            Emptied::Drop,
        )?;
    }
    for owner in distinct(rows, |tied| tied.owner) {
        let Some(country) = live(doc, SavedTable::Country, owner)? else {
            continue;
        };
        let listed = read::ids(&country.node, keys::OWNED_MEGASTRUCTURES, country.src);
        let gone: Vec<u32> = naming(|tied| tied.owner, owner)
            .into_iter()
            .filter(|id| listed.contains(id))
            .collect();
        if gone.is_empty() {
            continue;
        }
        keep(&mut saved, doc, SavedTable::Country, owner, country.anchor)?;
        unlist(
            plan.edit_country(doc, owner)?,
            keys::OWNED_MEGASTRUCTURES,
            &gone,
            Emptied::Drop,
        )?;
    }
    let going: Vec<u32> = rows.iter().map(|tied| tied.id).collect();
    for planet in distinct(rows, |tied| tied.planet) {
        if gone.planets.contains(&planet) {
            continue;
        }
        let named = naming(|tied| tied.planet, planet);
        unlink_body(plan, s, &named, &going, planet, &mut saved, takes)?;
    }
    Ok(())
}

/// Take row `id` out of the list of every planet but `planet` and those `gone` takes that
/// names it, keeping each in `saved`: 0.27.8 left the id behind when it moved a row.
pub(crate) fn unlist_elsewhere(
    plan: &mut Plan,
    s: &Session,
    id: u32,
    planet: Option<u32>,
    saved: &mut Saved,
    gone: Gone,
) -> Result<(), OpError> {
    let doc = &s.doc;
    let planets = Table::Entity(EntityKind::Planet);
    for row in rows_containing(doc, planets, b"\tmegastructures=")? {
        if Some(row.id) == planet
            || gone.planets.contains(&row.id)
            || !read::ids(&row.node, keys::MEGASTRUCTURES, row.src).contains(&id)
        {
            continue;
        }
        let system = planet_system(&row.node, row.src, row.id)?;
        saved.keep(doc, SavedTable::Planet, row.id, row.anchor)?;
        let edit = plan.edit_planet(doc, row.id, system)?;
        unlist(edit, keys::MEGASTRUCTURES, &[id], Emptied::Drop)?;
    }
    Ok(())
}

/// The ids `pick` reads from `rows`, each once, in order.
fn distinct(rows: &[Tied], pick: fn(&Tied) -> Option<u32>) -> Vec<u32> {
    let mut ids: Vec<u32> = rows.iter().filter_map(pick).collect();
    ids.sort_unstable();
    ids.dedup();
    ids
}

/// Which marks rows being unlinked take off their body.
#[derive(Clone, Copy)]
pub(crate) enum Takes<'m> {
    /// Those [`unlink_body`] picks as these say what each type leaves.
    Marks(&'m BodyMarks),
    /// The planet flags `flags` the add that wrote the row wrote, but for one a row left on the
    /// body leaves as `marks` say. A row the marks hold nothing of stood there when the add
    /// found the flag missing, unless it came later, so it is taken not to leave it.
    Written {
        flags: &'m [String],
        marks: &'m BodyMarks,
    },
}

impl Takes<'static> {
    /// [`Takes::Marks`] knowing no type: a shared body keeps every mark.
    pub(crate) const KNOWN_NONE: Self = Self::Marks(&NO_MARKS);
}

static NO_MARKS: BodyMarks = BodyMarks(std::collections::BTreeMap::new());

/// Have `planet` name none of rows `named`. With [`Takes::Written`] it loses those flags no row
/// left is known to leave. With
/// [`Takes::Marks`] and no live row other than those `going` left on it, it loses every flag a
/// megastructure leaves and an Arc Furnace's hiding model; with rows left, only a mark a row of
/// `named` leaves and every row left is known not to, so a type the marks hold nothing of keeps
/// them all. A `megastructure` key naming one of them names the newest row left.
pub(crate) fn unlink_body(
    plan: &mut Plan,
    s: &Session,
    named: &[u32],
    going: &[u32],
    planet: u32,
    saved: &mut Option<&mut Saved>,
    takes: Takes,
) -> Result<(), OpError> {
    let doc = &s.doc;
    let Some(anchor) = planet_statement(doc, planet)? else {
        return Ok(());
    };
    let Some((node, src)) = entity_at(doc, anchor)
        .map_err(|e| Subject::Record(anchor).parse_error(e.offset, e.reason))?
    else {
        return Ok(());
    };
    let system = planet_system(&node, src, planet)?;
    let spans = taken(doc, planet, &node, src, named, going, takes)?.spans;
    let names = planet::megastructures(&node, src)
        .iter()
        .any(|id| named.contains(id));
    if !names && spans.is_empty() {
        return Ok(());
    }
    keep(saved, doc, SavedTable::Planet, planet, anchor)?;
    let edit = plan.edit_planet(doc, planet, system)?;
    let newest = newest_besides(doc, planet, going)?;
    unname_rows(edit, named, newest)?;
    for span in spans {
        edit.bytes().remove_statement(span);
    }
    Ok(())
}

/// What [`unlink_body`] takes off a body.
pub(crate) struct Taken {
    /// The statements it removes.
    pub(crate) spans: Vec<Span>,
    /// The planet flags among them.
    pub(crate) flags: Vec<String>,
}

/// What unlinking rows `named` of planet `planet`, whose entry is `node`, takes off it, those
/// in `going` going too: the flags (the whole `flags` block when nothing else is in it) and an
/// Arc Furnace's hiding model, as [`unlink_body`] picks them.
pub(crate) fn taken(
    doc: &Document,
    planet: u32,
    node: &Node,
    src: &[u8],
    named: &[u32],
    going: &[u32],
    takes: Takes,
) -> Result<Taken, OpError> {
    let on: Vec<(u32, String)> = typed_rows_on(doc, planet)?;
    let kinds = |pick: &dyn Fn(u32) -> bool| -> Vec<&str> {
        on.iter()
            .filter(|(id, _)| pick(*id))
            .map(|(_, kind)| kind.as_str())
            .collect()
    };
    let leaving = kinds(&|id| named.contains(&id));
    let staying = kinds(&|id| !going.contains(&id));
    let alone = staying.is_empty();
    let left = left_flags(doc, node, src, named);
    let model = match takes {
        Takes::Written { .. } => false,
        Takes::Marks(marks) => {
            alone || goes_from_shared(&leaving, &staying, |kind| hides(marks, kind))
        }
    };
    let goes = |flag: &str| match takes {
        Takes::Written { flags, marks } => {
            flags.iter().any(|f| f == flag)
                && !staying
                    .iter()
                    .any(|kind| leaves(marks, kind, flag) == Some(true))
        }
        Takes::Marks(marks) => {
            left(flag)
                && (alone || goes_from_shared(&leaving, &staying, |kind| leaves(marks, kind, flag)))
        }
    };
    let flags = read::flags(node, src)
        .filter(|flag| goes(flag))
        .map(str::to_owned)
        .collect();
    let mut spans = flags::flag_spans(node, src, goes);
    if model {
        spans.extend(
            node.find_all(keys::ENTITY_NAME, src)
                .filter(|name| name.scalar_str(src) == Some(FURNACE_ENTITY))
                .map(Node::span),
        );
    }
    Ok(Taken { spans, flags })
}

/// Take bypass `bypass` of system `system` out: the row is emptied when the file held it
/// and erased when an op wrote it, its id leaves the system's `bypasses` and every other
/// bypass's `connections`, `active_connections` and `linked_to`. Each country's
/// `usable_bypasses` and a fleet's `bypass_from` and `bypass_to` are left for the game, as
/// a removed wormhole leaves them. With `saved`, each entity rewritten is kept for the
/// inverse.
pub(crate) fn drop_bypass(
    plan: &mut Plan,
    s: &Session,
    system: u32,
    bypass: u32,
    saved: Option<&mut Saved>,
) -> Result<(), OpError> {
    drop_bypass_beside(plan, s, system, bypass, saved, Gone::default())
}

/// [`drop_bypass`] but for the other rows and the system's list that `gone` takes whole.
pub(crate) fn drop_bypass_beside(
    plan: &mut Plan,
    s: &Session,
    system: u32,
    bypass: u32,
    mut saved: Option<&mut Saved>,
    gone: Gone,
) -> Result<(), OpError> {
    let doc = &s.doc;
    if let Some(own) = row(doc, Table::Bypass, bypass)? {
        if doc.added().get(Table::Bypass, bypass).is_some() {
            plan.erase(doc, Subject::Record(own.anchor), own.anchor)?;
        } else {
            keep(&mut saved, doc, SavedTable::Bypass, bypass, own.anchor)?;
            plan.replace(doc, Subject::Record(own.anchor), own.anchor, Vec::new())?;
        }
    }
    for other in rows(doc, Table::Bypass)? {
        if other.id == bypass
            || gone.bypasses.contains(&other.id)
            || !names_bypass(&other.node, other.src, bypass)
        {
            continue;
        }
        keep(&mut saved, doc, SavedTable::Bypass, other.id, other.anchor)?;
        let edit = plan.edit_record(doc, other.anchor)?;
        unlist(edit, keys::CONNECTIONS, &[bypass], Emptied::Drop)?;
        unlist(edit, keys::ACTIVE_CONNECTIONS, &[bypass], Emptied::Drop)?;
        let linked: Vec<Span> = edit
            .entity()?
            .find_all(keys::LINKED_TO, &edit.buf)
            .filter(|key| key.scalar_str(&edit.buf).and_then(|t| t.parse().ok()) == Some(bypass))
            .map(Node::span)
            .collect();
        for span in linked {
            edit.bytes().remove_statement(span);
        }
    }
    if gone.system == Some(system) {
        return Ok(());
    }
    let anchor = system_statement(doc, system).ok_or(OpError::UnknownSystem(system))?;
    keep(&mut saved, doc, SavedTable::System, system, anchor)?;
    unlist(
        plan.edit(doc, system)?,
        keys::BYPASSES,
        &[bypass],
        Emptied::Drop,
    )?;
    Ok(())
}

/// Whether bypass row `node` names `bypass` as a connection or the other end of its link.
fn names_bypass(node: &Node, src: &[u8], bypass: u32) -> bool {
    read::ids(node, keys::CONNECTIONS, src).contains(&bypass)
        || read::ids(node, keys::ACTIVE_CONNECTIONS, src).contains(&bypass)
        || read::scalar_u32(node, keys::LINKED_TO, src) == Some(bypass)
}

fn keep(
    saved: &mut Option<&mut Saved>,
    doc: &Document,
    table: SavedTable,
    id: u32,
    anchor: Anchor,
) -> Result<(), OpError> {
    match saved {
        Some(saved) => saved.keep(doc, table, id, anchor),
        None => Ok(()),
    }
}
