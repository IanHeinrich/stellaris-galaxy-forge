//! `SetMegastructureType`, which inverts to itself: a `megastructures` row given another type of
//! its linked build chains in place, as the game upgrades one, with what the old type's build
//! left taken off and what the new type's leaves written.

use crate::cst::Node;
use crate::format::save::write::construction::{
    check, take_back, unheld, write_modifiers, write_rest,
};
use crate::format::save::write::flags::{add_flags, drop_flags, holder_edit, today};
use crate::format::save::write::megastructure_links::{
    self, leaves, typed_rows_on, typed_rows_where,
};
use crate::format::save::write::place::{self, Place};
use crate::keys;
use crate::ops::rules::{Form, check_text, named};
use crate::ops::{
    BodyMarks, Edit, FlagHolder, MegastructureEdit, MegastructureLeaves, MegastructureMarks,
    ModifierHost, Op, OpError, Plan, Planned, SavedTable, Subject,
};
use crate::session::Session;

pub(crate) fn plan_set_type(
    plan: &mut Plan,
    s: &Session,
    id: u32,
    kind: &str,
    kinds: &[String],
    marks: &BodyMarks,
    (from, to): (&MegastructureLeaves, &MegastructureLeaves),
) -> Result<Planned, OpError> {
    let doc = &s.doc;
    let tied = megastructure_links::read(doc, id)?.ok_or(OpError::UnknownEntity {
        table: SavedTable::Megastructure,
        id,
    })?;
    check_text("a megastructure type", kind, Form::Bare)?;
    if tied.kind == kind {
        return Err(OpError::unchanged(
            format!("megastructure {id}"),
            format!("is already {kind}"),
        ));
    }
    if s.ring_world_types().is_ring_row(&tied.kind) {
        return Err(refused(
            id,
            "it is part of a ring world, whose sections change together".to_owned(),
        ));
    }
    let system = tied
        .system
        .ok_or_else(|| refused(id, "it isn't in any system".to_owned()))?;
    if !kinds.is_empty() && !kinds.contains(&tied.kind) {
        return Err(refused(
            id,
            format!(
                "the game data doesn't define {}, so Galaxy Forge can't tell which types it can become",
                tied.kind
            ),
        ));
    }
    if kinds.is_empty() {
        return Err(refused(
            id,
            "without the game data Galaxy Forge can't tell which types it can become".to_owned(),
        ));
    }
    if !kinds.iter().any(|linked| linked == kind) {
        return Err(refused(
            id,
            format!(
                "{kind} isn't a stage of {}'s build chain or of one linked to it",
                tied.kind
            ),
        ));
    }
    for leaves in [from, to] {
        for flag in leaves
            .body_flags
            .iter()
            .chain(&leaves.system_flags)
            .chain(&leaves.country_flags)
        {
            check_text("a flag", flag, Form::Bare)?;
        }
        check(s, kind, system, tied.owner, &leaves.construction)?;
    }

    plan.stale(Subject::System(system));
    let edit = plan.edit_record(doc, tied.anchor)?;
    edit.set_scalar(&[keys::TYPE], format!("\"{kind}\""))?;
    if let Some(upgrade) = edit
        .entity()?
        .find(keys::UPGRADE, &edit.buf)
        .map(Node::span)
    {
        edit.bytes().remove_statement(upgrade);
    }

    let date = today(doc)?;
    let mut wrote = MegastructureLeaves::default();
    let mut took = MegastructureLeaves::default();
    let besides = |rows: Vec<(u32, String)>| -> Vec<String> {
        rows.into_iter()
            .filter(|(row, _)| *row != id)
            .map(|(_, kind)| kind)
            .collect()
    };
    let on_body = match tied.planet {
        Some(body) => besides(typed_rows_on(doc, body)?),
        None => Vec::new(),
    };
    let in_system = besides(typed_rows_where(doc, |origin, _| origin == Some(system))?);
    let owned = match tied.owner {
        Some(owner) => besides(typed_rows_where(doc, |_, held| held == Some(owner))?),
        None => Vec::new(),
    };
    // A mark stays while another row's type leaves it, or is one the install doesn't define.
    let kept = |rows: &[String], left: &dyn Fn(&MegastructureMarks) -> bool| {
        rows.iter().any(|other| marks.of(other).is_none_or(left))
    };
    if let Some(body) = tied.planet {
        let going: Vec<String> = from
            .body_flags
            .iter()
            .filter(|flag| {
                on_body
                    .iter()
                    .all(|other| leaves(marks, other, flag) == Some(false))
            })
            .cloned()
            .collect();
        let edit = holder_edit(plan, s, FlagHolder::Body { body })?;
        (took.body_flags, wrote.body_flags) =
            swap_flags(edit, (&going, &to.body_flags), &date, &place::planet::FLAGS)?;
    }
    let going: Vec<String> = from
        .system_flags
        .iter()
        .filter(|flag| !kept(&in_system, &|own| own.system_flags.contains(flag)))
        .cloned()
        .collect();
    let edit = holder_edit(plan, s, FlagHolder::System { system })?;
    (took.system_flags, wrote.system_flags) = swap_flags(
        edit,
        (&going, &to.system_flags),
        &date,
        &place::system::FLAGS,
    )?;
    if let Some(country) = tied.owner {
        let going: Vec<String> = from
            .country_flags
            .iter()
            .filter(|flag| !kept(&owned, &|own| own.country_flags.contains(flag)))
            .cloned()
            .collect();
        let edit = holder_edit(plan, s, FlagHolder::Country { country })?;
        (took.country_flags, wrote.country_flags) = swap_flags(
            edit,
            (&going, &to.country_flags),
            &date,
            &place::country::FLAGS,
        )?;
    }

    let mut taking = from.construction.clone();
    taking.modifiers.retain(|item| {
        let sharing = match item.on {
            ModifierHost::Body { body } if Some(body) == tied.planet => &on_body,
            ModifierHost::Body { .. } => return true,
            ModifierHost::System => &in_system,
        };
        !kept(sharing, &|own| own.modifiers.contains(&item.timed.modifier))
    });
    took.construction = take_back(plan, s, system, tied.owner, &taking)?;
    let mut adding = unheld(plan, s, system, &to.construction)?;
    adding.deposits.clear();
    if tied.owner.is_none() {
        adding.variables.clear();
    }
    write_modifiers(plan, s, kind, system, &adding)?;
    write_rest(plan, s, system, tied.owner, &adding)?;
    wrote.construction = adding;

    Ok(Planned {
        description: format!(
            "Changed megastructure #{id} ({}) in {} to {kind}",
            tied.kind,
            named(&s.graph, system)
        ),
        inverse: Op::SetMegastructureType {
            megastructure: id,
            kind: tied.kind,
            kinds: kinds.to_vec(),
            marks: marks.clone(),
            from: wrote,
            to: took,
        },
    })
}

fn refused(megastructure: u32, reason: String) -> OpError {
    OpError::MegastructureKept {
        megastructure,
        edit: MegastructureEdit::SetType,
        reason,
    }
}

/// Take each flag of `going` that `coming` does not hold off the entity `edit` holds, and give
/// it each flag of `coming` it lacks, dated `date`, writing its `flags` block where `place` says
/// when it has none. Returns the flags taken and the flags given.
fn swap_flags(
    edit: &mut Edit,
    (going, coming): (&[String], &[String]),
    date: &str,
    place: &Place,
) -> Result<(Vec<String>, Vec<String>), OpError> {
    let held: Vec<String> = edit
        .entity()?
        .find(keys::FLAGS, &edit.buf)
        .map(|block| {
            block
                .children()
                .iter()
                .filter_map(|flag| flag.key_str(&edit.buf).map(str::to_owned))
                .collect()
        })
        .unwrap_or_default();
    let mut taken: Vec<String> = Vec::new();
    for flag in going {
        if held.contains(flag) && !coming.contains(flag) && !taken.contains(flag) {
            taken.push(flag.clone());
        }
    }
    let mut given: Vec<String> = Vec::new();
    for flag in coming {
        if !held.contains(flag) && !given.contains(flag) {
            given.push(flag.clone());
        }
    }
    drop_flags(edit, |flag| taken.iter().any(|gone| gone == flag))?;
    let dated: Vec<(&str, String)> = given
        .iter()
        .map(|flag| (flag.as_str(), date.to_owned()))
        .collect();
    if !dated.is_empty() {
        add_flags(edit, &dated, place)?;
    }
    Ok((taken, given))
}
