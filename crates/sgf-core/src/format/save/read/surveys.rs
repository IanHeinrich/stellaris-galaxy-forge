//! The planets a country has surveyed, as its `surveyed_deposit_holders` lists them.

use crate::cst::Node;
use crate::projections::read;
use crate::{Span, keys};

/// One entry of a country's `surveyed_deposit_holders`.
pub(crate) struct Holder {
    kind: u32,
    id: u32,
    pub(crate) span: Span,
}

impl Holder {
    pub(crate) fn read(node: &Node, src: &[u8]) -> Self {
        let number = |key| read::scalar_u32(node, key, src).unwrap_or(u32::MAX);
        Self {
            kind: number(keys::TYPE),
            id: number(keys::ID),
            span: node.span(),
        }
    }

    /// The planet it holds, when it holds one.
    pub(crate) fn planet(&self) -> Option<u32> {
        (self.kind == PLANET_KIND).then_some(self.id)
    }

    /// Whether the game writes it after planet `body`.
    pub(crate) fn follows(&self, body: u32) -> bool {
        (self.kind, self.id) > (PLANET_KIND, body)
    }
}

/// [`PLANET_HOLDER`](crate::emit::system::PLANET_HOLDER), the lowest type.
const PLANET_KIND: u32 = 0;

/// The planets the `surveyed_deposit_holders` whose statement is `list` holds.
pub(crate) fn surveyed_planets(list: &Node, src: &[u8]) -> Vec<u32> {
    let entries = list.children().iter();
    entries
        .filter_map(|node| Holder::read(node, src).planet())
        .collect()
}

/// Whether the country whose entity is `country` lists planet `body` as surveyed.
pub(crate) fn holds(country: &Node, src: &[u8], body: u32) -> bool {
    country
        .find(keys::SURVEYED_DEPOSIT_HOLDERS, src)
        .is_some_and(|list| surveyed_planets(list, src).contains(&body))
}
