//! Two bodies of one system standing at the same radius and angle about their parent, so
//! the game draws one on top of the other. The validator's own graph carries no positions,
//! so this reads the resolved layouts the save details keep, reusing the geometry
//! [`crate::projections::geometry`] gives the ops rather than re-deriving angles.

use crate::format::save::details::RawSystemDetails;
use crate::message::Message;
use crate::projections::geometry::{self, Body, Overlap};

use super::{Issue, IssueCode};

/// The overlap findings among `details`' bodies, one [`Issue`] per pair
/// [`geometry::overlaps`] finds.
pub(crate) fn overlaps(system: u32, details: &RawSystemDetails) -> Vec<Issue> {
    let frame: Vec<Body> = details
        .planets
        .iter()
        .filter_map(|p| {
            Some(Body {
                id: p.id,
                parent: p.parent,
                at: p.at?,
                orbit: p.orbit.unwrap_or(0.0),
            })
        })
        .collect();
    let belts: Vec<f64> = details.belts.iter().map(|belt| belt.inner_radius).collect();
    geometry::overlaps(&frame, &belts)
        .into_iter()
        .map(
            |Overlap {
                 lo,
                 hi,
                 radius,
                 angle,
             }| {
                Issue::new(
                    IssueCode::BodiesOverlap,
                    Message::new("validation.bodies_overlap")
                        .arg("lo", lo.to_string())
                        .arg("hi", hi.to_string())
                        .arg("system", system.to_string())
                        .arg("radius", format!("{radius:.2}"))
                        .arg("angle", format!("{angle:.1}")),
                    vec![system],
                )
            },
        )
        .collect()
}
