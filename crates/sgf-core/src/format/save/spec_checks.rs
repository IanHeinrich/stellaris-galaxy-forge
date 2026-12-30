//! What an add refuses of a spec's contents: a text that would break the save's syntax, a
//! number it can't write, and a body where the writer has no place for one.

use crate::emit::coord;
use crate::format::save::read::megastructures::{BODY_FLAGS, BYPASS_KINDS};
use crate::format::save::read::planet_entry::is_habitat_class;
use crate::format::save::ring_world::is_segment;
use crate::format::save::spec_habitat::habitat_flags;
use crate::format::save::system_spec::{
    BeltSpec, BodyKind, BodySpec, PrimaryName, SpecBody, SpecHabitat, SpecMegastructure,
    SpecMegastructurePlace, SystemSpec,
};
use crate::message::Message;
use crate::ops::rules::bodies::{check_deposit_kind, check_placement, check_radius};
use crate::ops::rules::modifiers::{check_new, check_timed, listed_once};
use crate::ops::rules::{Form, check_name, check_text};
use crate::ops::{
    KeptSection, MegastructureRefusal, NamedAfter, OpError, RefusedStructure, RowName,
};

/// The furthest a body or a belt may be from what it goes round, far past what any system
/// reaches.
const MAX_ORBIT: f64 = 100_000.0;

/// Everything of the spec but where it stands and its lanes.
pub(crate) fn check_contents(spec: &SystemSpec) -> Result<(), OpError> {
    check_name(&spec.name)?;
    check_text("errors.what.star_class", &spec.star_class, Form::Bare)?;
    check_text("errors.what.initializer", &spec.initializer, Form::Bare)?;
    for flag in &spec.flags {
        check_text("errors.what.star_flag", flag, Form::Bare)?;
    }
    if spec.star.kind == BodyKind::Asteroid {
        return Err(OpError::AsteroidNotAllowed("errors.what.the_star"));
    }
    if spec.star.name.is_some() {
        return Err(OpError::refused(Message::new(
            "errors.op.fixed_name_not_allowed.star",
        )));
    }
    if let PrimaryName::Named(given) = &spec.star_name {
        check_name(given.name.text())?;
    }
    check_body(&spec.star)?;
    check_letter(&spec.star, spec.star_name == PrimaryName::Lettered)?;
    check_satellites(&spec.star)?;
    spec.belts.iter().try_for_each(check_belt)?;
    for planet in &spec.planets {
        check_orbiter(planet)?;
        let unnamed_star = planet.kind == BodyKind::Star && planet.name.is_none();
        check_letter(planet, unnamed_star)?;
        match planet.kind {
            BodyKind::Star => check_satellites(planet)?,
            BodyKind::Planet | BodyKind::Asteroid => {
                for moon in &planet.moons {
                    check_letter(moon, false)?;
                    check_moon(moon)?;
                }
            }
        }
    }
    Ok(())
}

/// The planets of `star` and their moons, none of them a star.
fn check_satellites(star: &BodySpec) -> Result<(), OpError> {
    for satellite in &star.moons {
        check_letter(satellite, false)?;
        check_star_parent(satellite)?;
        check_orbiter(satellite)?;
        for moon in &satellite.moons {
            check_letter(moon, false)?;
            check_star_parent(moon)?;
            check_moon(moon)?;
        }
    }
    Ok(())
}

/// Refuse a letter that counts no star, or one on a body that is not `lettered`.
fn check_letter(body: &BodySpec, lettered: bool) -> Result<(), OpError> {
    match body.star_letter {
        Some(letter) if !lettered || !letter.counts() => Err(OpError::refused(
            Message::new("errors.op.star_letter")
                .arg("k", letter.k)
                .arg("n", letter.n),
        )),
        _ => Ok(()),
    }
}

pub(crate) fn check_belt(belt: &BeltSpec) -> Result<(), OpError> {
    check_text("errors.what.belt_type", &belt.kind, Form::Bare)?;
    check_distance(belt.inner_radius)
}

/// Refuse a radius, named `what`, that is not above zero, or is further out than a body may be.
pub(crate) fn check_ring(radius: f64, what: &'static str) -> Result<(), OpError> {
    check_radius(radius, what)?;
    check_distance(radius)
}

fn check_distance(distance: f64) -> Result<(), OpError> {
    if !distance.is_finite() {
        return Err(OpError::NotFinite);
    }
    match distance.abs() <= MAX_ORBIT {
        true => Ok(()),
        false => Err(OpError::refused(
            Message::new("errors.op.orbit_too_far").arg("max", coord(MAX_ORBIT)),
        )),
    }
}

/// The refusal of a name of its own on `what`, the key of the message naming it.
fn fixed_name_refused(what: &'static str) -> OpError {
    OpError::refused(
        Message::new("errors.op.fixed_name_not_allowed").arg("what", Message::new(what)),
    )
}

/// A body about the centre or about a star.
pub(crate) fn check_orbiter(body: &BodySpec) -> Result<(), OpError> {
    check_body(body)?;
    if body.kind == BodyKind::Asteroid && !body.moons.is_empty() {
        return Err(OpError::MoonsNotAllowed("errors.what.asteroid"));
    }
    if body.kind == BodyKind::Asteroid && body.name.is_some() {
        return Err(fixed_name_refused("errors.what.pool_asteroid"));
    }
    Ok(())
}

pub(crate) fn check_moon(moon: &BodySpec) -> Result<(), OpError> {
    if !moon.moons.is_empty() {
        return Err(OpError::MoonsNotAllowed("errors.what.moon"));
    }
    if moon.kind == BodyKind::Asteroid {
        return Err(OpError::AsteroidNotAllowed("errors.what.moon"));
    }
    if moon.ring {
        return Err(OpError::RingNotAllowed("errors.what.moon"));
    }
    check_body(moon)
}

/// No star orbits a star, or a star's planet.
pub(crate) fn check_star_parent(body: &BodySpec) -> Result<(), OpError> {
    match body.kind {
        BodyKind::Star => Err(OpError::refused(Message::new(
            "errors.reason.star_round_star",
        ))),
        BodyKind::Planet | BodyKind::Asteroid => Ok(()),
    }
}

/// One body on its own: its texts, numbers, name and modifiers.
pub(crate) fn check_body(body: &BodySpec) -> Result<(), OpError> {
    check_text("errors.what.planet_class", &body.class, Form::Bare)?;
    if body.size == 0 {
        return Err(OpError::ZeroPlanetSize);
    }
    check_distance(body.orbit)?;
    if !body.angle.is_finite() {
        return Err(OpError::NotFinite);
    }
    for deposit in &body.deposits {
        check_deposit_kind(deposit)?;
    }
    if let Some(given) = &body.name {
        check_name(given.name.text())?;
    }
    if let Some(entity) = &body.entity_name {
        check_text("errors.what.entity_name", entity, Form::Bare)?;
    }
    if let Some(picture) = &body.picture {
        check_text("errors.what.landscape", picture, Form::Bare)?;
    }
    check_new(&body.modifiers)?;
    for flag in &body.flags {
        check_text("errors.what.planet_flag", flag, Form::Bare)?;
    }
    Ok(())
}

/// Refuse a habitat [`crate::ops::Op::AddHabitat`] would refuse wherever the system goes: one round
/// a moon, of another planet's class, at no distance or too far out, with a text that would break
/// the save's syntax or a flag no habitat has.
pub(crate) fn check_habitat(habitat: &SpecHabitat) -> Result<(), OpError> {
    let refuse = |reason| OpError::MegastructureRefused {
        kind: RefusedStructure::Habitat,
        reason: Box::new(MegastructureRefusal::Other(reason)),
    };
    if let SpecBody::Moon { .. } | SpecBody::SatelliteMoon { .. } = habitat.host {
        return Err(refuse(
            Message::new("errors.reason.habitat_round_moon").arg("body", habitat.host.named()),
        ));
    }
    if !is_habitat_class(&habitat.class) {
        return Err(refuse(
            Message::new("errors.reason.not_a_habitat_class").arg("class", &habitat.class),
        ));
    }
    if habitat.size == 0 {
        return Err(OpError::ZeroPlanetSize);
    }
    check_placement(habitat.orbit, habitat.angle)?;
    check_distance(habitat.orbit)?;
    if let Some(entity) = &habitat.entity_name {
        check_text("errors.what.entity_name", entity, Form::Bare)?;
    }
    let known = habitat_flags();
    if let Some(flag) = habitat.flags.iter().find(|flag| !known.contains(flag)) {
        return Err(refuse(
            Message::new("errors.reason.not_a_habitat_flag").arg("flag", flag),
        ));
    }
    listed_once("errors.what.flag", &habitat.flags, String::clone)?;
    habitat
        .deposits
        .iter()
        .try_for_each(|deposit| check_deposit_kind(deposit))?;
    check_new(&habitat.modifiers)?;
    match &habitat.name {
        Some(given) => check_name(given.name.text()),
        None => Ok(()),
    }
}

/// Refuse a kept section of a ring world that [`crate::ops::Op::AddRingWorld`] can't write: one of
/// another planet's class, at no distance or too far out, with a text that would break the save's
/// syntax.
pub(crate) fn check_section(section: &KeptSection) -> Result<(), OpError> {
    if !is_segment(&section.class) {
        return Err(OpError::MegastructureRefused {
            kind: RefusedStructure::RingWorld,
            reason: Box::new(MegastructureRefusal::Other(
                Message::new("errors.reason.not_a_ring_section_class").arg("class", &section.class),
            )),
        });
    }
    check_placement(section.orbit, section.angle)?;
    listed_once("errors.what.flag", &section.flags, String::clone)?;
    check_body(&BodySpec {
        class: section.class.clone(),
        size: section.size,
        orbit: section.orbit,
        angle: section.angle,
        name: section.name.clone(),
        entity_name: section.entity_name.clone(),
        picture: section.picture.clone(),
        flags: section.flags.clone(),
        deposits: section.deposits.clone(),
        modifiers: section.modifiers.clone(),
        ..BodySpec::default()
    })
}

/// Refuse a megastructure [`crate::ops::Op::AddMegastructure`] would refuse wherever the system
/// goes: a text that would break the save's syntax, a point too far out, a body flag no
/// megastructure leaves, a bypass the editor has not tried and a modifier of 0 days.
pub(crate) fn check_structure(row: &SpecMegastructure) -> Result<(), OpError> {
    check_text("errors.what.megastructure_type", &row.kind, Form::Bare)?;
    if let Some(culture) = &row.culture {
        check_text("errors.what.graphical_culture", culture, Form::Bare)?;
    }
    let refuse = |reason| OpError::MegastructureRefused {
        kind: RefusedStructure::Type(row.kind.clone()),
        reason: Box::new(MegastructureRefusal::Other(reason)),
    };
    if let Some(bypass) = &row.bypass
        && !BYPASS_KINDS.contains(&bypass.kind.as_str())
    {
        return Err(refuse(Message::new("errors.reason.add_untested")));
    }
    match &row.name {
        Some(RowName::Built(name)) => {
            check_text("errors.what.name_key", &name.key, Form::Bare)?;
            check_text("errors.what.name_variable", &name.variable, Form::Bare)?;
            if name.after == NamedAfter::Body && row.at.body().is_none() {
                return Err(refuse(Message::new("errors.reason.named_after_nothing")));
            }
        }
        Some(RowName::Own(name)) => check_name(name.text())?,
        None => {}
    }
    let flags = row.at.body_flags();
    let known = |flag: &&String| BODY_FLAGS.contains(&flag.as_str());
    if let Some(flag) = flags.iter().find(|flag| !known(flag)) {
        return Err(refuse(
            Message::new("errors.reason.not_a_megastructure_flag").arg("flag", flag),
        ));
    }
    listed_once("errors.what.flag", flags, String::clone)?;
    if let SpecMegastructurePlace::Beside { x, y, .. } | SpecMegastructurePlace::Free { x, y } =
        row.at
    {
        check_distance(x)?;
        check_distance(y)?;
    }
    row.system_modifiers.iter().try_for_each(check_timed)
}
