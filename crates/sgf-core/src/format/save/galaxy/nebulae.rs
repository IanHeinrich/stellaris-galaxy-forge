//! Reading the top-level `nebula` sections of a save, each with the systems it lists.
//!
//! Ops rewrite membership, so a refresh reads the bytes currently standing for the
//! section rather than the original ones.

use crate::cst::{self, Node};
use crate::document::Document;
use crate::keys;
use crate::projections::galaxy::{Nebula, ProjectionError, Skipped, UnreadExtent};
use crate::projections::read;
use crate::validate::unread::ids_after;

/// Every top-level `nebula` section in file order, from the bytes currently standing for it,
/// which ops rewrite, erase and add to. One that can't be read keeps its place, because an op
/// and a system name a nebula by it.
pub(super) fn extract(doc: &Document, skipped: &mut Skipped) -> Vec<Nebula> {
    let mut nebulae = Vec::new();
    for (at, &anchor) in doc.nebulae().iter().enumerate() {
        let field = |reason: String| ProjectionError::EntityField {
            section: keys::NEBULA,
            id: at as u64,
            reason,
        };
        let read = doc.current(anchor).map_err(|e| field(e.to_string()));
        let read = read.and_then(|buf| {
            let root = cst::parse(buf, 0).map_err(|source| ProjectionError::Entity {
                section: keys::NEBULA,
                id: at as u64,
                source,
            })?;
            let node = root.into_first_child();
            Ok((node.ok_or_else(|| field("empty section".to_owned()))?, buf))
        });
        let nebula = match read {
            Ok((node, src)) => {
                let nebula = extract_nebula(&node, src);
                let UnreadExtent { centre, radius } = &nebula.unplaced;
                if let Some(reason) = centre.as_ref().or(radius.as_ref()) {
                    skipped.list_in(&nebula.systems, field(reason.clone()));
                }
                nebula
            }
            Err(error) => {
                let reason = Some(error.reason().to_string());
                let bytes = doc.current(anchor).unwrap_or_default();
                let members = ids_after(bytes, keys::GALACTIC_OBJECT);
                skipped.list_in(&Vec::from_iter(members), error);
                Nebula {
                    unplaced: UnreadExtent {
                        centre: reason.clone(),
                        radius: reason,
                    },
                    ..Nebula::default()
                }
            }
        };
        nebulae.push(nebula);
    }
    nebulae
}

/// `node` is the `nebula=` statement of one section.
fn extract_nebula(node: &Node, src: &[u8]) -> Nebula {
    let place = read::coordinate(node, src);
    let radius = match node.find(keys::RADIUS, src) {
        Some(_) => read::number(node, keys::RADIUS, src),
        None => Ok(0.0),
    };
    let systems = node
        .find_all(keys::GALACTIC_OBJECT, src)
        .filter_map(|n| n.scalar_str(src)?.parse().ok())
        .collect();
    let (x, y) = *place.as_ref().unwrap_or(&(0.0, 0.0));
    Nebula {
        name: read::name(node, src),
        x,
        y,
        radius: *radius.as_ref().unwrap_or(&0.0),
        systems,
        turbulence: None,
        unread: None,
        unplaced: UnreadExtent {
            centre: place.err(),
            radius: radius.err(),
        },
    }
}
