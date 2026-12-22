//! What an empire knows of the map, and the op that surveys whole systems for one.

use std::collections::BTreeSet;

use super::Session;
use crate::as_u32;
use crate::format::save::read_spec::bodies;
use crate::format::save::write::surveys::surveyed_planets;
use crate::format::save::{country_statement, entity, planet_statement};
use crate::keys;
use crate::ops::{Op, OpError, Subject};
use crate::projections::read;
use crate::views::MapKnowledge;

impl Session {
    /// How many of the galaxy's systems save country `country` has visited and how many of its
    /// bodies it has surveyed, read from its current bytes. The surveys of a save before 3.10,
    /// which lists them another way, count as none.
    pub fn map_knowledge(&self, country: u32) -> Result<MapKnowledge, OpError> {
        let statement = country_statement(&self.doc, country)?;
        let (node, src) = entity(&self.doc, Subject::Country(country), statement)?;
        let visited: BTreeSet<u32> = read::ids(&node, keys::VISITED_OBJECTS, src)
            .into_iter()
            .collect();
        let surveyed: BTreeSet<u32> = node
            .find(keys::SURVEYED_DEPOSIT_HOLDERS, src)
            .map(|list| surveyed_planets(list, src))
            .into_iter()
            .flatten()
            .collect();
        let systems = &self.graph.order;
        let bodies = self.bodies_of(systems)?;
        let count = |ids: &[u32], known: &BTreeSet<u32>| {
            as_u32(ids.iter().filter(|id| known.contains(id)).count())
        };
        Ok(MapKnowledge {
            systems_visited: count(systems, &visited),
            systems: as_u32(systems.len()),
            bodies_surveyed: count(&bodies, &surveyed),
            bodies: as_u32(bodies.len()),
        })
    }

    /// The op that surveys every body of `systems` for `country`, or takes its survey off them:
    /// [`Op::SetSurveyed`] for a single body, which it names, else [`Op::SetSurveyedBodies`].
    /// Save documents only.
    pub fn survey_op(
        &self,
        country: u32,
        systems: &[u32],
        surveyed: bool,
    ) -> Result<Op, OpError> {
        let many = |bodies| Op::SetSurveyedBodies {
            country,
            bodies,
            surveyed,
        };
        many(Vec::new()).check_kind(self.kind())?;
        let bodies = self.bodies_of(systems)?;
        Ok(match bodies[..] {
            [body] => Op::SetSurveyed {
                country,
                body,
                surveyed,
                marks: None,
            },
            _ => many(bodies),
        })
    }

    /// The bodies the save systems `systems` list and the save holds.
    fn bodies_of(&self, systems: &[u32]) -> Result<Vec<u32>, OpError> {
        let mut held = Vec::new();
        for &system in systems {
            for body in bodies(&self.doc, system)? {
                if planet_statement(&self.doc, body)?.is_some() {
                    held.push(body);
                }
            }
        }
        Ok(held)
    }
}
