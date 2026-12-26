//! Special projects under way at a planet that goes.

use crate::cst::Node;
use crate::document::Document;
use crate::entity::facts::leader::carrier;
use crate::format::save::added::rows_where;
use crate::format::save::read::table_rows::IdLines;
use crate::format::save::write::empires::holdings::capital_without;
use crate::format::save::write::table_rows::country_edit;
use crate::keys;
use crate::ops::{OpError, Plan};
use crate::projections::read;
use crate::validate::links::Table;

/// The statuses of a project its empire has begun. The game takes one not begun out itself.
const BEGUN: [&str; 2] = ["in_progress", "completed"];

/// Take each project begun at one of `planets` to its empire's capital planet, as the game does
/// when it takes a planet out, the capital being the one the empire has once the colonies `going`
/// are gone. An empire whose capital is aboard an arkship loses the project, as in the game.
pub(crate) fn go_home(
    plan: &mut Plan,
    doc: &Document,
    planets: &[u32],
    going: &[u32],
) -> Result<(), OpError> {
    let at = IdLines::new(keys::REFERENCE, planets);
    for country in rows_where(doc, Table::Country, |bytes| at.found_in(bytes))? {
        let src = country.src;
        let events = country.node.find(keys::EVENTS, src);
        let begun: Vec<&Node> = (events.into_iter())
            .flat_map(|events| events.find_all(keys::SPECIAL_PROJECT, src))
            .filter(|project| {
                let status = read::scalar(project, keys::STATUS, src);
                status.is_some_and(|status| BEGUN.contains(&status))
                    && planet(project, src).is_some_and(|planet| planets.contains(&planet))
            })
            .collect();
        if begun.is_empty() {
            continue;
        }
        let capital = capital_without(doc, &country.node, src, going)?;
        let Some((kind, home)) = capital.and_then(|capital| carrier(doc, capital)) else {
            continue;
        };
        let edit = country_edit(plan, doc, country.id)?;
        for project in begun {
            if kind != keys::PLANET {
                edit.bytes().remove_statement(project.span());
                continue;
            }
            for (block, key) in [
                (keys::COORDINATE, keys::ID),
                (keys::CARRIER, keys::REFERENCE),
            ] {
                let id = project.find(block, src).and_then(|at| at.find(key, src));
                if let Some(id) = id.and_then(Node::scalar_span) {
                    edit.replace_span(id, home.to_string());
                }
            }
        }
    }
    Ok(())
}

/// The planet the project is at.
fn planet(project: &Node, src: &[u8]) -> Option<u32> {
    let carrier = project.find(keys::CARRIER, src)?;
    let planet = read::scalar(carrier, keys::TYPE, src) == Some(keys::PLANET);
    planet.then(|| read::scalar_u32(carrier, keys::REFERENCE, src))?
}
