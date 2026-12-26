//! The scenario's side of the Add megastructure dialog: which ruins go at a spot of a scenario
//! system, and the op that writes one into the system's `effect` block, with no owner, on its
//! main star or at a point.

use sgf_core::format::scenario::placed::STAR_BODY;
use sgf_core::message::Message;
use sgf_core::ops::{MegastructurePlace, NewMegastructure, Op, OpError};
use sgf_core::session::Session;

use super::megastructure::{
    AddSpot, BODY_HAS_MEGASTRUCTURE, HostMoonsFit, MegastructureFit, Planned, Refusal, defined,
    worded,
};
use crate::GameData;
use crate::construction::scenario_megastructure_fits::{
    ScenarioFit, ScenarioSpot, scenario_megastructure_fits,
};

/// Each ruin [`scenario_megastructure_fits`] offers at `spot` of scenario system `system`, in
/// key order: one at its own point stands at the point pressed, and any other on the main
/// star. A type that goes only on the star is refused in empty space, so the player adds it
/// from the star. The rest are refused as the add's own op is: a second ruin on the star,
/// worded as the save words a body that holds a megastructure. A ruin the system's initializer
/// places on the main star holds it too, though the op cannot see it. A system the scenario
/// does not hold is refused.
pub(super) fn ruin_fits(
    gd: &GameData,
    session: &Session,
    system: u32,
    spot: AddSpot,
) -> Result<Vec<MegastructureFit>, Refusal> {
    let initializer = &session
        .system(system)
        .ok_or(OpError::UnknownSystem(system))?
        .initializer;
    let star_held = gd
        .initializer_details(system, initializer, None)
        .is_some_and(|d| d.megastructures.iter().any(|m| m.planet == Some(STAR_BODY)));
    let mut fits = Vec::new();
    for fit in scenario_megastructure_fits(gd, scenario_spot(spot)) {
        let place = match (fit.fit, spot) {
            (ScenarioFit::Point, AddSpot::Space { x, y }) => MegastructurePlace::Free { x, y },
            (ScenarioFit::StarOnly, _) => MegastructurePlace::Body { body: STAR_BODY },
            (ScenarioFit::Point, AddSpot::Body { .. }) | (ScenarioFit::NotHere, _) => continue,
        };
        let refusal = match (fit.fit, spot) {
            (ScenarioFit::StarOnly, AddSpot::Space { .. }) => Some(on_the_star(gd, &fit.kind)),
            (ScenarioFit::StarOnly, _) if star_held => Some(Message::new(BODY_HAS_MEGASTRUCTURE)),
            _ => {
                let def = defined(gd, &fit.kind)?;
                session
                    .refusal(&ruin(system, &fit.kind, place))
                    .map(|refused| worded(gd, def, &refused, &[]))
            }
        };
        fits.push(MegastructureFit {
            variant: fit.kind.clone(),
            kind: fit.kind,
            place,
            refusal,
            host_moons: HostMoonsFit::Kept,
            with_orbital: false,
        });
    }
    Ok(fits)
}

/// The op that writes a ruin of type `kind` into scenario system `system` at `place`: at a
/// point for a type that stands at its own point, on the main star for one that goes there.
/// A type the scenario's add does not offer, and one asked for elsewhere than it goes, are
/// refused with the reason.
pub(super) fn ruin_op(
    gd: &GameData,
    system: u32,
    kind: &str,
    place: MegastructurePlace,
) -> Result<Planned, Refusal> {
    let def = defined(gd, kind)?;
    let spot = match place {
        MegastructurePlace::Free { x, y } => AddSpot::Space { x, y },
        MegastructurePlace::Body { body } | MegastructurePlace::Beside { body, .. } => {
            AddSpot::Body { body }
        }
    };
    let fit = scenario_megastructure_fits(gd, scenario_spot(spot))
        .into_iter()
        .find(|fit| fit.kind == def.key)
        .map_or(ScenarioFit::NotHere, |fit| fit.fit);
    let on_star = place == MegastructurePlace::Body { body: STAR_BODY };
    let reason = match (fit, place) {
        (ScenarioFit::Point, MegastructurePlace::Free { .. }) => None,
        (ScenarioFit::StarOnly, _) if on_star => None,
        (ScenarioFit::StarOnly, _) => Some(on_the_star(gd, kind)),
        _ => Some(
            Message::new("errors.megastructure.not_in_scenario")
                .arg("name", gd.loc.name_or_readable(kind)),
        ),
    };
    match reason {
        Some(reason) => Err(Refusal::NotAdded {
            kind: def.key.clone(),
            reason,
        }),
        None => Ok(Planned::whole(ruin(system, kind, place))),
    }
}

/// Where in a scenario system `spot` is: the main star, any other body, or empty space.
fn scenario_spot(spot: AddSpot) -> ScenarioSpot {
    match spot {
        AddSpot::Body { body } if body == STAR_BODY => ScenarioSpot::Star,
        AddSpot::Body { .. } => ScenarioSpot::Planet,
        AddSpot::Space { .. } => ScenarioSpot::Space,
    }
}

fn ruin(system: u32, kind: &str, place: MegastructurePlace) -> Op {
    Op::AddMegastructure {
        system,
        spec: NewMegastructure {
            kind: kind.to_owned(),
            at: place.into(),
            ..NewMegastructure::default()
        },
    }
}

/// Why a type that stands round its star is not added in empty space.
fn on_the_star(gd: &GameData, kind: &str) -> Message {
    Message::new("errors.megastructure.on_the_star").arg("name", gd.loc.name_or_readable(kind))
}
