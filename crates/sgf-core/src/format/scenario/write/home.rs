//! What makes the game treat a plain scenario's system as an empire's home: the statements
//! of its `effect` block that [`HOME_SYSTEM_EFFECT`] lists.

use super::flags::rewrite_statements;
use crate::format::scenario::{HOME_SYSTEM_EFFECT, is_home_system_statement};
use crate::message::Message;
use crate::ops::rules::named;
use crate::ops::{Edit, Op, OpError, Plan, Planned};
use crate::session::Session;

/// Whether the game treats a system as an empire's home, which the plain profile writes on a seat
/// it gives one of the game's ordinary systems: `home` writes the `empire_home_system` star flag
/// and a guarded `if` that generates the starting deposits and sizes the capital at the end of the
/// system's `effect` block, and `false` takes out only those, with an earlier `if` behind the same
/// guard, leaving the block's other statements as they are.
pub(super) fn set_home_system(
    plan: &mut Plan,
    s: &Session,
    id: u32,
    home: bool,
) -> Result<Planned, OpError> {
    let system = s.graph.systems.get(&id).ok_or(OpError::UnknownSystem(id))?;
    let name = named(&s.graph, id);
    if system.home_system == home {
        let unchanged = match home {
            true => Message::new("errors.unchanged.home_system"),
            false => Message::new("errors.unchanged.not_home_system"),
        };
        return Err(OpError::unchanged(unchanged.arg("system", name)));
    }
    write_home_system(plan.edit(&s.doc, id)?, home)?;
    let description = match home {
        true => Message::new("ops.marked_home_system"),
        false => Message::new("ops.unmarked_home_system"),
    }
    .arg("system", &name);
    Ok(Planned {
        description,
        inverse: Op::SetHomeSystem {
            system: id,
            home: !home,
        },
    })
}

/// Write every statement of [`HOME_SYSTEM_EFFECT`] at the end of the system's `effect`
/// block, or take them out, leaving the block's other statements as they are. A copy of
/// one already standing, or an earlier form of it, is taken out first, so the block never
/// holds two.
fn write_home_system(edit: &mut Edit, home: bool) -> Result<(), OpError> {
    let statements: Vec<String> = match home {
        true => HOME_SYSTEM_EFFECT.map(str::to_owned).to_vec(),
        false => Vec::new(),
    };
    rewrite_statements(edit, is_home_system_statement, &statements)
}
