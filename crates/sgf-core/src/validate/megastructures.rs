//! A save's megastructures that stand in another system than the planet they are built at. The
//! game never moves one to its planet, so it stays there on its own.

use super::{Issue, IssueCode};
use crate::document::Document;
use crate::entity::facts::megastructure;
use crate::format::save::added::rows;
use crate::format::save::{planet_entity, planet_system};
use crate::message::Message;
use crate::ops::rules::{named, named_body, named_megastructure};
use crate::projections::galaxy::GalaxyGraph;
use crate::projections::read;
use crate::validate::links::Table;

/// One issue per megastructure whose planet stands in another system, in table order.
pub(crate) fn away_from_planet(doc: &Document, g: &GalaxyGraph) -> Vec<Issue> {
    let Ok(rows) = rows(doc, Table::Megastructure) else {
        return Vec::new();
    };
    rows.iter()
        .filter_map(|row| {
            let facts = megastructure::read(&row.node, row.src);
            let (system, body) = (facts.origin?, facts.planet?);
            let (planet, src) = planet_entity(doc, body).ok()?;
            let home = planet_system(&planet, src, body).ok()?;
            (home != system).then(|| {
                Issue::new(
                    IssueCode::MegastructureAwayFromPlanet,
                    Message::new("validation.megastructure_away_from_planet")
                        .arg(
                            "megastructure",
                            named_megastructure(&g.names, &facts.kind, row.id),
                        )
                        .arg("system", named(g, system))
                        .arg(
                            "body",
                            named_body(&g.names, &read::name(&planet, src), body),
                        )
                        .arg("home", named(g, home)),
                    vec![system, home],
                )
            })
        })
        .collect()
}
