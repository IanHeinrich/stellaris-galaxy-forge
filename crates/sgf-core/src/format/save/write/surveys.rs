//! A country's `surveyed_deposit_holders`, which holds `{ type=0 id=<planet> }` for every
//! planet it has surveyed, where a planet's `surveyed_by` names only the first to survey it.

use crate::cst::Node;
use crate::keys;
use crate::ops::{Edit, OpError};
use crate::projections::read;

/// A deposit holder's `type` for a planet.
const PLANET_HOLDER: &str = "0";

/// The entry of `holders`, a country's `surveyed_deposit_holders`, that holds planet `body`.
fn entry<'n>(holders: &'n Node, src: &[u8], body: u32) -> Option<&'n Node> {
    let id = body.to_string();
    holders.children().iter().find(|holder| {
        read::scalar(holder, keys::TYPE, src) == Some(PLANET_HOLDER)
            && read::scalar(holder, keys::ID, src) == Some(id.as_str())
    })
}

/// Whether the country whose entity is `country` lists planet `body` as surveyed.
pub(crate) fn holds(country: &Node, src: &[u8], body: u32) -> bool {
    country
        .find(keys::SURVEYED_DEPOSIT_HOLDERS, src)
        .is_some_and(|holders| entry(holders, src, body).is_some())
}

/// Put planet `body` last in the country's `surveyed_deposit_holders`, in the layout the
/// game writes each entry in. Whether it went in: not when the country lists it already or
/// has no list.
pub(crate) fn list(edit: &mut Edit, body: u32) -> Result<bool, OpError> {
    let entity = edit.entity()?;
    let Some(holders) = entity.find(keys::SURVEYED_DEPOSIT_HOLDERS, &edit.buf) else {
        return Ok(false);
    };
    if entry(holders, &edit.buf, body).is_some() {
        return Ok(false);
    }
    edit.require_block_shape(holders)?;
    let (at, indent) = edit.before_close(holders);
    let eol = edit.eol(at);
    let indent = String::from_utf8_lossy(&indent).into_owned();
    let eol = String::from_utf8_lossy(eol).into_owned();
    let text = format!(
        "{indent}{{{eol}{indent}\t{}={PLANET_HOLDER}{eol}{indent}\t{}={body}{eol}{indent}}}{eol} {eol}",
        keys::TYPE,
        keys::ID,
    );
    edit.insert(at, text.into_bytes());
    Ok(true)
}

/// Take planet `body` out of the country's `surveyed_deposit_holders`, with the blank line
/// the game writes after each entry.
pub(crate) fn unlist(edit: &mut Edit, body: u32) -> Result<(), OpError> {
    let span = edit
        .entity()?
        .find(keys::SURVEYED_DEPOSIT_HOLDERS, &edit.buf)
        .and_then(|holders| entry(holders, &edit.buf, body))
        .map(Node::span);
    if let Some(span) = span {
        edit.bytes().remove_lines(span);
    }
    Ok(())
}
