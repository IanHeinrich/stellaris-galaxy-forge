//! The flags of an added precursor whose names end in the id of its planet or its system. They
//! go with what they are named for, off whatever holds them, and follow a system to a lower id.

use std::collections::BTreeMap;

use crate::format::save::marks::{NamedFlag, Namesake};
use crate::format::save::read::flags::stands;
use crate::format::save::write::flags::{drop_flags, holder_edit, rename_flag};
use crate::format::save::write::table_rows::Gone;
use crate::ops::{FlagHolder, OpError, Plan};
use crate::session::Session;

/// Take the flags named for one of `going`, added planets and systems, off what holds them,
/// but for what `gone` takes whole.
pub(crate) fn forget(
    plan: &mut Plan,
    s: &Session,
    going: &[Namesake],
    gone: Gone,
) -> Result<(), OpError> {
    let flags = std::mem::take(&mut plan.marks(&s.doc).flags);
    let whole = |holder: FlagHolder| match holder {
        FlagHolder::Body { body } => gone.planets.contains(&body),
        FlagHolder::System { system } => gone.systems.contains(&system),
        FlagHolder::Galaxy | FlagHolder::Country { .. } => false,
    };
    let (named, kept): (Vec<_>, Vec<_>) = (flags.into_iter())
        .filter(|flag| !whole(flag.holder))
        .partition(|flag| going.contains(&flag.named));
    plan.marks(&s.doc).flags = kept;
    for NamedFlag { holder, name, .. } in named {
        if stands(s, holder)? {
            drop_flags(holder_edit(plan, s, holder)?, |flag| flag == name)?;
        }
    }
    Ok(())
}

/// Name the flags named for a system of `renumber` for its new id, and have those one holds go
/// with it.
pub(crate) fn renumber(
    plan: &mut Plan,
    s: &Session,
    renumber: &BTreeMap<u32, u32>,
) -> Result<(), OpError> {
    let mut flags = plan.marks(&s.doc).flags.clone();
    for flag in &mut flags {
        if let Namesake::System(old) = flag.named
            && let Some(&new) = renumber.get(&old)
            && let Some(prefix) = flag.name.strip_suffix(&old.to_string())
        {
            let name = format!("{prefix}{new}");
            if stands(s, flag.holder)? {
                rename_flag(holder_edit(plan, s, flag.holder)?, &flag.name, &name)?;
            }
            flag.name = name;
            flag.named = Namesake::System(new);
        }
        if let FlagHolder::System { system } = &mut flag.holder
            && let Some(&new) = renumber.get(system)
        {
            *system = new;
        }
    }
    plan.marks(&s.doc).flags = flags;
    Ok(())
}
