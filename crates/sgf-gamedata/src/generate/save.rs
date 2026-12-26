//! The save's side of a rolled system: what a system or body added to a save, or one
//! rolled again, is built from, named after its pool and given its Resource Abundance. And
//! the planet class rules a class change in a save takes from the install.

use serde::{Deserialize, Serialize};
use sgf_core::entity::get_planet_page;
use sgf_core::message::Message;
use sgf_core::ops::rules::added_statement;
use sgf_core::ops::{
    BULK_ADD_CAP, BodyName, BodyNaming, ClassChange, GivenName, LaneEnd, NewBody, Op, OpError,
    PlanetClassRule, SystemAdd, SystemSpec,
};
use sgf_core::session::Session;
use sgf_core::views::{ErrorKind, OrbitPlacement, SgfError};
use ts_rs::TS;

use super::cluster::statements_op;
use super::megastructure::{culture, owner};
use super::{
    BLACK_HOLE, BodyRoll, GenerateError, generate, generate_built, generate_stars,
    layout_system_for, roll_body,
};
use crate::GameData;
use crate::construction::spawned::built_model;
use crate::generate::layouts::{Eligibility, SaveFacts, eligibility, runs_scripts, star_blocks};
use crate::generate::menu::menu_initializers;
use crate::generate::multi_star::file_star_class;
use crate::generate::naming::NameDraw;
use crate::rng::Rng;

/// Separates the seeds of the systems added together from the seed they are rolled from.
const SHAPE_STREAM: u64 = 0x7368_6170;

/// Settle the name of a system rolled from `seed` for `session`'s save. A layout's fixed
/// system name gives way to `fallback`, a name from the pool, when a system of the save
/// already holds it. A black hole with no fixed name takes one of the install's black hole
/// names no system of the save holds, as the game names its black holes, and keeps its
/// name when none is left.
pub fn settle_name(
    session: &Session,
    gd: &GameData,
    spec: &mut SystemSpec,
    fallback: &str,
    seed: u64,
) {
    settle_in(&mut NameDraw::new(session), gd, spec, fallback, seed);
}

/// [`settle_name`] with the names `draw` has given out held as well, and the settled name
/// taken from it.
fn settle_in(draw: &mut NameDraw, gd: &GameData, spec: &mut SystemSpec, fallback: &str, seed: u64) {
    let fixed = gd
        .initializers
        .get(&spec.initializer)
        .and_then(|init| init.display_name.as_deref());
    let black_hole = gd
        .star_classes
        .get(&spec.star_class)
        .is_some_and(|class| class.class == BLACK_HOLE);
    if fixed == Some(spec.name.as_str()) {
        if draw.holds(&spec.name) {
            spec.name = fallback.to_owned();
        }
    } else if black_hole && let Some(name) = draw.black_hole(gd, seed) {
        spec.name = name;
    }
    draw.take(&spec.name);
}

/// What a system added to a save, or one rolled again, is built from, as the app asks for it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum SystemPick {
    /// Any system the plain layouts draw, at their odds.
    Random,
    /// Rolled around this star class.
    Class { star_class: String },
    /// A random binary, trinary or quaternary, drawn among the plain layouts of that many stars.
    Stars {
        #[ts(type = "2 | 3 | 4")]
        count: StarCount,
    },
    /// Built in the plain layout `layout` with `stars` in its star slots, in order, filed
    /// under `star_class` when given, with planets rolled about them when `planets`.
    Built {
        layout: String,
        stars: Vec<String>,
        star_class: Option<String>,
        planets: bool,
    },
    /// Built from this plain or special layout, as the Special menu builds it.
    Layout { layout: String },
    /// Only when rolling an added system again: as it is now, as [`Pick::same`] reads it.
    Same,
}

/// How many stars a random multi-star system has: two to four.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "u8", into = "u8")]
pub struct StarCount(u8);

impl TryFrom<u8> for StarCount {
    type Error = String;

    fn try_from(count: u8) -> Result<Self, String> {
        match count {
            2..=4 => Ok(Self(count)),
            n => Err(format!("a random system has 2 to 4 stars, not {n}")),
        }
    }
}

impl From<StarCount> for u8 {
    fn from(count: StarCount) -> Self {
        count.0
    }
}

impl SystemPick {
    /// The pick an add of a new system makes. Refused for [`SystemPick::Same`], which only
    /// a system rolled again has.
    pub fn for_add(self) -> Result<Pick, ForSaveError> {
        match self {
            Self::Random => Ok(Pick::Random(None)),
            Self::Class { star_class } => Ok(Pick::Random(Some(star_class))),
            Self::Stars { count } => Ok(Pick::Stars(usize::from(count.0))),
            Self::Built {
                layout,
                stars,
                star_class,
                planets,
            } => Ok(Pick::Built(BuiltSystem {
                layout,
                stars,
                star_class,
                planets,
            })),
            Self::Layout { layout } => Ok(Pick::Layout(layout)),
            Self::Same => Err(ForSaveError::SameForNew),
        }
    }

    /// The pick that rolls the added system `system` of `session`'s save again.
    pub fn for_reroll(
        self,
        gd: &GameData,
        session: &Session,
        system: u32,
    ) -> Result<Pick, ForSaveError> {
        match self {
            Self::Same => Pick::same(gd, session, system),
            pick => pick.for_add(),
        }
    }
}

/// What a system added to a save is built from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Pick {
    /// Rolled from the plain layouts, around the star class when one is given.
    Random(Option<String>),
    /// Built from this plain or special layout.
    Layout(String),
    /// Built from a plain layout with the stars chosen for it.
    Built(BuiltSystem),
    /// Rolled from the plain layouts that place this many stars: a random binary or trinary.
    Stars(usize),
}

/// A binary or trinary the builder makes, as [`generate_built`] builds it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BuiltSystem {
    /// A plain layout with as many `class = star` blocks as `stars`.
    pub layout: String,
    /// The planet class of each star, in the order the layout places them.
    pub stars: Vec<String>,
    /// The star class the system is filed under; the one [`file_star_class`] gives when
    /// `None`.
    ///
    /// [`file_star_class`]: crate::generate::multi_star::file_star_class
    pub star_class: Option<String>,
    /// Planets are rolled about the stars; without, the system holds its stars alone.
    pub planets: bool,
}

/// Why no system could be built for a save.
#[derive(Debug, thiserror::Error)]
pub enum ForSaveError {
    NoNames,
    NoSystem(u32),
    UnknownCluster(String),
    SameForNew,
    Generate(#[from] GenerateError),
    Refused(#[from] OpError),
}

impl ForSaveError {
    /// Why no system could be built, as the player reads it; `Display` is its English.
    pub fn message(&self) -> Message {
        match self {
            Self::NoNames => Message::new("errors.for_save.no_names"),
            Self::NoSystem(id) => {
                Message::new("errors.op.unknown_system").arg("system", id.to_string())
            }
            Self::UnknownCluster(cluster) => {
                Message::new("errors.for_save.unknown_cluster").arg("cluster", cluster)
            }
            Self::SameForNew => Message::new("errors.for_save.same_for_new"),
            Self::Generate(e) => e.message(),
            Self::Refused(e) => e.message(),
        }
    }
}

impl std::fmt::Display for ForSaveError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.message().fmt(f)
    }
}

impl From<ForSaveError> for SgfError {
    fn from(e: ForSaveError) -> Self {
        match e {
            ForSaveError::NoSystem(id) => {
                Self::not_found(Message::new("core.entity_hash.system").arg("id", id.to_string()))
            }
            ForSaveError::Refused(e) => e.into(),
            e => Self::new(ErrorKind::Op, e.message()),
        }
    }
}

impl Pick {
    /// How the added system `system` of `session`'s save is rolled again: from its own
    /// layout when `keep_special` and the Special menu offers that layout, else at random
    /// around `star_class`, or any class without one.
    pub fn of_added(
        session: &Session,
        gd: &GameData,
        system: u32,
        keep_special: bool,
        star_class: Option<String>,
    ) -> Result<Self, ForSaveError> {
        let node = session
            .system(system)
            .ok_or(ForSaveError::NoSystem(system))?;
        let special = keep_special
            && menu_initializers(gd)
                .iter()
                .any(|init| init.name == node.initializer);
        Ok(match special {
            true => Self::Layout(node.initializer.clone()),
            false => Self::Random(star_class),
        })
    }

    /// How the added system `system` of `session`'s save is rolled again as it is: from its own
    /// layout when the Special menu offers it; built again from its own plain layout of several
    /// stars with its star bodies' classes in order, filed under its star class when the rule
    /// would file them otherwise, and with planets when it holds any body that is no star; else
    /// at random around its star class.
    pub fn same(gd: &GameData, session: &Session, system: u32) -> Result<Self, ForSaveError> {
        let node = session
            .system(system)
            .ok_or(ForSaveError::NoSystem(system))?;
        let layout = &node.initializer;
        if menu_initializers(gd)
            .iter()
            .any(|init| init.name == *layout)
        {
            return Ok(Self::Layout(layout.clone()));
        }
        let built = gd.initializers.get(layout).is_some_and(|init| {
            eligibility(gd, init) == Eligibility::Plain && star_blocks(init) > 1
        });
        if !built {
            return Ok(Self::Random(Some(node.star_class.clone())));
        }
        let bodies = node.bodies.as_deref().unwrap_or_default();
        let star = |class: &str| gd.planet_classes.get(class).is_some_and(|c| c.star);
        let stars: Vec<String> = bodies
            .iter()
            .filter(|body| star(&body.class))
            .map(|body| body.class.clone())
            .collect();
        let filed = file_star_class(gd, &stars, None)
            .ok()
            .map(|filed| filed.class);
        Ok(Self::Built(BuiltSystem {
            layout: layout.clone(),
            star_class: (filed.as_deref() != Some(node.star_class.as_str()))
                .then(|| node.star_class.clone()),
            planets: bodies.iter().any(|body| !star(&body.class)),
            stars,
        }))
    }

    /// The system this pick gives for `session`'s save, named `name` at `at`: its deposits
    /// at the Resource Abundance the save was set up with, and a layout's DLC branches as
    /// the save was played.
    pub fn spec(
        &self,
        gd: &GameData,
        session: &Session,
        seed: u64,
        name: &str,
        at: (f64, f64),
    ) -> Result<SystemSpec, GenerateError> {
        self.system(gd, session, seed, name, at).map(|add| add.spec)
    }

    /// [`Self::spec`] with what a layout's script plants beside its bodies, which a random
    /// pick, drawn from the plain layouts, never has.
    pub fn system(
        &self,
        gd: &GameData,
        session: &Session,
        seed: u64,
        name: &str,
        at: (f64, f64),
    ) -> Result<SystemAdd, GenerateError> {
        let abundance = gd.deposit_defines.abundance(session.resource_abundance());
        match self {
            Self::Random(class) => {
                generate(gd, seed, name, at, class.as_deref(), abundance).map(SystemAdd::from)
            }
            Self::Layout(layout) => layout_system_for(
                gd,
                &SaveFacts::read(session),
                seed,
                name,
                at,
                layout,
                abundance,
            ),
            Self::Built(built) => {
                generate_built(gd, seed, name, at, built, abundance).map(|(add, _)| add)
            }
            Self::Stars(stars) => generate_stars(gd, seed, name, at, *stars, abundance),
        }
    }
}

/// A system for `session`'s save at `at` from `seed`, as `pick` gives it, named from the
/// save's pool of unused star names and then as [`settle_name`] settles it.
pub fn for_save(
    gd: &GameData,
    session: &Session,
    seed: u64,
    at: (f64, f64),
    pick: &Pick,
) -> Result<SystemSpec, ForSaveError> {
    roll(gd, session, &mut NameDraw::new(session), seed, at, pick).map(|add| add.spec)
}

/// The op that adds a system of the layout `layout` to `session`'s document at `at` from
/// `seed`, joined by a lane to each of the systems the document holds in `joins`. In a save,
/// it is named as [`for_save`] names it, with what the layout's script plants beside its
/// bodies: [`SaveQueries::add_systems_op`] for that one system, writing its anomalies and dig
/// sites only with `extras`, and its planet flags and global event targets whatever it says.
/// In a document whose systems run their own script, it is an [`Op::AddSystem`] naming the
/// layout as its initializer, which the game runs, and `extras` says nothing; with joins, it
/// is [`statements_op`]'s, described as a statement's add with its lanes. Refused with nothing
/// applied for a join naming no system, a layout the install does not define, and as a save
/// refuses its queries.
///
/// [`SaveQueries::add_systems_op`]: sgf_core::session::SaveQueries::add_systems_op
/// [`statements_op`]: super::cluster::statements_op
pub fn special_op(
    gd: &GameData,
    session: &Session,
    seed: u64,
    at: (f64, f64),
    layout: &str,
    extras: bool,
    joins: &[u32],
) -> Result<Op, ForSaveError> {
    if !runs_scripts(session) {
        let pick = Pick::Layout(layout.to_owned());
        return joined_op(gd, session, seed, at, &pick, extras, joins);
    }
    if gd.initializers.get(layout).is_none() {
        return Err(GenerateError::UnknownLayout(layout.to_owned()).into());
    }
    if joins.is_empty() {
        return Ok(Op::AddSystem {
            system: None,
            x: at.0,
            y: at.1,
            name: None,
            initializer: Some(layout.to_owned()),
            spawn_weight: None,
            spawn_script: None,
        });
    }
    let id = session.next_system_ids(1)?[0];
    let description = added_statement(id, at, joins.len());
    let joins: Vec<(usize, u32)> = joins.iter().map(|&system| (0, system)).collect();
    statements_op(
        session,
        &[(layout.to_owned(), at)],
        &[],
        &joins,
        description,
    )
}

/// The op that adds the system `pick` gives to `session`'s save at `at` from `seed`, with what
/// its layout's script plants beside its bodies, writing the anomalies and dig sites only with
/// `extras`, joined by a lane to each of the systems the save holds in `joins`, as one step.
/// Named from the save's pool. Refused with nothing applied as [`pick_op`] refuses.
pub fn joined_op(
    gd: &GameData,
    session: &Session,
    seed: u64,
    at: (f64, f64),
    pick: &Pick,
    extras: bool,
    joins: &[u32],
) -> Result<Op, ForSaveError> {
    let lanes: Vec<(LaneEnd, LaneEnd)> = joins
        .iter()
        .map(|&system| (LaneEnd::New { index: 0 }, LaneEnd::Held { system }))
        .collect();
    pick_op(gd, session, seed, at, pick, extras, None, &lanes)
}

/// The op that adds the system `pick` gives to `session`'s save at `at` from `seed`, as
/// [`SaveQueries::add_systems_op`] writes that one system with `lanes` laid between it,
/// `LaneEnd::New { index: 0 }`, and the systems the save holds: what its layout's script
/// plants beside its bodies, the anomalies and dig sites only with `extras`. It is named
/// `name` when given, else from the save's pool. Refused with nothing applied for a document
/// other than a save, whose systems name their initializers, as the pick's roll refuses, and
/// for a lane naming no system.
///
/// [`SaveQueries::add_systems_op`]: sgf_core::session::SaveQueries::add_systems_op
#[allow(clippy::too_many_arguments)]
pub fn pick_op(
    gd: &GameData,
    session: &Session,
    seed: u64,
    at: (f64, f64),
    pick: &Pick,
    extras: bool,
    name: Option<&str>,
    lanes: &[(LaneEnd, LaneEnd)],
) -> Result<Op, ForSaveError> {
    let save = session.save("errors.doing.add_system")?;
    let add = match name {
        Some(name) => pick.system(gd, session, seed, name, at)?,
        None => roll(gd, session, &mut NameDraw::new(session), seed, at, pick)?,
    };
    Ok(save.add_systems_op(vec![add], lanes, extras, None)?)
}

/// A system asked of [`for_save_many`]: what it is built from, and where it stands.
#[derive(Debug, Clone, PartialEq)]
pub struct PickAt {
    pub pick: Pick,
    pub at: (f64, f64),
}

impl From<&SystemAsk> for PickAt {
    /// A system rolled around the ask's star class.
    fn from(ask: &SystemAsk) -> Self {
        Self {
            pick: Pick::Random(Some(ask.star_class.clone())),
            at: (ask.x, ask.y),
        }
    }
}

/// A system for `session`'s save at each of `asks`, as its pick gives it, from a seed of its
/// own drawn from `seed`, and named from one draw so that no two share a name, with what a
/// layout's script plants beside its bodies. Refused with [`ForSaveError::NoNames`] when the
/// names run out before the asks do.
pub fn for_save_many(
    gd: &GameData,
    session: &Session,
    seed: u64,
    asks: &[PickAt],
) -> Result<Vec<SystemAdd>, ForSaveError> {
    let mut seeds = Rng::new(seed ^ SHAPE_STREAM);
    let mut draw = NameDraw::new(session);
    asks.iter()
        .map(|ask| roll(gd, session, &mut draw, seeds.next_u64(), ask.at, &ask.pick))
        .collect()
}

/// The op that adds the systems [`for_save_many`] rolls for `asks` to `session`'s save, with
/// `lanes` between them and the systems it holds, as one step described as `description`.
/// Refused with nothing applied as [`SaveQueries::add_systems_op`] refuses, and over its cap
/// before any system is rolled.
///
/// [`SaveQueries::add_systems_op`]: sgf_core::session::SaveQueries::add_systems_op
pub fn systems_op(
    gd: &GameData,
    session: &Session,
    seed: u64,
    asks: &[SystemAsk],
    lanes: &[(LaneEnd, LaneEnd)],
    description: Message,
) -> Result<Op, ForSaveError> {
    let save = session.save("errors.doing.add_systems")?;
    if asks.len() > BULK_ADD_CAP {
        return Err(OpError::TooManySystems {
            count: asks.len(),
            cap: BULK_ADD_CAP,
        }
        .into());
    }
    let asks: Vec<PickAt> = asks.iter().map(PickAt::from).collect();
    let systems = for_save_many(gd, session, seed, &asks)?;
    Ok(save.add_systems_op(systems, lanes, false, Some(description))?)
}

/// A system for `session`'s save at `at` from `seed`, as `pick` gives it, named from `draw`
/// and then as [`settle_in`] settles it. A drawn name the settled one replaces goes back to
/// `draw`.
fn roll(
    gd: &GameData,
    session: &Session,
    draw: &mut NameDraw,
    seed: u64,
    at: (f64, f64),
    pick: &Pick,
) -> Result<SystemAdd, ForSaveError> {
    let name = draw.system(gd, seed).ok_or(ForSaveError::NoNames)?;
    let mut add = pick.system(gd, session, seed, &name, at)?;
    settle_in(draw, gd, &mut add.spec, &name, seed);
    if add.spec.name != name {
        draw.give_back(&name);
    }
    Ok(add)
}

/// A system asked of a bulk add to a save: where it stands and its star class.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SystemAsk {
    pub x: f64,
    pub y: f64,
    pub star_class: String,
}

/// A body asked of a save's system: what is fixed of it, the rest drawn by the roll.
#[derive(Debug, Clone, PartialEq)]
pub struct BodyAsk {
    pub system: u32,
    /// The planet it is a moon of; a planet when `None`.
    pub parent: Option<u32>,
    /// Drawn at its orbit when `None`.
    pub class: Option<String>,
    /// Drawn from its class's range when `None`.
    pub size: Option<u32>,
    /// Where it stands from what it orbits.
    pub at: OrbitPlacement,
    /// Named as the game names a new body when `None`.
    pub name: Option<String>,
}

/// The `AddBody` that adds `ask` to `session`'s save, rolled from `seed` as [`roll_body`]
/// rolls a body about the system's star at the save's Resource Abundance: a moon banded by how
/// far its planet stands from the star, else a planet banded by its own radius.
pub fn body_for_save(
    gd: &GameData,
    session: &Session,
    seed: u64,
    ask: BodyAsk,
) -> Result<Op, ForSaveError> {
    let node = session
        .system(ask.system)
        .ok_or(ForSaveError::NoSystem(ask.system))?;
    let radius = ask.at.radius;
    let orbit = match ask.parent {
        Some(parent) => standing(session, ask.system, parent).unwrap_or(radius),
        None => radius,
    };
    let roll = BodyRoll {
        star_class: &node.star_class,
        class: ask.class.as_deref(),
        size: ask.size,
        moon: ask.parent.is_some(),
        orbit,
        abundance: gd.deposit_defines.abundance(session.resource_abundance()),
    };
    let body = roll_body(gd, seed, &roll)?;
    Ok(Op::AddBody {
        system: ask.system,
        spec: NewBody {
            class: body.class,
            size: body.size,
            moon_of: ask.parent,
            naming: ask.name.map_or(BodyNaming::Numbered, |name| {
                BodyNaming::Named(GivenName {
                    name: BodyName::Typed(name),
                    fixed: false,
                })
            }),
            deposits: body.deposits,
            ring: body.ring,
            ..NewBody::default()
        },
        at: ask.at,
    })
}

/// Why a planet class change could not take the install's rules.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ClassRulesError {
    NoGameData,
    NoClass(String),
}

impl ClassRulesError {
    /// The failure as the player reads it; `Display` is its English.
    pub fn message(&self) -> Message {
        match self {
            Self::NoGameData => Message::new("errors.no_game_data")
                .arg("action", Message::new("errors.action.change_planet_class")),
            Self::NoClass(class) => Message::new("errors.no_planet_class").arg("class", class),
        }
    }
}

impl std::fmt::Display for ClassRulesError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.message().fmt(f)
    }
}

impl From<ClassRulesError> for SgfError {
    fn from(e: ClassRulesError) -> Self {
        match e {
            ClassRulesError::NoGameData => {
                Self::no_game_data(Message::new("errors.action.change_planet_class"))
            }
            e => Self::new(ErrorKind::Op, e.message()),
        }
    }
}

impl GameData {
    /// `op`, an edit to `session`'s save, with the rules of every planet class change in it, the
    /// district changes and the model read from `gd`, whatever the caller sent: the core takes
    /// them as given, and only the install knows them. An op that changes no class passes through
    /// without game data.
    pub fn with_class_rules(
        gd: Option<&Self>,
        session: &Session,
        op: Op,
    ) -> Result<Op, ClassRulesError> {
        match op {
            Op::SetBodyClass { body, from, to, .. } => {
                let gd = gd.ok_or(ClassRulesError::NoGameData)?;
                let rule = |given: &PlanetClassRule| {
                    gd.planet_class_rule(&given.class)
                        .ok_or_else(|| ClassRulesError::NoClass(given.class.clone()))
                };
                let (from, to) = (rule(&from)?, rule(&to)?);
                Ok(Op::SetBodyClass {
                    body,
                    districts: gd.district_changes(&from.class, &to.class),
                    model: model_built(gd, session, body, &to),
                    from,
                    to,
                })
            }
            Op::Batch { description, ops } => Ok(Op::Batch {
                description,
                ops: ops
                    .into_iter()
                    .map(|op| Self::with_class_rules(gd, session, op))
                    .collect::<Result<_, _>>()?,
            }),
            op => Ok(op),
        }
    }
}

/// The model planet `body` takes as the built world `to`: the one the game would name as the
/// planet's owner built it, or its system's owner for a planet with none.
fn model_built(
    gd: &GameData,
    session: &Session,
    body: u32,
    to: &PlanetClassRule,
) -> Option<String> {
    if !matches!(to.change, ClassChange::Structure(_)) {
        return None;
    }
    let planet = get_planet_page(session.doc(), body).ok()?;
    let owner = planet.owner.or_else(|| owner(session, planet.system?));
    built_model(gd, &to.class, culture(session, owner).as_deref())
}

/// How far planet `id` of `system` stands from the system's centre.
fn standing(session: &Session, system: u32, id: u32) -> Option<f64> {
    let details = session.details().ok()?;
    let planet = details.raw(system)?.planets.iter().find(|p| p.id == id)?;
    planet.at.map(|(x, y)| x.hypot(y)).or(planet.orbit)
}

/// The system `system` of `session`'s save rolled again from `seed` as `pick`, keeping its
/// name and position.
pub fn reroll(
    gd: &GameData,
    session: &Session,
    seed: u64,
    system: u32,
    pick: &Pick,
) -> Result<SystemSpec, ForSaveError> {
    let node = session
        .system(system)
        .ok_or(ForSaveError::NoSystem(system))?;
    let (name, at) = (node.name.key.clone(), (node.x, node.y));
    let mut spec = pick.spec(gd, session, seed, &name, at)?;
    spec.name = name;
    Ok(spec)
}

/// The systems among `ids` that were added to `session`'s save since it was opened, which
/// are the only ones a save can delete, each once and in id order.
pub fn added_among(session: &Session, ids: impl IntoIterator<Item = u32>) -> Vec<u32> {
    let added: std::collections::BTreeSet<u32> = ids
        .into_iter()
        .filter(|&id| session.system(id).is_some_and(|s| s.added))
        .collect();
    added.into_iter().collect()
}
