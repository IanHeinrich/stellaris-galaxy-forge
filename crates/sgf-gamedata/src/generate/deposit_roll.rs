//! The deposits a body the generator made would plausibly roll, by the install's own
//! rules: each deposit's `potential` and `drop_weight`, the draw counts in the defines,
//! and the galaxy's Resource Abundance.
//!
//! A star gets one draw that is never empty. Any other body the game cannot colonise gets
//! one draw, where `d_null_deposit` means none and every other weight is scaled by the
//! abundance. A habitable world draws as often as the `COLONY_DEPOSITS_*` defines say, is
//! topped up to their minimum, and then gets the minimum blockers and other deposits the
//! defines ask for, drawn only from the deposits flagged `use_for_min_max_adjustments`, as
//! the install's `99_README_DEPOSITS.txt` says. At abundance 0 nothing is rolled.

use crate::GameData;
use crate::condition::{Condition, Subject};
use crate::install::script::Def;
use crate::registries::deposits::DepositDef;
use crate::registries::planet_classes::PlanetClassDef;
use crate::registries::scripted_triggers::ScriptedTriggers;
use crate::rng::Rng;
use crate::weight::Weight;

/// What a habitable world's non-null weights are multiplied by, whatever the setting:
/// fitted to the saves, where habitable worlds roll the same from 0.25x to 5x.
const HABITABLE_FACTOR: f64 = 2.0;
/// What a new, unowned body in a new system has none of: flags, an origin, modifiers,
/// buildings, an owner, a `planet` or `solar_system` scope to ask, free districts.
const NEVER_ON_A_NEW_BODY: [&str; 8] = [
    "has_origin",
    "has_building",
    "has_planet_modifier",
    "exists",
    "owner",
    "planet",
    "solar_system",
    "num_free_districts",
];

/// A body the generator has made.
#[derive(Debug, Clone, Copy)]
pub struct RollBody<'a> {
    pub class: &'a str,
    pub size: u32,
    pub kind: Kind,
}

/// Whether a body is its system's star, a planet or a moon.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Star,
    Planet,
    Moon,
}

/// What the roll reads from a deposit definition.
#[derive(Debug, Clone, PartialEq)]
pub struct DepositRoll {
    /// `is_null = yes`: drawing it means the body gets nothing.
    pub is_null: bool,
    /// `use_for_min_max_adjustments = yes`: the top-ups to the minimum blockers and other
    /// deposits draw only these.
    pub for_minimums: bool,
    pub potential: Option<Condition>,
    pub drop_weight: Weight,
}

impl DepositRoll {
    pub(crate) fn read(def: &Def) -> Self {
        let src = &def.src;
        Self {
            is_null: def.flag("is_null"),
            for_minimums: def.flag("use_for_min_max_adjustments"),
            potential: def
                .node
                .find("potential", src)
                .map(|node| Condition::of_def(node, def)),
            drop_weight: Weight::read(&def.node, "drop_weight", def, 1.0)
                .unwrap_or_else(|| Weight::fixed(1.0)),
        }
    }
}

/// A body the generator has just made, as a deposit's `potential` and `drop_weight` and a
/// planet feature's `potential` and `spawn_chance` judge it: unowned, with no modifier, flag
/// or building yet, primary when it is a star. It stands outside any nebula, since the
/// generator rolls it without asking where its system lies.
pub struct NewBody<'a> {
    pub body: &'a RollBody<'a>,
    /// `None` for a class the install does not define.
    pub class_def: Option<&'a PlanetClassDef>,
    /// The deposits already drawn for it.
    pub deposits: &'a [String],
    pub triggers: &'a ScriptedTriggers,
}

impl<'a> NewBody<'a> {
    pub fn new(gd: &'a GameData, body: &'a RollBody<'a>, deposits: &'a [String]) -> Self {
        Self {
            body,
            class_def: gd.bodies.planet_classes.get(body.class),
            deposits,
            triggers: &gd.scripted_triggers,
        }
    }
}

impl Subject for NewBody<'_> {
    fn leaf(&self, leaf: &Condition) -> Option<bool> {
        let class = self.class_def;
        let body = self.body;
        match leaf {
            Condition::HostDlc(_) => Some(true),
            Condition::StarFlag(_) | Condition::Exists(_) => Some(false),
            Condition::InsideNebula(want) => Some(!want),
            Condition::PlanetClass(key) => Some(body.class == key),
            Condition::Climate(climate) => Some(class?.climate.as_deref() == Some(climate)),
            Condition::Star(want) | Condition::PrimaryStar(want) => {
                Some((body.kind == Kind::Star) == *want)
            }
            Condition::Moon(want) => Some((body.kind == Kind::Moon) == *want),
            Condition::Asteroid(want) => Some(class?.asteroid == *want),
            Condition::Colonizable(want) => Some(class?.colonizable == *want),
            Condition::Size(cmp, n) => Some(cmp.holds(f64::from(body.size), *n)),
            Condition::HasDeposit(key) => Some(self.deposits.iter().any(|d| d == key)),
            Condition::HasModifier(_) | Condition::PlanetFlag(_) => Some(false),
            Condition::Modifiers(cmp, n) => Some(cmp.holds(0.0, *n)),
            Condition::Unknown(_) | Condition::Is(..) | Condition::Scoped(..)
                if NEVER_ON_A_NEW_BODY.contains(&leaf.key()) =>
            {
                Some(false)
            }
            _ => None,
        }
    }

    fn triggers(&self) -> Option<&ScriptedTriggers> {
        Some(self.triggers)
    }
}

/// The deposit keys `body` rolls at `abundance`, the save's `galaxy.resource_abundance`
/// ([`crate::registries::defines::DepositDefines::abundance`] gives the fallback).
/// The same stream gives the same deposits.
pub fn roll_deposits(
    gd: &GameData,
    body: &RollBody<'_>,
    abundance: f64,
    rng: &mut Rng,
) -> Vec<String> {
    roll(gd, body, abundance, rng, true)
}

/// The deposit types the game's roll could place on `body`, which holds `deposits` already:
/// made for a body the game can colonise when it can, and for one it cannot otherwise, whose
/// `potential` holds for it and whose `drop_weight` for it is above zero, in the install's
/// order. The null deposit is left out, and so are a type whose `potential` cannot be judged
/// and a type only events place, which weighs nothing.
pub fn fitting<'a>(
    gd: &'a GameData,
    body: &RollBody<'_>,
    deposits: &[String],
) -> Vec<&'a DepositDef> {
    let class_def = gd.bodies.planet_classes.get(body.class);
    let colonizable = body.kind != Kind::Star && class_def.is_some_and(|c| c.colonizable);
    let subject = NewBody {
        body,
        class_def,
        deposits,
        triggers: &gd.scripted_triggers,
    };
    gd.bodies
        .deposits
        .iter()
        .filter(|d| !d.roll.is_null && d.is_for_colonizable == colonizable)
        .filter(|d| {
            d.roll
                .potential
                .as_ref()
                .is_none_or(|p| p.evaluate(&subject) == Some(true))
        })
        .filter(|d| d.roll.drop_weight.evaluate(&subject) > 0.0)
        .collect()
}

/// As [`roll_deposits`], with `blockers` false for a body its layout writes
/// `deposit_blockers = none`: no blocker is drawn, and the minimum blockers are not topped
/// up.
pub(crate) fn roll(
    gd: &GameData,
    body: &RollBody<'_>,
    abundance: f64,
    rng: &mut Rng,
    blockers: bool,
) -> Vec<String> {
    if abundance <= 0.0 {
        return Vec::new();
    }
    let class_def = gd.bodies.planet_classes.get(body.class);
    let colonizable = body.kind != Kind::Star && class_def.is_some_and(|c| c.colonizable);
    let defines = &gd.bodies.deposit_defines;
    let size = f64::from(body.size);
    let mut roll = Roll {
        gd,
        body,
        class_def,
        colonizable,
        factor: if colonizable {
            HABITABLE_FACTOR
        } else {
            abundance
        },
        blockers,
        have: Vec::new(),
        rng,
    };

    if body.kind == Kind::Star {
        roll.draw(false, Part::Any);
    } else if colonizable {
        for _ in 0..defines.colony.draws(size) {
            roll.draw(true, Part::Any);
        }
        while roll.have.len() < defines.colony.minimum(size) && roll.draw(false, Part::Any) {}
        while (roll.count(true) as f64) < defines.min_blocked && roll.draw(false, Part::Blockers) {}
        while (roll.count(false) as f64) < defines.min_unblocked && roll.draw(false, Part::Others) {
        }
    } else {
        let null = abundance < defines.abundance_max;
        for _ in 0..defines.non_colony.draws(size) {
            roll.draw(null, Part::Any);
        }
    }
    roll.have
}

/// What one draw of the roll is made among.
struct Draw {
    colonizable: bool,
    /// Blockers may be drawn.
    blockers: bool,
    /// The null deposit may be drawn.
    null: bool,
    part: Part,
}

/// Each deposit a draw of `draw`'s kind can give `subject`, with its `drop_weight` for it,
/// before the galaxy's Resource Abundance or the habitable factor scales it, in the install's
/// order. A deposit whose `potential` does not surely hold is left out.
fn weighed<'a>(gd: &'a GameData, subject: &NewBody<'_>, draw: &Draw) -> Vec<(&'a DepositDef, f64)> {
    gd.bodies
        .deposits
        .iter()
        .filter(|d| match d.roll.is_null {
            true => draw.null,
            false => d.is_for_colonizable == draw.colonizable,
        })
        .filter(|d| draw.blockers || !gd.is_blocker(&d.key))
        .filter(|d| match draw.part {
            Part::Any => true,
            Part::Blockers => d.roll.for_minimums && !d.roll.is_null && gd.is_blocker(&d.key),
            Part::Others => d.roll.for_minimums && !d.roll.is_null && !gd.is_blocker(&d.key),
        })
        .filter(|d| {
            d.roll
                .potential
                .as_ref()
                .is_none_or(|p| p.evaluate(subject) == Some(true))
        })
        .map(|d| (d, d.roll.drop_weight.evaluate(subject)))
        .collect()
}

/// What the first draw of `body`'s roll is made among, as [`roll`] makes it with `blockers`:
/// each deposit but the null one, with its weight for the body before any setting scales it.
/// Every draw's weights scale alike, so each one's share of the whole is its chance of being
/// the deposit a draw gives.
pub(crate) fn first_draw<'a>(
    gd: &'a GameData,
    body: &RollBody<'_>,
    blockers: bool,
) -> Vec<(&'a DepositDef, f64)> {
    let class_def = gd.bodies.planet_classes.get(body.class);
    let draw = Draw {
        colonizable: body.kind != Kind::Star && class_def.is_some_and(|c| c.colonizable),
        blockers,
        null: false,
        part: Part::Any,
    };
    let subject = NewBody {
        body,
        class_def,
        deposits: &[],
        triggers: &gd.scripted_triggers,
    };
    weighed(gd, &subject, &draw)
        .into_iter()
        .filter(|(_, weight)| *weight > 0.0)
        .collect()
}

/// What `add_deposit = random` and `add_deposit = random_blocker` add.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RandomDeposit {
    /// A deposit that is no blocker.
    Any,
    Blocker,
}

/// One deposit of the kind `which` names drawn for `body`, which holds `deposits`, from the
/// deposits the game's roll could give it, each as likely as its `drop_weight` for the body
/// (assumed: no game file says how the effect draws). `None` when none fits.
pub(crate) fn draw_one(
    gd: &GameData,
    body: &RollBody<'_>,
    deposits: &[String],
    rng: &mut Rng,
    which: RandomDeposit,
) -> Option<String> {
    let class_def = gd.bodies.planet_classes.get(body.class);
    let blocker = which == RandomDeposit::Blocker;
    let draw = Draw {
        colonizable: body.kind != Kind::Star && class_def.is_some_and(|c| c.colonizable),
        blockers: blocker,
        null: false,
        part: Part::Any,
    };
    let subject = NewBody {
        body,
        class_def,
        deposits,
        triggers: &gd.scripted_triggers,
    };
    let pool: Vec<(&DepositDef, f64)> = weighed(gd, &subject, &draw)
        .into_iter()
        .filter(|(deposit, _)| gd.is_blocker(&deposit.key) == blocker)
        .collect();
    rng.weighted(&pool).map(|deposit| deposit.key.clone())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Part {
    Any,
    Blockers,
    Others,
}

struct Roll<'a> {
    gd: &'a GameData,
    body: &'a RollBody<'a>,
    class_def: Option<&'a PlanetClassDef>,
    colonizable: bool,
    factor: f64,
    /// Blockers may be drawn.
    blockers: bool,
    have: Vec<String>,
    rng: &'a mut Rng,
}

impl<'a> Roll<'a> {
    /// Draw once from the pool; `false` when the pool was empty.
    fn draw(&mut self, null: bool, part: Part) -> bool {
        let pool = self.pool(null, part);
        let Some(deposit) = self.rng.weighted(&pool) else {
            return false;
        };
        if !deposit.roll.is_null {
            self.have.push(deposit.key.clone());
        }
        true
    }

    fn pool(&self, null: bool, part: Part) -> Vec<(&'a DepositDef, f64)> {
        let subject = NewBody {
            body: self.body,
            class_def: self.class_def,
            deposits: &self.have,
            triggers: &self.gd.scripted_triggers,
        };
        let draw = Draw {
            colonizable: self.colonizable,
            blockers: self.blockers,
            null,
            part,
        };
        weighed(self.gd, &subject, &draw)
            .into_iter()
            .filter_map(|(d, weight)| {
                let weight = if d.roll.is_null {
                    weight
                } else {
                    weight * self.factor
                };
                (weight > 0.0).then_some((d, weight))
            })
            .collect()
    }

    /// The deposits drawn so far that are blockers, or that are not.
    fn count(&self, blockers: bool) -> usize {
        self.have
            .iter()
            .filter(|key| self.gd.bodies.deposits.get(key).is_some())
            .filter(|key| self.gd.is_blocker(key) == blockers)
            .count()
    }
}
