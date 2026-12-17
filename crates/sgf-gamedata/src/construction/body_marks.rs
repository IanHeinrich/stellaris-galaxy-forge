//! What each megastructure type's build leaves on the body it stands at, for the ops that take
//! a row off a body or move one: the planet flags an add writes, each flag a stage of its build
//! chain sets on the body when it completes, and the Arc Furnace's model when a stage hides the
//! body under it.

use sgf_core::ops::{BodyMarks, MegastructureMarks, MegastructurePlace, Op};
use sgf_core::session::Session;

use crate::GameData;
use crate::registries::megastructures::MegastructureDef;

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
/// the moved or deleted row's type and those of the rows on its body and its new body. Any other
/// op, and every op without game data, passes through.
pub fn with_body_marks(gd: Option<&GameData>, session: &Session, op: Op) -> Op {
    let Some(gd) = gd else {
        return op;
    };
    let around = |id: u32, onto: Option<u32>| {
        let kinds = session
            .save("reading the megastructures on a body")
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

/// What a row of type `def` leaves on its body.
pub fn marks(gd: &GameData, def: &MegastructureDef) -> MegastructureMarks {
    let chain = gd.megastructures.chain(&def.key);
    let mut flags = body_flags(def);
    for flag in chain.iter().flat_map(|stage| &stage.completes.body_flags) {
        if !flags.contains(flag) {
            flags.push(flag.clone());
        }
    }
    MegastructureMarks {
        flags,
        furnace_model: chain.iter().any(|stage| stage.completes.furnace_model),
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
    flags
}
