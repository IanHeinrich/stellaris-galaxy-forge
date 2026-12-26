//! What a nebula leaves on a member system besides its member line, written the way the
//! game's start event `game_start.50` writes it: the permanent `nebula_cloaking` modifier
//! (First Contact only), and one ambient object, its cloud, whose type suits the star.
//! Turbulent members carry `turbulent_nebula` and a `turbulent_nebula_*` cloud instead.
//! The cloud draws the member's system view; the modifiers give only the numbers.
//!
//! Nothing re-runs that event, so every op that takes a system into its first nebula or
//! out of its last one writes this here, and a system moving straight from one cloud to
//! another keeps what it has. A new cloud takes the ambient table's slot past the highest,
//! with `last_created_ambient_object` raised to it; a leaving one becomes the tombstone
//! `<id>=none`, or gives back the slot an op appended. Only the last nebula cloud a system
//! lists is its own: one an initializer or an event placed, flagged or not of the table's
//! types, is left alone.

use crate::archive;
use crate::cst::Node;
use crate::document::Document;
use crate::emit::system::{AmbientEntry, ambient_entry, ambient_list};
use crate::emit::{coord, inline, quoted};
use crate::format::save::alloc::{self, SlotTable};
use crate::format::save::galaxy::systems::{
    NEBULA_CLOAKING as CLOAKING, TURBULENT_NEBULA, timed_modifiers as modifiers_of,
};
use crate::format::save::write::game_tables::{
    CLASS_A, FIRST_CONTACT, HOME_SYSTEM, OCEAN_PARADISE, TURBULENT_KINDS, beside, calm_kinds,
    calm_of, is_cloud_kind, turbulent_of,
};
use crate::format::save::write::place;
use crate::format::save::write::shared::write_slot;
use crate::format::save::write::timed_modifiers::{self, End, ItemEdit};
use crate::format::save::{entity, entity_at, planet_statement, system_statement};
use crate::keys;
use crate::ops::relies::unread_row;
use crate::ops::{Edit, Emitted, OpError, Plan, Subject};
use crate::overlay::Anchor;
use crate::projections::galaxy::GalaxyGraph;
use crate::projections::read;
use crate::span::Span;
use crate::validate::links::Table;

/// A star body's position in its system and its size.
pub(crate) type Star = ((f64, f64), f64);

/// A system's own nebula cloud.
struct Cloud {
    id: u32,
    kind: String,
    /// Where its table entry stands.
    at: Anchor,
}

/// One system's footprint as its bytes hold it now, with what writing one needs.
pub(crate) struct Standing {
    pub id: u32,
    cloud: Option<Cloud>,
    /// It carries `nebula_cloaking`.
    cloaking: bool,
    /// It carries `turbulent_nebula`.
    turbulent: bool,
    class: String,
    pub home: bool,
    ocean_paradise: bool,
    /// The star body's position in the system and its size.
    star: Option<Star>,
}

impl Standing {
    /// The system's cloud and where its table entry stands.
    pub fn cloud(&self) -> Option<(u32, Anchor)> {
        self.cloud.as_ref().map(|cloud| (cloud.id, cloud.at))
    }

    /// Whether it carries something a nebula gave it.
    pub fn is_dressed(&self) -> bool {
        self.cloaking || self.turbulent || self.cloud.is_some()
    }

    /// What a nebula a system joins gives it: the cloud `game_start.50` places for its
    /// star before any roll, or none for a star class the event does not dress.
    fn fresh_kind(&self) -> Option<&'static str> {
        let kinds = calm_kinds(&self.class)?;
        if self.ocean_paradise && CLASS_A.contains(&self.class.as_str()) {
            return Some("rare_nebula_1");
        }
        kinds.first().copied()
    }
}

/// Whether system `id` carries `nebula_cloaking`.
fn cloaked(doc: &Document, id: u32) -> bool {
    let entity = system_statement(doc, id).and_then(|at| entity_at(doc, at).ok().flatten());
    entity.is_some_and(|(node, src)| modifiers_of(&node, src).any(|m| m == CLOAKING))
}

/// The writer one plan's footprint edits go through: the ambient table as the plan leaves
/// it, which [`Footprints::finish`] settles once every system is written.
pub(crate) struct Footprints<'d> {
    doc: &'d Document,
    graph: &'d GalaxyGraph,
    first_contact: bool,
    table: Option<SlotTable>,
}

impl<'d> Footprints<'d> {
    /// For a save [`crate::format::save::check_version`] passes: an older one writes its
    /// ambient objects in another shape, so its nebula ops keep to the member lines.
    /// Whether the save has First Contact comes from its `required_dlcs`, or, when `meta`
    /// cannot be read, from whether any nebula member carries `nebula_cloaking`.
    pub fn new(doc: &'d Document, graph: &'d GalaxyGraph) -> Self {
        let first_contact = match archive::parse_meta(doc.meta()) {
            Ok(meta) => meta.required_dlcs.iter().any(|dlc| dlc == FIRST_CONTACT),
            Err(_) => graph
                .nebulae
                .iter()
                .flat_map(|nebula| &nebula.systems)
                .any(|&id| cloaked(doc, id)),
        };
        Self {
            doc,
            graph,
            first_contact,
            table: None,
        }
    }

    fn table(&mut self) -> Result<&mut SlotTable, OpError> {
        if self.table.is_none() {
            self.table = Some(SlotTable::ambient_objects(self.doc)?);
        }
        Ok(self.table.as_mut().expect("just filled"))
    }

    /// Ambient object `id`'s slot and whether it holds a live entry; `None` when the
    /// table has no slot of that id.
    fn locate(&mut self, id: u32) -> Result<Option<(Anchor, bool)>, OpError> {
        let at = self.table()?.end.at();
        if let Some(entry) = alloc::appended(self.doc, at)
            .into_iter()
            .find(|e| e.id == id)
        {
            return Ok(Some((entry.anchor, !entry.dead)));
        }
        let Some(entity) = self.doc.index().entity(keys::AMBIENT_OBJECT, u64::from(id)) else {
            return Ok(None);
        };
        let anchor = Anchor::Original(entity.stmt);
        let dead = alloc::tombstone_of(self.doc.current(anchor)?).is_some();
        Ok(Some((anchor, !dead)))
    }

    /// System `id`'s footprint as the document now holds it.
    pub fn read(&mut self, id: u32) -> Result<Standing, OpError> {
        let anchor = system_statement(self.doc, id).ok_or(OpError::UnknownSystem(id))?;
        let (node, src) = entity(self.doc, Subject::System(id), anchor)?;
        let node = &node;
        let mut cloud = None;
        for listed in read::ids(node, keys::AMBIENT_OBJECT, src).into_iter().rev() {
            if let Some((at, kind)) = self.cloud_entry(listed)? {
                cloud = Some(Cloud {
                    id: listed,
                    kind,
                    at,
                });
                break;
            }
        }
        let modifiers: Vec<&str> = modifiers_of(node, src).collect();
        let flags: Vec<&str> = read::flags(node, src).collect();
        let star = match node.find(keys::PLANET, src).and_then(|p| p.scalar_str(src)) {
            Some(planet) => planet
                .parse()
                .ok()
                .map(|p| self.star(p))
                .transpose()?
                .flatten(),
            None => None,
        };
        Ok(Standing {
            id,
            cloud,
            cloaking: modifiers.contains(&CLOAKING),
            turbulent: modifiers.contains(&TURBULENT_NEBULA),
            class: read::text(node, keys::STAR_CLASS, src),
            home: flags.contains(&HOME_SYSTEM),
            ocean_paradise: flags.contains(&OCEAN_PARADISE),
            star,
        })
    }

    /// The slot and type of ambient object `id` when it is a nebula cloud no event flagged.
    fn cloud_entry(&mut self, id: u32) -> Result<Option<(Anchor, String)>, OpError> {
        let Some((at, true)) = self.locate(id)? else {
            return Ok(None);
        };
        let held = entity_at(self.doc, at)
            .map_err(|_| unread_row(self.doc, self.graph, Table::AmbientObject, id))?;
        let Some((node, src)) = held else {
            return Ok(None);
        };
        let kind = read::text(&node, keys::DATA, src);
        let own = is_cloud_kind(&kind) && node.find(keys::FLAGS, src).is_none();
        Ok(own.then_some((at, kind)))
    }

    /// Planet `id`'s position and size, the star body a cloud is placed beside.
    fn star(&self, id: u32) -> Result<Option<Star>, OpError> {
        let Some(anchor) = planet_statement(self.doc, id)? else {
            return Ok(None);
        };
        let held = entity_at(self.doc, anchor)
            .map_err(|_| unread_row(self.doc, self.graph, Table::Planet, id))?;
        let Some((node, src)) = held else {
            return Ok(None);
        };
        let size = read::scalar(&node, keys::PLANET_SIZE, src).and_then(|s| s.parse().ok());
        Ok(read::coordinate(&node, src).ok().zip(size))
    }

    /// Give system `id` what a nebula it joins gives it: the cloaking modifier with First
    /// Contact, and a calm cloud of the first type its star class takes unless it lists
    /// one of its own already. Whatever it carried before stays.
    pub fn join(&mut self, plan: &mut Plan, id: u32) -> Result<(), OpError> {
        let now = self.read(id)?;
        set_modifiers(
            plan.edit(self.doc, id)?,
            now.cloaking || self.first_contact,
            now.turbulent,
        )?;
        if let (None, Some(kind), Some(star)) = (&now.cloud, now.fresh_kind(), now.star) {
            let cloud = self.place(plan, id, kind, star)?;
            relist(plan.edit(self.doc, id)?, None, Some(cloud))?;
        }
        Ok(())
    }

    /// Take from system `id` what a nebula gave it.
    pub fn leave(&mut self, plan: &mut Plan, id: u32) -> Result<(), OpError> {
        let standing = self.read(id)?;
        set_modifiers(plan.edit(self.doc, id)?, false, false)?;
        if let Some((cloud, at)) = standing.cloud() {
            self.release(plan, cloud, at)?;
            relist(plan.edit(self.doc, id)?, Some(cloud), None)?;
        }
        Ok(())
    }

    /// Make the member turbulent or calm, its cloud's type to match. Whether that changed it.
    pub fn set_turbulent(
        &mut self,
        plan: &mut Plan,
        standing: &Standing,
        turbulent: bool,
    ) -> Result<bool, OpError> {
        let retyped = standing.cloud.as_ref().and_then(|cloud| {
            let is_turbulent = TURBULENT_KINDS.contains(&cloud.kind.as_str());
            let kind = match (turbulent, is_turbulent) {
                (true, false) => turbulent_of(&cloud.kind),
                (false, true) => calm_of(&cloud.kind, &standing.class),
                _ => return None,
            };
            (kind != cloud.kind).then_some((cloud.at, kind))
        });
        if turbulent == standing.turbulent && retyped.is_none() {
            return Ok(false);
        }
        let edit = plan.edit(self.doc, standing.id)?;
        set_modifiers(edit, standing.cloaking, turbulent)?;
        if let Some((at, kind)) = retyped {
            plan.edit_record(self.doc, at)?
                .set_scalar(&[keys::DATA], quoted(kind))?;
        }
        Ok(true)
    }

    /// Take cloud `id` at `at` out of the table: a tombstone in a slot the file held, the
    /// slot given back in one an op appended.
    pub fn release(&mut self, plan: &mut Plan, id: u32, at: Anchor) -> Result<(), OpError> {
        let doc = self.doc;
        self.table()?.free(plan, doc, Subject::Record(at), id, at)
    }

    /// Point cloud `id` at `at` at system `system`, which a removal renumbered to it.
    pub fn renumber(&mut self, plan: &mut Plan, at: Anchor, system: u32) -> Result<(), OpError> {
        let edit = plan.edit_record(self.doc, at)?;
        let origin = system.to_string();
        edit.set_scalar(&[keys::COORDINATE, keys::ORIGIN], origin.as_bytes())?;
        edit.set_scalar(
            &[keys::PROPERTIES, keys::COORDINATE, keys::ORIGIN],
            origin.into_bytes(),
        )
    }

    /// Move system `id`'s cloud beside a star at `star` of `size`, and, when the star class
    /// is no longer the one it had, give it the type `class` takes first.
    pub fn restar(
        &mut self,
        plan: &mut Plan,
        id: u32,
        (star, size): Star,
        class: &str,
    ) -> Result<(), OpError> {
        let standing = self.read(id)?;
        let Some(cloud) = &standing.cloud else {
            return Ok(());
        };
        let edit = plan.edit_record(self.doc, cloud.at)?;
        let (x, y) = beside(star, size);
        edit.set_scalar(&[keys::COORDINATE, keys::X], coord(star.0))?;
        edit.set_scalar(&[keys::COORDINATE, keys::Y], coord(star.1))?;
        edit.set_scalar(&[keys::PROPERTIES, keys::COORDINATE, keys::X], coord(x))?;
        edit.set_scalar(&[keys::PROPERTIES, keys::COORDINATE, keys::Y], coord(y))?;
        let Some(&calm) = calm_kinds(class).and_then(<[_]>::first) else {
            return Ok(());
        };
        let kind = match TURBULENT_KINDS.contains(&cloud.kind.as_str()) {
            true => turbulent_of(calm),
            false => calm,
        };
        if class != standing.class && kind != cloud.kind {
            edit.set_scalar(&[keys::DATA], quoted(kind))?;
        }
        Ok(())
    }

    /// Write a new cloud of type `kind` for system `system`, beside its star. Returns its id.
    fn place(
        &mut self,
        plan: &mut Plan,
        system: u32,
        kind: &str,
        (star, size): Star,
    ) -> Result<u32, OpError> {
        let doc = self.doc;
        let table = self.table()?;
        let slot = table.append();
        let entry = AmbientEntry {
            id: slot.id(),
            kind,
            system,
            star,
            at: beside(star, size),
        };
        write_slot(plan, doc, slot, table, Emitted::Record, |indent| {
            ambient_entry(indent, &entry)
        })?;
        Ok(entry.id)
    }

    /// Settle the table: each appended entry freed, and each tombstone an earlier removal
    /// left, is deleted from the end back until a live one stands, and every other freed
    /// entry becomes a tombstone; `last_created_ambient_object` then holds the larger of
    /// what the file held and the highest entry an op appended that stays.
    pub fn finish(self, plan: &mut Plan) -> Result<(), OpError> {
        let Some(table) = self.table.filter(SlotTable::touched) else {
            return Ok(());
        };
        let live = table.settle(plan, self.doc)?;
        let Ok(counter) = alloc::counter(self.doc, keys::LAST_CREATED_AMBIENT_OBJECT) else {
            return Ok(());
        };
        let loaded = counter.loaded(self.doc);
        let last = live.map_or(loaded, |live| live.max(loaded));
        if last == counter.last {
            return Ok(());
        }
        counter.set(plan, self.doc, last)
    }
}

/// Give the system's `timed_modifier` the two nebula modifiers `cloaking` and `turbulent`
/// ask for and no others of the two, in the order the game writes them: the block goes
/// after `index=` when it is new, and with the last item it held.
fn set_modifiers(edit: &mut Edit, cloaking: bool, turbulent: bool) -> Result<(), OpError> {
    let modifiers = [
        (CLOAKING, ItemEdit::permanent(cloaking, End::First)),
        (TURBULENT_NEBULA, ItemEdit::permanent(turbulent, End::Last)),
    ];
    timed_modifiers::set_items(edit, &place::system::TIMED_MODIFIER, &modifiers)?;
    Ok(())
}

/// Take `drop` out of the system's `ambient_object` list and put `add` last in it; the
/// list goes after the last `planet=` when it is new, and with its last id.
fn relist(edit: &mut Edit, drop: Option<u32>, add: Option<u32>) -> Result<(), OpError> {
    let entity = edit.entity()?;
    let list = entity.find(keys::AMBIENT_OBJECT, &edit.buf);
    let items: Vec<(Span, u32)> = list
        .map(|list| {
            list.children()
                .iter()
                .filter(|item| item.key.is_none())
                .filter_map(|item| Some((item.span(), item.scalar_str(&edit.buf)?.parse().ok()?)))
                .collect()
        })
        .unwrap_or_default();
    let ids: Vec<u32> = items
        .iter()
        .map(|&(_, id)| id)
        .filter(|&id| Some(id) != drop)
        .chain(add)
        .collect();
    let text: Vec<String> = ids.iter().map(u32::to_string).collect();
    match (list, items.first(), items.last()) {
        (Some(list), _, _) if ids.is_empty() => {
            let span = list.span();
            edit.bytes().remove_statement(span);
        }
        (Some(_), Some(&(first, _)), Some(&(last, _))) => {
            edit.replace_span(Span::new(first.start, last.end), text.join(" "));
        }
        (list, _, _) => {
            if ids.is_empty() {
                return Ok(());
            }
            let (at, indent) = match entity.find_all(keys::PLANET, &edit.buf).last() {
                Some(planet) => (
                    edit.line_end(planet.span().end),
                    edit.indent(planet.span().start),
                ),
                None => {
                    let class = entity
                        .find(keys::STAR_CLASS, &edit.buf)
                        .map(Node::span)
                        .ok_or_else(|| edit.parse_error(0, "the system has no star_class"))?;
                    (edit.line_start(class.start), edit.indent(class.start))
                }
            };
            let block = ambient_list(&indent, &ids);
            match list {
                Some(list) => {
                    let span = list.span();
                    edit.bytes()
                        .replace_statement(span, &inline(&indent, &block));
                }
                None => edit.insert(at, block),
            }
        }
    }
    Ok(())
}
