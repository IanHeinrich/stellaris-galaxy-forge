use std::cell::OnceCell;
use std::collections::HashSet;
use std::sync::Arc;

use super::journal::Journal;
use super::{Origin, Session};
use crate::format::save::details::DetailsProjection;
use crate::format::save::read_spec::bodies;
use crate::ops::history::History;
use crate::ops::{self, Op, OpError};
use crate::projections::galaxy::ProjectionError;

/// A copy of a document with an op applied to it, to show what the op would add before it is
/// applied to the document itself. It has no history and no file.
#[derive(Debug)]
pub struct Trial {
    session: Session,
    systems: Vec<u32>,
    planets: Vec<u32>,
    /// The document's own details as far as they are built, which say what its countries are.
    before: Option<Arc<DetailsProjection>>,
}

impl Session {
    /// `op` applied to a copy of the document, which itself stands as it was. Refused as the op
    /// refuses, but for one [`Self::set_op_switches`] turned off, which only [`Self::apply`]
    /// refuses.
    pub fn trial(&self, op: Op) -> Result<Trial, OpError> {
        let mut session = Self {
            origin: Origin::New,
            stamp: None,
            doc: self.doc.clone(),
            graph: self.graph.clone(),
            details: OnceCell::new(),
            history: History::new(),
            journal: Journal::default(),
            opened_links: OnceCell::new(),
            agreed_links: Vec::new(),
            radii: self.radii,
            stars: Arc::clone(&self.stars),
            ring_world_types: Arc::clone(&self.ring_world_types),
            switches: Arc::clone(&self.switches),
            versions: self.versions.clone(),
        };
        let applied = ops::apply(&mut session, op)?;
        session.draw_stars();
        Ok(Trial {
            session,
            systems: applied.created.systems,
            planets: applied.created.planets,
            before: self.built_details(),
        })
    }
}

impl Trial {
    /// The document as the op leaves it.
    pub fn session(&self) -> &Session {
        &self.session
    }

    /// The systems the op added, in the order it wrote them.
    pub fn systems(&self) -> &[u32] {
        &self.systems
    }

    /// The planets and moons the op added, in the order it wrote them.
    pub fn planets(&self) -> &[u32] {
        &self.planets
    }

    /// The details of the systems the op added, and of no other.
    pub fn details(&self) -> Result<DetailsProjection, ProjectionError> {
        self.details_of(&self.systems, self.planets.iter().copied().collect())
    }

    /// The details of the save's system `id` as the op leaves it, and of no other.
    pub fn system_details(&self, id: u32) -> Result<DetailsProjection, OpError> {
        let planets = bodies(&self.session.doc, id)?;
        Ok(self.details_of(&[id], planets.into_iter().collect())?)
    }

    fn details_of(
        &self,
        systems: &[u32],
        planets: HashSet<u32>,
    ) -> Result<DetailsProjection, ProjectionError> {
        let Session {
            doc, graph, stars, ..
        } = &self.session;
        DetailsProjection::of_added(
            doc,
            graph,
            Arc::clone(stars),
            self.before.as_deref(),
            systems,
            &planets,
        )
    }
}
