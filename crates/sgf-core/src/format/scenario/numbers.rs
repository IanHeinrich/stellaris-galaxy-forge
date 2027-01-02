//! The numbers and positions of a scenario's statements, each written out, as a variable or
//! as a range.

use crate::cst::{self, Node};
use crate::format::scenario::index::{SCENARIO_X_SIGN, SCENARIO_Y_SIGN, VARIABLE};
use crate::keys::scenario as keys;

/// The value a variable has, by its name without the `@`, to the statement being read.
pub(super) type Variables<'a> = dyn Fn(&str) -> Option<&'a str> + 'a;

/// Reads the numbers of one statement, each written out or as the variable that holds it.
pub(super) struct Numbers<'a, 'v> {
    src: &'a [u8],
    variables: &'a Variables<'v>,
    /// The first value that gives no number, as written.
    pub(super) unread: Option<String>,
}

impl<'a, 'v> Numbers<'a, 'v> {
    pub(super) fn new(src: &'a [u8], variables: &'a Variables<'v>) -> Self {
        Self {
            src,
            variables,
            unread: None,
        }
    }

    /// The number `node.<key>` writes, `None` for a missing key. The game reads 0 for a
    /// variable with no value, a name in quotes and inline maths, `@[ 3 + 4 ]`, so each reads
    /// as 0 here and is kept in `unread`.
    pub(super) fn read(&mut self, node: &Node, key: &str) -> Option<f64> {
        let text = cst::written_key(node, key, self.src)?;
        let quoted = node
            .find(key, self.src)
            .and_then(Node::scalar_span)
            .is_some_and(|span| span.slice(self.src).starts_with(b"\""));
        let value = match text.strip_prefix(VARIABLE) {
            Some(name) if !quoted => (self.variables)(name),
            _ => Some(&*text),
        };
        let number = value.and_then(|value| value.parse().ok());
        if number.is_none() {
            self.unread.get_or_insert(text.into_owned());
        }
        Some(number.unwrap_or(0.0))
    }
}

/// `position={ x=… y=… }`, with the signs the map plots in; `z` is not a map coordinate.
pub(super) fn position(node: &Node, numbers: &mut Numbers) -> (f64, f64) {
    let Some(position) = node.find(keys::POSITION, numbers.src) else {
        return (0.0, 0.0);
    };
    (
        axis(position, keys::X, numbers) * SCENARIO_X_SIGN,
        axis(position, keys::Y, numbers) * SCENARIO_Y_SIGN,
    )
}

/// One axis: a number, or a `{ min=… max=… }` range the generator picks from, read as
/// its midpoint.
fn axis(position: &Node, key: &str, numbers: &mut Numbers) -> f64 {
    let Some(node) = position.find(key, numbers.src) else {
        return 0.0;
    };
    if node.scalar_span().is_some() {
        return numbers.read(position, key).unwrap_or(0.0);
    }
    match (numbers.read(node, keys::MIN), numbers.read(node, keys::MAX)) {
        (Some(min), Some(max)) => (min + max) / 2.0,
        (Some(one), None) | (None, Some(one)) => one,
        (None, None) => 0.0,
    }
}

/// Whether either axis is written as `{ min = a max = b }`.
pub(super) fn position_range(node: &Node, src: &[u8]) -> bool {
    let Some(position) = node.find(keys::POSITION, src) else {
        return false;
    };
    [keys::X, keys::Y]
        .iter()
        .filter_map(|key| position.find(key, src))
        .any(|axis| axis.scalar_str(src).is_none())
}
