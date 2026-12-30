//! A section of a ring world written as it stood in the save it was kept from.

use crate::document::Document;
use crate::format::save::write::megastructures::spawned_planet::{self, Slots, Spawned};
use crate::ops::{KeptSection, NewPlanet, OpError, Plan};
use crate::projections::geometry::{Body, point};
use crate::projections::name::{NameTemplate, RING_SECTION_NAME};
use crate::views::OrbitPlacement;

/// Write `section` about the centre of `system`, its flags dated `date`, and return the body it
/// is. The system's list is the caller's.
pub(crate) fn write(
    plan: &mut Plan,
    doc: &Document,
    system: u32,
    slots: &mut Slots,
    section: &KeptSection,
    date: &str,
) -> Result<Body, OpError> {
    let planet = NewPlanet {
        class: section.class.clone(),
        size: section.size,
        at: OrbitPlacement {
            radius: section.orbit,
            angle: section.angle,
        },
        name: RING_SECTION_NAME.to_owned(),
        model: section.entity_name.clone(),
        flags: section.flags.clone(),
        modifiers: Vec::new(),
    };
    let given = section.name.as_ref();
    let name = given.map_or_else(
        || NameTemplate::plain(RING_SECTION_NAME),
        |given| given.name.written(),
    );
    let at = point((0.0, 0.0), section.orbit, section.angle);
    let spawned = Spawned {
        megastructure_icon: section.megastructure_icon,
        fixed_name: given.is_none_or(|given| given.fixed),
        entity: section.entity,
        picture: section.picture.as_deref(),
        prevent_anomaly: section.prevent_anomaly,
        ring: section.ring,
        deposits: &section.deposits,
        modifiers: &section.modifiers,
        ..Spawned::central(&planet, &name, at, section.orbit)
    };
    spawned_planet::write(plan, doc, system, slots, &spawned, date)
}
