//! An effect as its script says it, for the lists of what an edit leaves out.

use std::fmt;

use crate::install::walk::said;

/// An effect that is left out. `Display` is the line a player reads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SaidEffect {
    pub key: String,
    /// The value it is given, unless that is `yes`.
    pub value: Option<String>,
    /// It runs only on a condition.
    pub conditional: bool,
}

impl SaidEffect {
    pub(crate) fn new(key: &str, value: Option<&str>, conditional: bool) -> Self {
        Self {
            key: key.to_owned(),
            value: value.filter(|value| *value != "yes").map(str::to_owned),
            conditional,
        }
    }
}

impl fmt::Display for SaidEffect {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let what = said(&self.key, self.value.as_deref());
        f.write_str(&when(&what, self.conditional))
    }
}

/// `what`, saying when it only happens on a condition.
pub(crate) fn when(what: &str, conditional: bool) -> String {
    match conditional {
        true => format!("{what} behind a condition"),
        false => what.to_owned(),
    }
}
