//! The habitats of a system as the copy of it adds them again.

use crate::format::save::planet_entity;
use crate::format::save::read::keep_system::{Reader, Round, kept_flags};
use crate::format::save::read::planet_entry::is_habitat;
use crate::format::save::spec_checks::check_habitat;
use crate::format::save::spec_habitat::habitat_flags;
use crate::format::save::system_spec::{BodySpec, SpecHabitat, order};
use crate::ops::OpError;
use crate::projections::geometry::{Body, find};
use crate::saved_system::MAX_HABITATS;

impl Reader<'_> {
    /// The habitats round the bodies read, `star` and `planets`, without their colonies, each
    /// counted among the bodies kept. Left for [`Self::leave_rest`] are one round a body left
    /// behind and one no file may hold.
    pub(super) fn habitats(
        &mut self,
        star: &BodySpec,
        planets: &[BodySpec],
    ) -> Result<Vec<SpecHabitat>, OpError> {
        let places = order(star, planets);
        let known = habitat_flags();
        let mut habitats = Vec::new();
        let orbiting: Vec<(Body, Body)> = (self.frame.iter())
            .filter_map(|body| Some((*body, *find(&self.frame, body.parent?)?)))
            .collect();
        for (body, around) in orbiting {
            let Some((host, _)) = self.place(&places, around.id) else {
                continue;
            };
            let (node, src) = planet_entity(&self.s.doc, body.id)?;
            if self.kept.contains(&body.id) || !is_habitat(&node, src) {
                continue;
            }
            // The add places it about the point the save holds for its host.
            let spec = BodySpec {
                flags: kept_flags(&node, src, &known),
                ..self.spec(&body, &node, src, around.at, Round::Star)
            };
            let habitat = SpecHabitat::of(host, spec);
            if habitats.len() < MAX_HABITATS && check_habitat(&habitat).is_ok() {
                self.kept.push(body.id);
                habitats.push(habitat);
            }
        }
        Ok(habitats)
    }
}
