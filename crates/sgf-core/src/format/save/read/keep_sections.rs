//! The ring world of a system as the copy of it adds it again: the sections that are planets, and
//! what its build left on the system. Its rows are kept with the other megastructures.

use crate::cst::Node;
use crate::emit::system::MEGASTRUCTURE_ICON_FLAG;
use crate::format::save::planet_entity;
use crate::format::save::read::keep_system::{Reader, Round, flags, kept_flags};
use crate::format::save::ring_world::{SECTION_FLAG, is_segment};
use crate::format::save::spec_checks::check_section;
use crate::keys;
use crate::ops::rules::modifiers::check_variables;
use crate::ops::{KeptSection, OpError, ScriptVariable};
use crate::projections::geometry::{Body, find, normalised};
use crate::projections::read;
use crate::saved_system::{MAX_SECTIONS, MAX_VARIABLES};

impl Reader<'_> {
    /// The sections about the centre, without their colonies, each counted among the bodies kept.
    /// Left for [`Self::leave_rest`] are one that orbits a body and one no file may hold.
    pub(super) fn sections(&mut self) -> Result<Vec<KeptSection>, OpError> {
        let known = [
            &self.flags.planet[..],
            &self.flags.ring.section_flags,
            &[SECTION_FLAG.to_owned()],
        ]
        .concat();
        let mut sections = Vec::new();
        let bodies: Vec<Body> = self.frame.clone();
        for body in bodies {
            let (node, src) = planet_entity(&self.s.doc, body.id)?;
            let orbits = body.parent.is_some_and(|p| find(&self.frame, p).is_some());
            if orbits || !is_segment(&read::text(&node, keys::PLANET_CLASS, src)) {
                continue;
            }
            let spec = self.spec(&body, &node, src, (0.0, 0.0), Round::Centre);
            // An orbit below 0 stands on the far side of the centre.
            let far = if spec.orbit < 0.0 { 180.0 } else { 0.0 };
            let section = KeptSection {
                class: spec.class,
                size: spec.size,
                orbit: spec.orbit.abs(),
                angle: normalised(spec.angle + far),
                name: spec.name,
                entity: spec.entity,
                entity_name: spec.entity_name,
                picture: spec.picture,
                prevent_anomaly: spec.prevent_anomaly,
                ring: spec.ring,
                megastructure_icon: flags(&node, src) & MEGASTRUCTURE_ICON_FLAG != 0,
                flags: kept_flags(&node, src, &known),
                deposits: spec.deposits,
                modifiers: spec.modifiers,
            };
            if sections.len() < MAX_SECTIONS && check_section(&section).is_ok() {
                self.kept.push(body.id);
                sections.push(section);
            }
        }
        Ok(sections)
    }
}

/// Those of the variables of the system whose entry is `node` that `kept` lists.
pub(super) fn kept_variables(node: &Node, src: &[u8], kept: &[String]) -> Vec<ScriptVariable> {
    let Some(block) = node.find(keys::VARIABLES, src) else {
        return Vec::new();
    };
    let mut variables: Vec<ScriptVariable> = Vec::new();
    for line in block.children() {
        let held = line.key_str(src).zip(line.scalar_str(src));
        let Some((name, Ok(value))) = held.map(|(name, value)| (name, value.parse())) else {
            continue;
        };
        let variable = ScriptVariable {
            name: name.to_owned(),
            value,
        };
        if kept.contains(&variable.name)
            && !variables.iter().any(|held| held.name == variable.name)
            && check_variables(std::slice::from_ref(&variable)).is_ok()
        {
            variables.push(variable);
        }
    }
    variables.truncate(MAX_VARIABLES);
    variables
}
