//! What finishing a megastructure does to the shape of its system, read from the install:
//! the rows and planets it spawns, what it removes, and the flags it sets on the system and
//! on the body it stands at.
//!
//! The walk runs the type's build chain from the first stage, as [`super::read`] does, with
//! the structure's row standing at its body. Each row a stage spawns becomes a section, and
//! each section is then taken to the stage the [`Plan`] chooses for it. Unlike the effects
//! [`super::Construction`] keeps, a layout is run rather than recorded: an `if` is judged
//! against the flags set so far, so a ring world's habitable sections are named in the order
//! they are finished, as the game names them.
//!
//! Angles are game angles, which run from save angle 180 ([`Orbit::save_angle`]).

mod effects;
mod judge;
mod planets;
mod rows;
mod run;

use std::collections::{BTreeMap, BTreeSet};

use sgf_core::placements::editor_angle;

use crate::GameData;
use run::{Row, State};

pub use planets::CLEARING_NOOPS;

/// The stage a section is taken to.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum SectionStage {
    /// The row stays as it was spawned: a ring world's frame quadrant.
    #[default]
    Spawned,
    /// Every stage that upgrades the row is built in turn: a finished quadrant.
    Built,
    /// The type's ruin stands in the row's place.
    Ruined,
    /// The type's ruin stands in its place and is then built as [`Self::Built`] builds.
    Restored,
    /// The row is ruined by the game's `set_ruined_megastructure`: a damaged quadrant.
    Damaged,
}

/// What a layout is walked for.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Plan {
    /// The structure stands at a star.
    pub on_star: bool,
    /// The stage each section is taken to, in the order its row was spawned. A section past
    /// the end stays as spawned.
    pub sections: Vec<SectionStage>,
    /// The graphical culture of the structure's owner, which a condition or a `switch` on
    /// `graphical_culture` reads; `None` when it has none.
    pub culture: Option<String>,
    /// The flags the system holds already, which `has_star_flag` finds set: the
    /// `ring_01` to `ring_04` of a ring world standing there, which the next ring's habitable
    /// sections are named after.
    pub held_flags: Vec<String>,
}

/// What finishing a type leaves in its system.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SystemLayout {
    /// The structure's own row, when the last stage leaves it standing.
    pub row: Option<LaidRow>,
    /// Each row the structure spawned, in spawn order.
    pub sections: Vec<Section>,
    /// Each planet spawned, in spawn order.
    pub planets: Vec<LaidPlanet>,
    /// The system flags set and not removed again, in the order they were set.
    pub system_flags: Vec<String>,
    /// The system variables the walk set and could follow, by name, with their last value.
    pub system_variables: Vec<(String, f64)>,
    /// The planet flags set on the body the structure stands at.
    pub host_flags: Vec<LaidFlag>,
    /// Every planet that is not a star is removed.
    pub cleared: bool,
    /// Every asteroid belt is removed.
    pub belts_cleared: bool,
    /// Every moon of the body the structure stands at is removed.
    pub host_moons_removed: bool,
    /// What the walk read and does not lay out, as the script says it.
    pub unfollowed: Vec<String>,
}

/// A row the structure spawned.
#[derive(Debug, Clone, PartialEq)]
pub struct Section {
    /// Where the row was spawned.
    pub at: Orbit,
    /// The row standing there at the end, `None` when a stage removed it.
    pub row: Option<LaidRow>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidRow {
    pub kind: String,
    pub at: Orbit,
    /// The name key, such as `NAME_Ring_Section_A`.
    pub name: Option<String>,
    /// The variable of the name that the system's name fills in, such as
    /// `prevprev.GetName`.
    pub system_name: Option<String>,
    /// The row takes the structure's owner.
    pub owned: bool,
    /// The row takes the structure's graphical culture.
    pub cultured: bool,
    /// A graphical culture of the row's own in place of the structure's, such as the
    /// `mammalian_01` Gigastructural Engineering gives a ring of any other culture.
    pub culture: Option<String>,
    /// The row's `planet` is the body the structure stands at.
    pub on_host: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidPlanet {
    pub class: String,
    /// The spawn's `size`, or the class's when the class has one size; `None` when the game
    /// rolls it.
    pub size: Option<u32>,
    pub at: Orbit,
    /// The section whose stage spawned it, by index in [`SystemLayout::sections`].
    pub section: Option<usize>,
    pub name: Option<LaidName>,
    pub model: Option<LaidModel>,
    /// Its planet flags, `set_carrier_flag`'s among them.
    pub flags: Vec<LaidFlag>,
    /// `trigger_megastructure_icon = yes`.
    pub megastructure_icon: bool,
    /// Each `add_modifier` with its days, `-1` for one with no end, in the order added.
    pub modifiers: Vec<(String, i32)>,
    /// What the walk listed in [`SystemLayout::unfollowed`] while it ran the planet's own
    /// `init_effect`.
    pub unfollowed: Vec<String>,
}

/// A point in polar game coordinates, round the system's centre or round the body the
/// structure stands at.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Orbit {
    pub around: Around,
    /// Game degrees, from 0 up to 360.
    pub angle: f64,
    pub distance: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Around {
    Centre,
    /// The body the structure stands at, which the planet orbits as a moon.
    Host,
}

impl Orbit {
    pub(super) fn new(around: Around, angle: f64, distance: f64) -> Self {
        Self {
            around,
            angle: angle.rem_euclid(360.0),
            distance,
        }
    }

    /// The angle as the save has it, `atan2(y, x)` of the point in degrees from 0 up to 360.
    pub fn save_angle(&self) -> f64 {
        editor_angle(self.angle)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidName {
    pub key: String,
    /// What the name's `variable_string` fills in, as its `\[…]` names them, such as
    /// `prev.solar_system.GetName`.
    pub variables: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidModel {
    /// The model without a culture prefix.
    pub entity: String,
    /// The model takes the structure's graphical culture as its prefix.
    pub cultured: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidFlag {
    pub flag: String,
    /// `flag@scope`: the id of what the scope names follows the flag's name.
    pub id_of: Option<IdOf>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IdOf {
    /// A planet of the layout, by index in [`SystemLayout::planets`].
    Planet(usize),
    Owner,
}

/// What finishing type `key` leaves in its system when the sections are taken to `plan`'s
/// stages; `None` when the install has no such type.
pub fn lay_out(gd: &GameData, key: &str, plan: &Plan) -> Option<SystemLayout> {
    let chain = gd.structures.megastructures.chain(key);
    let first = chain.first()?;
    let mut state = State {
        gd,
        on_star: plan.on_star,
        culture: plan.culture.clone(),
        held_flags: plan.held_flags.iter().cloned().collect(),
        variables: BTreeMap::new(),
        rows: vec![Row {
            laid: LaidRow {
                kind: first.key.clone(),
                at: Orbit::new(Around::Host, 0.0, 0.0),
                name: None,
                system_name: None,
                owned: true,
                cultured: true,
                culture: None,
                on_host: true,
            },
            standing: true,
        }],
        sections: Vec::new(),
        section: None,
        planets: Vec::new(),
        system_flags: Vec::new(),
        host_flags: Vec::new(),
        targets: BTreeMap::new(),
        written_flags: BTreeSet::new(),
        cleared: false,
        belts_cleared: false,
        host_moons_removed: false,
        unfollowed: Vec::new(),
    };
    for (at, stage) in chain.iter().enumerate() {
        if !state.rows[0].standing {
            let left: Vec<&str> = chain[at..].iter().map(|s| s.key.as_str()).collect();
            let removed = &chain[at - 1].key;
            state.note(format!(
                "{}: built over a row {removed} removed",
                left.join(", ")
            ));
            break;
        }
        state.rows[0].laid.kind = stage.key.clone();
        state.stage(stage, 0);
    }
    let mut next = 0;
    while next < state.sections.len() {
        state.section = Some(next);
        let stage = plan.sections.get(next).copied().unwrap_or_default();
        state.take(state.sections[next].0, stage);
        next += 1;
    }
    Some(state.finish())
}
