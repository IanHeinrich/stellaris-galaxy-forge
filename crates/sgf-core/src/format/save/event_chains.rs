//! The event chains a country has begun: the `event_chain` records of its `events`.

use crate::cst::Node;
use crate::keys;
use crate::projections::read;

/// The chain an `event_chain` record of a country's `events` names; `None` for any other
/// statement.
pub(crate) fn chain_of(statement: &Node, src: &[u8]) -> Option<String> {
    if statement.key_str(src) != Some(keys::EVENT_CHAIN) {
        return None;
    }
    let chain = read::scalar(statement, keys::EVENT_CHAIN, src)?;
    Some(chain.trim_matches('"').to_owned())
}

/// Whether the country `entity` has begun `chain` and not completed it.
pub(crate) fn is_open(entity: &Node, src: &[u8], chain: &str) -> bool {
    let events = entity.find(keys::EVENTS, src).into_iter();
    events
        .flat_map(Node::children)
        .any(|record| chain_of(record, src).as_deref() == Some(chain))
}
