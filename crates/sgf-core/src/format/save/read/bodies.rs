//! The bodies of a system as their entries stand.

use crate::cst::Node;
use crate::emit::coord;
use crate::emit::system::MOON_FLAG;
use crate::format::save::planet_entity;
use crate::format::save::read_spec::{bodies as listed, written_angle};
use crate::keys;
use crate::ops::{OpError, ParseAt};
use crate::projections::geometry::{Body, drawn_radius};
use crate::projections::read;
use crate::session::Session;
use crate::views::OrbitPlacement;

/// A body of the system as its entry stands, with the text a move would rewrite.
pub(crate) struct Stored {
    pub(crate) body: Body,
    /// It holds the moon bit of `binary_flags`: a planet orbiting a star names it as
    /// `moon_of` without the bit.
    pub(crate) moon: bool,
    orbit: String,
    x: String,
    y: String,
}

impl Stored {
    /// Whether writing `body` would leave this entry's text as it is.
    pub(crate) fn holds(&self, body: &Body) -> bool {
        coord(body.orbit) == self.orbit && coord(body.at.0) == self.x && coord(body.at.1) == self.y
    }
}

/// The system's bodies as their entries stand, for a caller with no one body of its own to
/// check, such as [`crate::format::save::write::bodies::belts::plan_inner_radius`].
pub(crate) fn frame(s: &Session, system: u32) -> Result<Vec<Stored>, OpError> {
    let mut frame = Vec::new();
    for id in listed(&s.doc, system)? {
        match planet_entity(&s.doc, id) {
            Ok((node, src)) => frame.push(stored(&node, src, id)?),
            Err(OpError::UnknownPlanet(_)) => {}
            Err(error) => return Err(error),
        }
    }
    Ok(frame)
}

/// The system's bodies as their entries stand.
pub(crate) fn frame_bodies(s: &Session, system: u32) -> Result<Vec<Body>, OpError> {
    Ok(frame(s, system)?.into_iter().map(|b| b.body).collect())
}

fn stored(node: &Node, src: &[u8], id: u32) -> Result<Stored, OpError> {
    let parse_error = |reason: String| OpError::parse(ParseAt::Body(id), node.span().start, reason);
    let at = read::coordinate(node, src).map_err(parse_error)?;
    let orbit = read::required(node, keys::ORBIT, src).map_err(parse_error)?;
    let axis = |key| {
        node.find(keys::COORDINATE, src)
            .and_then(|c| read::scalar(c, key, src))
            .unwrap_or_default()
            .to_owned()
    };
    Ok(Stored {
        body: Body {
            id,
            parent: read::scalar_u32(node, keys::MOON_OF, src),
            at,
            orbit,
        },
        moon: read::scalar_u32(node, keys::BINARY_FLAGS, src).is_some_and(|f| f & MOON_FLAG != 0),
        orbit: read::text(node, keys::ORBIT, src),
        x: axis(keys::X),
        y: axis(keys::Y),
    })
}

/// Where `body` stands about the point a spec with `moon_of` places it from.
pub(crate) fn placement(stored: &[Stored], body: &Body, moon_of: Option<u32>) -> OrbitPlacement {
    let centre = moon_of
        .and_then(|parent| stored.iter().find(|b| b.body.id == parent))
        .map_or((0.0, 0.0), |parent| parent.body.at);
    let radius = drawn_radius(body.at, centre, Some(body.orbit));
    OrbitPlacement {
        radius,
        angle: written_angle(centre, body.at, radius),
    }
}
