//! Save planets read back as the [`NewBody`] specs that write them: the physical planet only,
//! with its moons placed about it.

use crate::cst::Node;
use crate::document::Document;
use crate::emit::system::{FIXED_NAME_FLAG, MOON_FLAG, RING_FLAG};
use crate::entity::views::EntityKind;
use crate::format::save::added::row;
use crate::format::save::read::asteroid_names;
use crate::format::save::read::bodies::{frame, placement};
use crate::format::save::read::megastructures::check_planet;
use crate::format::save::read::planet_entry::{
    body_is_star, check_segment_stays, label_planet, star_refused,
};
use crate::format::save::{planet_entity, planet_system};
use crate::keys;
use crate::ops::rules::modifiers::{
    MAX_MODIFIER_COPIES, check_days, check_modifier, check_multiplier,
};
use crate::ops::rules::{Form, check_text};
use crate::ops::{
    BodyName, BodyNaming, GivenName, MoonSpec, NewBody, NewModifier, NewMoon, OpError, StarEdit,
};
use crate::projections::name::NameTemplate;
use crate::projections::read;
use crate::session::Session;

/// The bodies of `bodies` as specs, each planet with its moons: see
/// [`Session::copy_bodies`].
pub(crate) fn copy(s: &Session, bodies: &[u32]) -> Result<Vec<NewBody>, OpError> {
    let bodies = normalised_set(s, bodies);
    if bodies.is_empty() {
        return Err(OpError::NoEntries);
    }
    bodies.into_iter().map(|body| copy_one(s, body)).collect()
}

fn copy_one(s: &Session, body: u32) -> Result<NewBody, OpError> {
    let (node, src) = planet_entity(&s.doc, body)?;
    let system = planet_system(&node, src, body)?;
    let stored = frame(s, system)?;
    if body_is_star(s, &stored, body)? {
        return Err(star_refused(&node, src, body, StarEdit::Copy));
    }
    copyable(s, body, &node, src)?;
    let mut spec = spec_of(&s.doc, &node, src, None);
    for moon in stored.iter().filter(|b| b.body.parent == Some(body)) {
        let id = moon.body.id;
        if stored.iter().any(|b| b.body.parent == Some(id)) {
            return Err(OpError::MoonsNotAllowed("errors.what.moon"));
        }
        let (node, src) = planet_entity(&s.doc, id)?;
        copyable(s, id, &node, src)?;
        spec.moons.push(NewMoon {
            spec: moon_spec_of(&s.doc, &node, src),
            at: placement(&stored, &moon.body, Some(body)),
        });
    }
    Ok(spec)
}

/// Refuse a body a copy leaves out: a ring world segment, a megastructure on or around it,
/// and a habitat, whose flags name the megastructure it is.
fn copyable(s: &Session, body: u32, node: &Node, src: &[u8]) -> Result<(), OpError> {
    check_segment_stays(node, src, body)?;
    check_planet(s, body, |_| {
        OpError::MegastructurePlanet(label_planet(s, body))
    })?;
    match read::has_flag(node, src, keys::MEGASTRUCTURE) {
        true => Err(OpError::MegastructurePlanet(label_planet(s, body))),
        false => Ok(()),
    }
}

/// `planets` without repeats, and without a body whose parent, at any depth, is also
/// among them.
pub(crate) fn normalised_set(s: &Session, planets: &[u32]) -> Vec<u32> {
    let mut kept = Vec::new();
    for &planet in planets {
        if !kept.contains(&planet) && !parents(s, planet).iter().any(|p| planets.contains(p)) {
            kept.push(planet);
        }
    }
    kept
}

/// The chain of `moon_of` bodies above `planet`, nearest first.
fn parents(s: &Session, planet: u32) -> Vec<u32> {
    let mut chain = Vec::new();
    let mut at = planet;
    while let Ok((node, src)) = planet_entity(&s.doc, at)
        && let Some(parent) = read::scalar_u32(&node, keys::MOON_OF, src)
        && parent != planet
        && !chain.contains(&parent)
    {
        chain.push(parent);
        at = parent;
    }
    chain
}

/// How a spec names a body named `name`: `None` for a name built from variables, which the
/// add numbers again.
pub(crate) fn body_name(name: NameTemplate) -> Option<BodyName> {
    if !name.variables.is_empty() {
        return None;
    }
    Some(match name.literal {
        true => BodyName::Typed(name.key),
        false => BodyName::Fixed(name.key),
    })
}

/// The spec that adds the body `node` holds back, its moons aside: its class, size, ring,
/// model, landscape, live deposits, modifiers and features, and its name unless it was numbered.
pub(crate) fn spec_of(
    doc: &Document,
    node: &crate::cst::Node,
    src: &[u8],
    moon_of: Option<u32>,
) -> NewBody {
    let flags = read::scalar_u32(node, keys::BINARY_FLAGS, src).unwrap_or(0);
    let name = read::name(node, src);
    let naming = match body_name(name.clone()) {
        _ if asteroid_names::parts(&name).is_some() => BodyNaming::Asteroid,
        Some(name) => BodyNaming::Named(GivenName {
            name,
            fixed: flags & FIXED_NAME_FLAG != 0,
        }),
        None => BodyNaming::Numbered,
    };
    NewBody {
        class: read::text(node, keys::PLANET_CLASS, src),
        size: read::scalar_u32(node, keys::PLANET_SIZE, src).unwrap_or_default(),
        moon_of,
        naming,
        deposits: read::ids(node, keys::DEPOSITS, src)
            .into_iter()
            .filter_map(|id| deposit_kind(doc, id))
            .collect(),
        ring: flags & RING_FLAG != 0 && flags & MOON_FLAG == 0,
        entity: read::scalar_u32(node, keys::ENTITY, src),
        entity_name: read::scalar(node, keys::ENTITY_NAME, src).map(str::to_owned),
        picture: read::scalar(node, keys::PICTURE, src).map(str::to_owned),
        modifiers: read_all(node, src),
        moons: Vec::new(),
    }
}

/// The spec that adds the moon `node` holds back, as [`spec_of`] reads a body: a moon
/// named from the asteroid pool is lettered instead.
pub(crate) fn moon_spec_of(doc: &Document, node: &crate::cst::Node, src: &[u8]) -> MoonSpec {
    let body = spec_of(doc, node, src, None);
    MoonSpec {
        class: body.class,
        size: body.size,
        name: match body.naming {
            BodyNaming::Named(given) => Some(given),
            BodyNaming::Numbered | BodyNaming::Asteroid => None,
        },
        deposits: body.deposits,
        entity: body.entity,
        entity_name: body.entity_name,
        picture: body.picture,
        modifiers: body.modifiers,
    }
}

/// Deposit `id`'s type, when the save holds it live.
fn deposit_kind(doc: &Document, id: u32) -> Option<String> {
    let deposit = row(doc, EntityKind::Deposit.into(), id).ok()??;
    read::scalar(&deposit.node, keys::TYPE, deposit.src).map(str::to_owned)
}

/// The modifier, days and multiplier of a `timed_modifier` item an add can write.
fn timed_item(item: &Node, src: &[u8]) -> Option<(String, i32, Option<f64>)> {
    let modifier = read::text(item, keys::MODIFIER, src);
    let days: i32 = read::text(item, keys::DAYS, src).parse().ok()?;
    let multiplier: Option<f64> = match read::scalar(item, keys::MULTIPLIER, src) {
        Some(multiplier) => Some(multiplier.parse().ok()?),
        None => None,
    };
    check_modifier(&modifier).ok()?;
    check_days(days.into()).ok()?;
    multiplier.map_or(Ok(()), check_multiplier).ok()?;
    Some((modifier, days, multiplier))
}

/// The modifiers and features of planet `node`, as a [`NewBody`] writes them back: a feature
/// pairs with the modifier its name holds after `pm_`, as the game names them, when the
/// planet has that; the others stand alone. What an add refuses is left out: an item it can't
/// write, one past the most copies of a modifier it takes, and a feature's second line.
pub(crate) fn read_all(node: &Node, src: &[u8]) -> Vec<NewModifier> {
    let mut modifiers: Vec<NewModifier> = Vec::new();
    for item in read::timed_items(node, src) {
        let Some((modifier, days, multiplier)) = timed_item(item, src) else {
            continue;
        };
        let same = |m: &&mut NewModifier| m.modifier == modifier && m.multiplier == multiplier;
        match modifiers.iter_mut().find(same) {
            Some(held) if held.days.len() < MAX_MODIFIER_COPIES as usize => held.days.push(days),
            Some(_) => {}
            None => modifiers.push(NewModifier {
                modifier,
                days: vec![days],
                multiplier,
                feature: None,
            }),
        }
    }
    let features = node
        .find_all(keys::PLANET_MODIFIER, src)
        .filter_map(|line| line.scalar_str(src));
    for feature in features {
        let refused = check_text("errors.what.planet_feature", feature, Form::Bare).is_err();
        if refused || (modifiers.iter()).any(|m| m.feature.as_deref() == Some(feature)) {
            continue;
        }
        let named = feature.strip_prefix("pm_").filter(|m| !m.is_empty());
        let named = named.unwrap_or(feature);
        match modifiers
            .iter_mut()
            .find(|m| m.modifier == named && m.feature.is_none())
        {
            Some(held) => held.feature = Some(feature.to_owned()),
            None => modifiers.push(NewModifier {
                modifier: named.to_owned(),
                days: Vec::new(),
                multiplier: None,
                feature: Some(feature.to_owned()),
            }),
        }
    }
    modifiers
}
