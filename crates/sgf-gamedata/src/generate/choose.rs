//! Which layout and star class a roll takes, and the odds of each.

use super::GenerateError;
use crate::GameData;
use crate::generate::layouts::{
    StarSource, generic, layout_stars, odds, plain_initializers, special_initializers, star_source,
    unplaced,
};
use crate::initializers::Initializer;
use crate::registries::star_classes::StarClass;
use crate::rng::Rng;

/// The star classes [`super::generate`] can give a system: each class a plain initializer fixes
/// or draws from its list with odds above zero, in the order the initializers and their
/// lists name them, then each one only generic special layouts make (a black hole, a
/// pulsar), then each one a mod's unplaced layout is made for: a star its events place.
pub fn star_classes(gd: &GameData) -> Vec<String> {
    let listed = plain_initializers(gd)
        .into_iter()
        .chain(generic_specials(gd))
        .flat_map(|init| {
            layout_stars(gd, init)
                .into_iter()
                .map(|star| star.key.as_str())
                .filter(move |class| share(gd, init, class) > 0.0)
        });
    let own = unplaced_specials(gd)
        .into_iter()
        .filter_map(|init| own_star(gd, init));
    let mut classes: Vec<String> = Vec::new();
    for class in listed.chain(own) {
        if !classes.iter().any(|held| held == class) {
            classes.push(class.to_owned());
        }
    }
    classes
}

/// How often [`super::generate`] gives `class`: first as each layout that makes it is drawn for a
/// pick of that class, then as a pick of no class rolls it, which only the plain layouts
/// make. Both are weights, comparable among classes and not shares.
pub fn star_class_odds(gd: &GameData, class: &str) -> (f64, f64) {
    let odds = layouts_for(gd, Some(class))
        .iter()
        .map(|(_, weight)| weight)
        .sum();
    let random_odds = layouts_for(gd, None)
        .iter()
        .map(|(init, weight)| weight * share(gd, init, class))
        .sum();
    (odds, random_odds)
}

/// Every layout a star-class pick of [`super::generate`] can draw, for any class of
/// [`star_classes`]: the plain ones, and the [`generic`] special ones, placed or not, that a
/// class only they make draws from.
pub(crate) fn star_pick_layouts(gd: &GameData) -> Vec<&Initializer> {
    let mut layouts: Vec<&Initializer> = Vec::new();
    for class in star_classes(gd) {
        for (init, _) in layouts_for(gd, Some(&class)) {
            if !layouts.iter().any(|held| held.name == init.name) {
                layouts.push(init);
            }
        }
    }
    layouts
}

/// The layouts a draw is made among, each with its weight: the plain ones, or for a star
/// class, the plain ones that make it, else the generic special ones that do, else the
/// generic unplaced ones made for it ([`own_star`]), evenly whatever odds they write, since
/// only an event places them.
pub(crate) fn layouts_for<'g>(
    gd: &'g GameData,
    star_class: Option<&str>,
) -> Vec<(&'g Initializer, f64)> {
    let weigh = |layouts: Vec<&'g Initializer>| -> Vec<(&'g Initializer, f64)> {
        layouts
            .into_iter()
            .map(|i| {
                let odds = odds(gd, i, None);
                (
                    i,
                    star_class.map_or(odds, |class| odds * share(gd, i, class)),
                )
            })
            .filter(|(_, weight)| *weight > 0.0)
            .collect()
    };
    let plain = weigh(plain_initializers(gd));
    if star_class.is_none() || !plain.is_empty() {
        return plain;
    }
    let placed = weigh(generic_specials(gd));
    if !placed.is_empty() {
        return placed;
    }
    unplaced_specials(gd)
        .into_iter()
        .filter(|init| own_star(gd, init) == star_class)
        .map(|init| (init, 1.0))
        .collect()
}

fn generic_specials(gd: &GameData) -> Vec<&Initializer> {
    special_initializers(gd)
        .into_iter()
        .filter(|init| generic(init) && !unplaced(gd, init))
        .collect()
}

fn unplaced_specials(gd: &GameData) -> Vec<&Initializer> {
    special_initializers(gd)
        .into_iter()
        .filter(|init| generic(init) && unplaced(gd, init))
        .collect()
}

/// The star class `init` is made for: its own `class`, when that is a star class its stars
/// hold and not a list. A layout drawing from a list is a piece of its mod's script.
fn own_star<'g>(gd: &'g GameData, init: &Initializer) -> Option<&'g str> {
    let class = init.class.as_deref()?;
    layout_stars(gd, init)
        .into_iter()
        .map(|star| star.key.as_str())
        .find(|key| *key == class)
}

/// How often `init` gives a system of star class `class`: always for its one class, else
/// the class's odds over those of every class its list can give.
pub(super) fn share(gd: &GameData, init: &Initializer, class: &str) -> f64 {
    let stars = layout_stars(gd, init);
    let Some(star) = stars.iter().find(|star| star.key == class) else {
        return 0.0;
    };
    if init.class.as_deref() == Some(class) || stars.len() == 1 {
        return 1.0;
    }
    let total: f64 = stars.iter().map(|listed| listed.spawn_odds.max(0.0)).sum();
    match total > 0.0 {
        true => star.spawn_odds.max(0.0) / total,
        false => 0.0,
    }
}

/// The layout's fixed star class, or one of those its list can give, drawn by their odds;
/// either as [`layout_stars`] makes it agree with a star written as a class.
pub(super) fn roll_star<'g>(
    gd: &'g GameData,
    init: &Initializer,
    rng: &mut Rng,
) -> Result<&'g StarClass, GenerateError> {
    let key = init.class.as_deref().unwrap_or_default();
    let stars = layout_stars(gd, init);
    let drawn = match star_source(gd, init) {
        StarSource::Fixed(_) => stars.first().copied(),
        StarSource::List(_) => {
            let weighted: Vec<(&StarClass, f64)> = stars
                .into_iter()
                .map(|star| (star, star.spawn_odds))
                .collect();
            rng.weighted(&weighted).copied()
        }
        StarSource::Unknown => return Err(GenerateError::UnknownStar(key.to_owned())),
    };
    drawn.ok_or_else(|| GenerateError::NoStar(key.to_owned()))
}
