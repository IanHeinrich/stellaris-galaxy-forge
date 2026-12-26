//! The judge of a condition where the run stands.

use super::effects::Walk;
use super::run::{Scope, State};
use crate::condition::{Condition, Subject};

/// What the run walk has done so far, as a condition where it stands judges it.
pub(super) struct Judge<'a, 'g, 'w, 's> {
    pub(super) st: &'a State<'g>,
    pub(super) walk: Walk<'w, 's>,
}

impl Subject for Judge<'_, '_, '_, '_> {
    fn leaf(&self, leaf: &Condition) -> Option<bool> {
        let st = self.st;
        let this = self.walk.this();
        match leaf {
            Condition::Star(want) => match this {
                Scope::Host => Some(st.on_star == *want),
                Scope::Planet(_) => Some(!want),
                _ => None,
            },
            Condition::StarFlag(flag) => {
                if st.held_flags.contains(flag) {
                    return Some(true);
                }
                st.written_flags
                    .contains(flag)
                    .then(|| st.system_flags.contains(flag))
            }
            Condition::MegastructureType(kind) => match this {
                Scope::Row(row) => Some(st.rows[row].laid.kind == *kind),
                _ => None,
            },
            Condition::GraphicalCulture(culture) if this == Scope::Owner => {
                Some(st.culture.as_deref()? == culture)
            }
            Condition::CheckVariable { which, cmp, value } if this == Scope::System => {
                let held = (*st.variables.get(which)?)?;
                Some(cmp.holds(held, *value))
            }
            Condition::Scoped(key, inner) => {
                let at = self.walk.within(self.walk.scope_of(st, key)?);
                inner.evaluate(&Judge {
                    st,
                    walk: self.walk.on(&at),
                })
            }
            _ => None,
        }
    }
}
