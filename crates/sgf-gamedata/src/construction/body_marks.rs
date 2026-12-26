//! What each megastructure type's build leaves on the body it stands at, for the ops that take
//! a row off a body, move one or change its type: the planet flags an add writes, each flag a
//! stage of its build chain sets on the body when it completes, and the Arc Furnace's model when
//! a stage hides the body under it. A type change also takes what the build leaves on the
//! system and the owner, and the types the row may become.

use std::collections::BTreeSet;

use sgf_core::ops::{BodyMarks, MegastructureLeaves, MegastructureMarks, MegastructurePlace, Op};
use sgf_core::session::{MegastructureStanding, Session};
use sgf_core::views::details::ConstructionSite;

use crate::GameData;
use crate::construction::Effect;
use crate::registries::megastructures::{MegastructureDef, ORBITAL_FLAG};

/// What each of `kinds` leaves on its body, for those the install defines.
pub fn body_marks<'k>(gd: &GameData, kinds: impl IntoIterator<Item = &'k str>) -> BodyMarks {
    BodyMarks(
        kinds
            .into_iter()
            .filter_map(|kind| Some((kind.to_owned(), marks(gd, gd.megastructures.get(kind)?))))
            .collect(),
    )
}

/// `op` with the marks of the megastructure types it meets read from `gd`, for a
/// [`Op::DeleteMegastructure`] or [`Op::MoveMegastructure`] of `session`'s save that names none:
/// the moved or deleted row's type and those of the rows on its body and its new body. A
/// [`Op::SetMegastructureType`] that names no types gets them, the marks of its old and new type
/// and of the rows on its body, and what each type leaves, as [`type_change`] fills them. Any
/// other op, and every op without game data, passes through.
pub(crate) fn with_body_marks(gd: Option<&GameData>, session: &Session, op: Op) -> Op {
    let Some(gd) = gd else {
        return op;
    };
    let around = |id: u32, onto: Option<u32>| {
        let kinds = session
            .save("errors.doing.read_body_megastructures")
            .map(|save| save.megastructure_types_around(id, onto))
            .unwrap_or_default();
        body_marks(gd, kinds.iter().map(String::as_str))
    };
    match op {
        Op::DeleteMegastructure {
            megastructure,
            dismantle,
            marks,
        } if marks.is_empty() => Op::DeleteMegastructure {
            megastructure,
            dismantle,
            marks: around(megastructure, None),
        },
        Op::MoveMegastructure {
            megastructure,
            at,
            marks,
        } if marks.is_empty() => Op::MoveMegastructure {
            megastructure,
            at,
            marks: around(
                megastructure,
                match at {
                    MegastructurePlace::Body { body } | MegastructurePlace::Beside { body, .. } => {
                        Some(body)
                    }
                    MegastructurePlace::Free { .. } => None,
                },
            ),
        },
        Op::SetMegastructureType {
            megastructure,
            kind,
            kinds,
            marks,
            from,
            to,
        } if kinds.is_empty() => {
            type_change(gd, session, megastructure, &kind).unwrap_or(Op::SetMegastructureType {
                megastructure,
                kind,
                kinds,
                marks,
                from,
                to,
            })
        }
        Op::Batch { description, ops } => Op::Batch {
            description,
            ops: ops
                .into_iter()
                .map(|op| with_body_marks(Some(gd), session, op))
                .collect(),
        },
        op => op,
    }
}

/// What a row of type `def` leaves on its body, and on its system and owner.
pub fn marks(gd: &GameData, def: &MegastructureDef) -> MegastructureMarks {
    let chain = gd.megastructures.chain(&def.key);
    let mut flags = body_flags(def);
    for flag in chain.iter().flat_map(|stage| &stage.completes.body_flags) {
        if !flags.contains(flag) {
            flags.push(flag.clone());
        }
    }
    let (system_flags, country_flags) = def.construction.flags_left(true);
    let mut modifiers: Vec<String> = Vec::new();
    for step in &def.construction.steps {
        match &step.effect {
            Effect::AddModifier { modifier, .. } if !modifiers.contains(modifier) => {
                modifiers.push(modifier.clone());
            }
            Effect::RemoveModifier(modifier) => modifiers.retain(|held| held != modifier),
            _ => {}
        }
    }
    MegastructureMarks {
        flags,
        furnace_model: chain.iter().any(|stage| stage.completes.furnace_model),
        system_flags,
        country_flags,
        modifiers,
    }
}

/// The planet flags an added row of type `def` writes on its body, in order.
pub(crate) fn body_flags(def: &MegastructureDef) -> Vec<String> {
    let mut flags = Vec::new();
    if def.sets_has_megastructure {
        flags.push("has_megastructure".to_owned());
    }
    if def.ruined_orbital_ring {
        flags.push("ruined_orbital_ring_planet".to_owned());
    }
    if def.completes.orbital() {
        flags.push(ORBITAL_FLAG.to_owned());
    }
    flags
}

/// The types save megastructure row `megastructure` may become: every stage of its type's build
/// chain and of each chain linked to it by `upgrade_from`, either way, but a ring world's, in the
/// order they are reached from its own type. Empty for a row the save does not hold or a type
/// the install does not define.
pub fn type_choices(gd: &GameData, session: &Session, megastructure: u32) -> Vec<String> {
    session
        .save("errors.doing.list_megastructure_types")
        .ok()
        .and_then(|save| save.megastructure_kind(megastructure))
        .map(|kind| linked_types(gd, &kind))
        .unwrap_or_default()
}

fn linked_types(gd: &GameData, kind: &str) -> Vec<String> {
    gd.megastructures
        .linked(kind)
        .into_iter()
        .filter(|def| !def.ring_world)
        .map(|def| def.key.clone())
        .collect()
}

/// The [`Op::SetMegastructureType`] that gives save row `megastructure` type `kind`, with the
/// types it may become, the marks of the types on its body and what its old and new type leave,
/// each replayed against its system as though the system held none of the modifiers either
/// type's chain adds or removes, nor the deposits it adds. `None` for a row the save does not hold. A row whose type the
/// install does not define gets only `kind` as the types, and a `kind` the install does not
/// define only the row's linked types, for the op to refuse.
pub fn type_change(gd: &GameData, session: &Session, megastructure: u32, kind: &str) -> Option<Op> {
    let save = session
        .save("errors.doing.change_megastructure_type")
        .ok()?;
    let standing = save.megastructure_standing(megastructure)?;
    let Some(old) = gd.megastructures.get(&standing.kind) else {
        return Some(Op::SetMegastructureType {
            megastructure,
            kind: kind.to_owned(),
            kinds: vec![kind.to_owned()],
            marks: BodyMarks::default(),
            from: MegastructureLeaves::default(),
            to: MegastructureLeaves::default(),
        });
    };
    let kinds = linked_types(gd, &standing.kind);
    let mut op = Op::SetMegastructureType {
        megastructure,
        kind: kind.to_owned(),
        kinds,
        marks: BodyMarks::default(),
        from: MegastructureLeaves::default(),
        to: MegastructureLeaves::default(),
    };
    let Some(new) = gd.megastructures.get(kind) else {
        return Some(op);
    };
    let site = save.construction_site(standing.system).ok()?;
    let site = bare(&site, &[old, new]);
    let mut around = save.megastructure_types_sharing(megastructure);
    around.push(kind.to_owned());
    if let Op::SetMegastructureType {
        marks, from, to, ..
    } = &mut op
    {
        *marks = body_marks(gd, around.iter().map(String::as_str));
        *from = leaves(gd, old, &site, &standing);
        *to = leaves(gd, new, &site, &standing);
    }
    Some(op)
}

/// What a row of type `def` standing as `standing` leaves beyond its row in `site`.
fn leaves(
    gd: &GameData,
    def: &MegastructureDef,
    site: &ConstructionSite,
    standing: &MegastructureStanding,
) -> MegastructureLeaves {
    let owned = standing.owner.is_some();
    let built = def.construction.replay(gd, site, standing.body, owned);
    let (system_flags, country_flags) = def.construction.flags_left(owned);
    MegastructureLeaves {
        body_flags: match standing.body {
            Some(_) => marks(gd, def).flags,
            None => Vec::new(),
        },
        system_flags,
        country_flags,
        construction: built.construction,
    }
}

/// `site` without the timed modifiers any of `defs`' chains adds or removes and the deposits
/// they add, so that a replay
/// gives what each chain leaves rather than what it would add to the system as it stands.
fn bare(site: &ConstructionSite, defs: &[&MegastructureDef]) -> ConstructionSite {
    let steps = || defs.iter().flat_map(|def| &def.construction.steps);
    let named: BTreeSet<&str> = steps()
        .filter_map(|step| match &step.effect {
            Effect::AddModifier { modifier, .. } | Effect::RemoveModifier(modifier) => {
                Some(modifier.as_str())
            }
            _ => None,
        })
        .collect();
    let given: BTreeSet<&str> = steps()
        .filter_map(|step| match &step.effect {
            Effect::AddDeposit(kind) => Some(kind.as_str()),
            _ => None,
        })
        .collect();
    let mut site = site.clone();
    site.modifiers.retain(|held| !named.contains(held.as_str()));
    for body in &mut site.bodies {
        body.modifiers.retain(|held| !named.contains(held.as_str()));
        body.deposits.retain(|held| !given.contains(held.as_str()));
    }
    site
}
