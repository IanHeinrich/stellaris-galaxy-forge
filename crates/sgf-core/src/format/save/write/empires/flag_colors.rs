//! What the ops on an empire's name, flag and map colours share: the slots of a flag's `colors`
//! list with the rule that ties them together, and the copy the save's `meta` holds of the
//! player's empire for the load screen.

use crate::cst::Node;
use crate::keys;
use crate::ops::{BufEdit, OpError, ParseAt, Plan};
use crate::session::Session;

pub(crate) const PRIMARY: usize = 0;
pub(crate) const SECONDARY: usize = 1;
/// The map border and fill 4.5 keeps after the four flag colours.
pub(crate) const MAP_BORDER: usize = 4;
pub(crate) const MAP_FILL: usize = 5;

/// Each map colour slot and the flag colour slot the game copies into it when map colours
/// are off.
pub(crate) const FOLLOWS: [(usize, usize); 2] = [(MAP_BORDER, PRIMARY), (MAP_FILL, SECONDARY)];

/// A place in the bytes the name or flag cannot be read at, and why.
pub(crate) type Unreadable = (usize, String);

/// Have `write` change `meta` as an op changed `country`, when that is the player's. Returns what
/// it does, whether anything changed, and `false` for any other country.
pub(crate) fn for_player_meta(
    plan: &mut Plan,
    s: &Session,
    country: u32,
    write: impl FnOnce(&Node, &mut BufEdit<'_>) -> Result<bool, Unreadable>,
) -> Result<bool, OpError> {
    if s.graph.player_country != Some(country) {
        return Ok(false);
    }
    let (root, mut out) = plan.edit_meta(&s.doc)?;
    write(root, &mut out).map_err(|(at, reason)| OpError::parse(ParseAt::Meta, at, reason))
}

/// Whether the `flag` block `node` of `buf` turns map colours on.
pub(crate) fn map_colors_on(node: &Node, buf: &[u8]) -> bool {
    node.find(keys::USE_MAP_COLOR, buf)
        .and_then(|n| n.scalar_str(buf))
        == Some("yes")
}
