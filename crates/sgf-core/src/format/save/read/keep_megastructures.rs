//! The megastructures standing in a system as the copy of it adds them again.

use crate::as_u32;
use crate::cst::Node;
use crate::emit::coord;
use crate::entity::facts::megastructure;
use crate::format::save::added::row;
use crate::format::save::planet_entity;
use crate::format::save::read::body_specs::body_name;
use crate::format::save::read::keep_system::writable;
use crate::format::save::read::megastructures::{BODY_FLAGS, HAS_ORBITAL};
use crate::format::save::spec_checks::check_structure;
use crate::format::save::system_spec::{SpecBody, SpecMegastructure, SpecMegastructurePlace};
use crate::keys;
use crate::ops::rules::modifiers::check_timed;
use crate::ops::{
    BodyMarks, BuiltName, MegastructureMarks, NamedAfter, NewBypass, OpError, RowName,
    TimedModifier,
};
use crate::projections::name::NameTemplate;
use crate::projections::read;
use crate::saved_system::{MAX_MEGASTRUCTURES, MAX_MODIFIERS};
use crate::session::Session;
use crate::validate::links::Table;
use crate::views::details::MegastructureSummary;

/// What a copy has of a system's megastructures.
#[derive(Default)]
pub(crate) struct Structures {
    pub(crate) kept: Vec<SpecMegastructure>,
    /// The star flags the kept ones left on the system.
    pub(crate) flags: Vec<String>,
    /// How many are left behind.
    pub(crate) left: u32,
}

/// Those of `rows`, the megastructures of the system whose entry is `node`, that `carried` holds
/// the type of, without an upgrade in progress. `place` gives where the copy has a body of the
/// save, and the body's point. Left behind are one with a name [`row_name`] can't tell, one on a
/// body the copy lacks, as it does one a megastructure made, one that stands for another bypass
/// than an add writes or for a second of a type, and what no file may hold.
pub(crate) fn structures(
    s: &Session,
    (node, src): (&Node, &[u8]),
    rows: &[MegastructureSummary],
    carried: &BodyMarks,
    place: impl Fn(u32) -> Option<(SpecBody, (f64, f64))>,
) -> Result<Structures, OpError> {
    let mut timed = timed_modifiers(node, src);
    let system = read::name(node, src);
    let mut found = Structures::default();
    for summary in rows {
        let read = match carried.of(&summary.kind) {
            Some(marks) => spec_of(s, summary, marks, &system, &place)?.map(|spec| (spec, marks)),
            _ => None,
        };
        let fits = |spec: &SpecMegastructure| {
            let kind = |row: &SpecMegastructure| row.bypass.as_ref().map(|b| b.kind.clone());
            let second = |held| kind(held).is_some() && kind(held) == kind(spec);
            found.kept.len() < MAX_MEGASTRUCTURES
                && check_structure(spec).is_ok()
                && !found.kept.iter().any(second)
        };
        let Some((mut spec, marks)) = read.filter(|(spec, _)| fits(spec)) else {
            found.left += 1;
            continue;
        };
        (spec.system_modifiers, timed) = timed
            .into_iter()
            .partition(|item| marks.modifiers.contains(&item.modifier));
        found.flags.extend(marks.system_flags.iter().cloned());
        found.kept.push(spec);
    }
    Ok(found)
}

/// The timed modifiers of a system that an add can write as its construction's, each once.
fn timed_modifiers(node: &Node, src: &[u8]) -> Vec<TimedModifier> {
    let mut timed: Vec<TimedModifier> = Vec::new();
    for item in read::timed_items(node, src) {
        let days = read::scalar(item, keys::DAYS, src).and_then(|days| days.parse::<i32>().ok());
        let new = TimedModifier {
            modifier: read::text(item, keys::MODIFIER, src),
            days: days.and_then(|days| u32::try_from(days).ok()),
        };
        if days.is_some()
            && item.find(keys::MULTIPLIER, src).is_none()
            && check_timed(&new).is_ok()
            && !timed.iter().any(|held| held.modifier == new.modifier)
        {
            timed.push(new);
        }
    }
    timed.truncate(MAX_MODIFIERS);
    timed
}

/// The row of `summary` in the system named `system`, whose type leaves `marks`; `None` when it is
/// left behind.
fn spec_of(
    s: &Session,
    summary: &MegastructureSummary,
    marks: &MegastructureMarks,
    system: &NameTemplate,
    place: impl Fn(u32) -> Option<(SpecBody, (f64, f64))>,
) -> Result<Option<SpecMegastructure>, OpError> {
    let held = row(&s.doc, Table::Megastructure, summary.id)?;
    let (Some(held), Some((x, y))) = (held, summary.at) else {
        return Ok(None);
    };
    let name = match held.node.find(keys::NAME, held.src) {
        None => None,
        Some(_) => {
            let body = summary
                .planet
                .and_then(|id| planet_entity(&s.doc, id).ok())
                .map(|(node, src)| read::name(&node, src));
            let orbital = marks.flags.iter().any(|flag| flag == HAS_ORBITAL);
            let name = read::name(&held.node, held.src);
            let Some(name) = row_name(name, body.as_ref(), system, orbital) else {
                return Ok(None);
            };
            Some(name)
        }
    };
    let bypass = match megastructure::read(&held.node, held.src).bypass {
        None => None,
        Some(id) => {
            let Some(bypass) = row(&s.doc, Table::Bypass, id)? else {
                return Ok(None);
            };
            Some(NewBypass {
                kind: read::text(&bypass.node, keys::TYPE, bypass.src),
                active: read::scalar(&bypass.node, keys::ACTIVE, bypass.src) == Some("yes"),
            })
        }
    };
    let at = match summary.planet {
        None => SpecMegastructurePlace::Free { x, y },
        Some(id) => {
            let Some((body, point)) = place(id) else {
                return Ok(None);
            };
            let (node, src) = planet_entity(&s.doc, id)?;
            let left = |flag: &&str| {
                marks.flags.iter().any(|set| set == flag) && read::has_flag(&node, src, flag)
            };
            let flags = BODY_FLAGS.into_iter().filter(left);
            let body_flags = flags.map(str::to_owned).collect();
            match (coord(point.0), coord(point.1)) == (coord(x), coord(y)) {
                true => SpecMegastructurePlace::Body {
                    body,
                    body_flags,
                    star_only: false,
                },
                false => SpecMegastructurePlace::Beside {
                    body,
                    x,
                    y,
                    body_flags,
                },
            }
        }
    };
    Ok(Some(SpecMegastructure {
        kind: summary.kind.clone(),
        name,
        at,
        culture: summary.culture.clone(),
        bypass,
        system_modifiers: Vec::new(),
    }))
}

/// How the add writes `name` again: as it is when it has no variables, else as [`built_name`] tells.
fn row_name(
    name: NameTemplate,
    body: Option<&NameTemplate>,
    system: &NameTemplate,
    orbital: bool,
) -> Option<RowName> {
    match name.variables.is_empty() {
        true => body_name(name).and_then(writable).map(RowName::Own),
        false => built_name(name, body, system, orbital).map(RowName::Built),
    }
}

/// How the add builds `name` again, that of a row on the body named `body` in the system named
/// `system`: a key with one variable, which holds the name of either. An `orbital` that has
/// neither's was named after its body before that was given another. `None` for any other name.
fn built_name(
    name: NameTemplate,
    body: Option<&NameTemplate>,
    system: &NameTemplate,
    orbital: bool,
) -> Option<BuiltName> {
    let [variable] = &name.variables[..] else {
        return None;
    };
    let holds = |other: &NameTemplate| reads_alike(&variable.value, other);
    let after = if body.is_some_and(holds) {
        NamedAfter::Body
    } else if holds(system) {
        NamedAfter::System
    } else if orbital && body.is_some() {
        NamedAfter::Body
    } else {
        return None;
    };
    Some(BuiltName {
        variable: variable.name.clone(),
        key: name.key,
        after,
    })
}

/// Whether two names read the same: the game leaves out the `literal=yes` of a numeral in some of
/// the names it copies.
fn reads_alike(a: &NameTemplate, b: &NameTemplate) -> bool {
    a.key == b.key
        && a.variables.len() == b.variables.len()
        && (a.variables.iter().zip(&b.variables))
            .all(|(a, b)| a.name == b.name && reads_alike(&a.value, &b.value))
}

/// How many timed modifiers the system whose entry is `node` has that neither `gone` nor a kept
/// megastructure of `structures` takes.
pub(crate) fn modifiers_left(
    node: &Node,
    src: &[u8],
    gone: &[String],
    structures: &Structures,
) -> u32 {
    let kept = structures.kept.iter().flat_map(|row| &row.system_modifiers);
    let kept: Vec<&str> = kept.map(|timed| timed.modifier.as_str()).collect();
    let left = read::timed_items(node, src).filter(|item| {
        let modifier = read::text(item, keys::MODIFIER, src);
        !gone.contains(&modifier) && !kept.contains(&modifier.as_str())
    });
    as_u32(left.count())
}
