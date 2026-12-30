//! What a modifier, flag or variable an op writes must be, whichever writer writes it: one
//! check per rule, each with one error.

use crate::as_u32;
use crate::emit::coord;
use crate::message::Message;
use crate::ops::rules::{Form, check_text};
use crate::ops::{NewModifier, OpError, ScriptVariable, TimedModifier};

/// The most items of one modifier an op adds or removes. The console adds one per
/// `add_modifier`, so a save holds one or two; the bound keeps a hand-typed op from writing
/// thousands.
pub(crate) const MAX_MODIFIER_COPIES: u32 = 16;

/// The furthest from 0 a modifier's multiplier may be. The most a sample save holds is 50.
const MAX_MULTIPLIER: f64 = 1_000_000.0;

/// Refuse a modifier's name that is not an identifier.
pub(crate) fn check_modifier(modifier: &str) -> Result<(), OpError> {
    check_text("errors.what.modifier", modifier, Form::Bare)
}

/// Refuse an item of a timed modifier that lasts 0 days or more than a save can hold. A
/// negative count is written as given; the game keeps -1 for ever.
pub(crate) fn check_days(days: i64) -> Result<(), OpError> {
    match days == 0 || i32::try_from(days).is_err() {
        true => Err(OpError::refused(Message::new("errors.op.modifier_days"))),
        false => Ok(()),
    }
}

pub(crate) fn check_multiplier(multiplier: f64) -> Result<(), OpError> {
    match multiplier.abs() <= MAX_MULTIPLIER {
        true => Ok(()),
        false => Err(OpError::refused(
            Message::new("errors.op.modifier_multiplier").arg("max", coord(MAX_MULTIPLIER)),
        )),
    }
}

/// Refuse a timed modifier whose name or days [`check_modifier`] or [`check_days`] refuse.
pub(crate) fn check_timed(timed: &TimedModifier) -> Result<(), OpError> {
    check_modifier(&timed.modifier)?;
    timed.days.map_or(Ok(()), |days| check_days(days.into()))
}

pub(crate) fn too_many_copies(copies: u32) -> OpError {
    OpError::refused(
        Message::new("errors.op.modifier_copies")
            .arg("n", copies)
            .arg("max", MAX_MODIFIER_COPIES),
    )
}

/// Refuse a modifier added for `days`: more items than [`MAX_MODIFIER_COPIES`], none without
/// a feature, and an item [`check_days`] refuses.
pub(crate) fn check_items(days: &[i32], feature: Option<&str>) -> Result<(), OpError> {
    let count = as_u32(days.len());
    if count > MAX_MODIFIER_COPIES || (count == 0 && feature.is_none()) {
        return Err(too_many_copies(count));
    }
    days.iter().try_for_each(|&days| check_days(days.into()))
}

/// Refuse the modifiers a new body is written with where `AddBodyModifier` would refuse one, and
/// where a modifier with days, or a feature, is listed twice. One modifier with two multipliers
/// is two.
pub(crate) fn check_new(modifiers: &[NewModifier]) -> Result<(), OpError> {
    for new in modifiers {
        check_modifier(&new.modifier)?;
        if let Some(feature) = &new.feature {
            check_text("errors.what.planet_feature", feature, Form::Bare)?;
        }
        check_items(&new.days, new.feature.as_deref())?;
        new.multiplier.map_or(Ok(()), check_multiplier)?;
    }
    let timed: Vec<(&str, Option<f64>)> = modifiers
        .iter()
        .filter(|m| !m.days.is_empty())
        .map(|m| (m.modifier.as_str(), m.multiplier))
        .collect();
    listed_once("errors.what.modifier", &timed, |(m, _)| (*m).to_owned())?;
    let features: Vec<&str> = modifiers
        .iter()
        .filter_map(|m| m.feature.as_deref())
        .collect();
    listed_once("errors.what.planet_feature", &features, |f| (*f).to_owned())
}

/// Refuse `items` when one is listed twice, as `what` ("a flag") with the text
/// `text` gives it.
pub(crate) fn listed_once<T: PartialEq>(
    what: &'static str,
    items: &[T],
    text: impl Fn(&T) -> String,
) -> Result<(), OpError> {
    match items
        .iter()
        .enumerate()
        .find(|(i, item)| items[..*i].contains(item))
    {
        Some((_, item)) => Err(OpError::refused(
            Message::new("errors.op.listed_twice")
                .arg("text", format!("{:?}", text(item)))
                .arg("what", Message::new(what)),
        )),
        None => Ok(()),
    }
}

/// Refuse `flags`, each named `what` in the error, when one is not an identifier or is
/// listed twice.
pub(crate) fn check_flags(what: &'static str, flags: &[String]) -> Result<(), OpError> {
    for flag in flags {
        check_text(what, flag, Form::Bare)?;
    }
    listed_once("errors.what.flag", flags, String::clone)
}

/// Refuse a variable with a name or a value a save cannot hold, and one listed twice.
pub(crate) fn check_variables(variables: &[ScriptVariable]) -> Result<(), OpError> {
    for variable in variables {
        check_text("errors.what.variable", &variable.name, Form::Bare)?;
        if !variable.value.is_finite() {
            return Err(OpError::NotFinite);
        }
    }
    let names: Vec<&str> = variables.iter().map(|v| v.name.as_str()).collect();
    listed_once("errors.what.variable", &names, |name| (*name).to_owned())
}
