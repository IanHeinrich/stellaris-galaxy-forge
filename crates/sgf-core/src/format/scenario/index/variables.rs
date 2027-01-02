//! The `@name = value` scalars a scenario defines.

use super::VARIABLE;
use crate::lexer;
use crate::overlay::Anchor;
use crate::scan::{self, Section, Value};

/// An `@name = value` scalar's value and where it stands.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Variable {
    pub(super) anchor: Anchor,
    pub(super) value: String,
}

/// The name, `@` stripped, and value of each of `sections` that is a scalar.
pub(super) fn file_variables(bytes: &[u8], sections: &[&Section]) -> Vec<(String, Variable)> {
    sections
        .iter()
        .filter_map(|section| {
            let key = scan::key_name(bytes, section);
            let name = key.strip_prefix(VARIABLE)?;
            let Value::Scalar(value) = section.value else {
                return None;
            };
            let value = lexer::scalar_text(value.slice(bytes)).into_owned();
            let anchor = Anchor::Original(section.stmt);
            Some((name.to_owned(), Variable { anchor, value }))
        })
        .collect()
}
