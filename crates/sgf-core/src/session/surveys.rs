//! What an empire knows of the map, and the op that surveys whole systems for one.

use std::collections::BTreeSet;

use memchr::memmem::Finder;

use super::Session;
use crate::as_u32;
use crate::format::save::read_spec::bodies;
use crate::format::save::write::anomaly::anomaly_on;
use crate::format::save::write::surveys::surveyed_planets;
use crate::format::save::{country_statement, entity, planet_entity, planet_statement};
use crate::keys;
use crate::ops::{Op, OpError, Subject};
use crate::projections::read;
use crate::views::MapKnowledge;

impl Session {
    /// How many of `systems`, or of the whole galaxy for `None`, save country `country` has
    /// visited and how many of their bodies it has surveyed, read from its current bytes. The
    /// surveys of a save before 3.10, which lists them another way, count as none.
    pub fn map_knowledge(
        &self,
        country: u32,
        systems: Option<&[u32]>,
    ) -> Result<MapKnowledge, OpError> {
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
        let systems = systems.unwrap_or(&self.graph.order);
        let bodies = self.bodies_of(systems)?;
        let count = |ids: &[u32], known: &BTreeSet<u32>| {
            as_u32(ids.iter().filter(|id| known.contains(id)).count())
        };
        let mut anomalies_waiting = 0;
        let names_anomaly = Finder::new(keys::ANOMALY);
        for &body in bodies.iter().filter(|id| !surveyed.contains(id)) {
            anomalies_waiting += u32::from(self.anomaly_waits(body, &names_anomaly)?);
        }
        Ok(MapKnowledge {
            systems_visited: count(systems, &visited),
            systems: as_u32(systems.len()),
            bodies_surveyed: count(&bodies, &surveyed),
            bodies: as_u32(bodies.len()),
            anomalies_waiting,
        })
    }

    /// Whether planet `id` has an anomaly that no country has found. Only a planet whose text
    /// `names_anomaly` finds the key in is parsed, because few of a galaxy's have one.
    fn anomaly_waits(&self, id: u32, names_anomaly: &Finder) -> Result<bool, OpError> {
        let anchor = planet_statement(&self.doc, id)?.ok_or(OpError::UnknownPlanet(id))?;
        let text = self.doc.current(anchor);
        if text.is_ok_and(|text| names_anomaly.find(text).is_none()) {
            return Ok(false);
        }
        let (node, src) = planet_entity(&self.doc, id)?;
        Ok(anomaly_on(&node, src).is_some() && self.doc.anomaly_finders(id).is_empty())
    }

    /// The op that surveys every body of `systems` for `country`, or takes its survey off them:
    /// [`Op::SetSurveyed`] for a single body, which it names, else [`Op::SetSurveyedBodies`].
    /// Save documents only.
    pub fn survey_op(&self, country: u32, systems: &[u32], surveyed: bool) -> Result<Op, OpError> {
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
