//! What an empire has of each resource, as [`crate::ops::Op::SetStoredResource`] finds it.

use crate::cst::Node;
use crate::keys;
use crate::views::details::ResourceAmount;

/// The `standard_economy_module` of the country `entity`, which alone holds stored resources.
pub(crate) fn module<'n>(entity: &'n Node, src: &[u8]) -> Option<&'n Node> {
    entity
        .find(keys::MODULES, src)?
        .find(keys::STANDARD_ECONOMY_MODULE, src)
        .filter(|module| module.scalar_span().is_none())
}

/// What the country `entity` has of each resource, in file order; `None` for one that keeps
/// no resources.
pub(crate) fn read(entity: &Node, src: &[u8]) -> Option<Vec<ResourceAmount>> {
    let Some(block) = module(entity, src)?.find(keys::RESOURCES, src) else {
        return Some(Vec::new());
    };
    let amount = |line: &Node| {
        Some(ResourceAmount {
            resource: line.key_str(src)?.to_owned(),
            amount: line.scalar_str(src)?.parse().ok()?,
        })
    };
    Some(block.children().iter().filter_map(amount).collect())
}
