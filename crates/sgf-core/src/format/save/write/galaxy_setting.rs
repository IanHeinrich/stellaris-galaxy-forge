//! A setting of a save's top-level `galaxy` block, which the game goes on reading after the
//! game has started. Each is one line of the block, and a 4.4 save's `design` entries share it.

use crate::Span;
use crate::cst::Node;
use crate::emit;
use crate::keys;
use crate::message::Message;
use crate::ops::rules::{Form, check_text};
use crate::ops::{GalaxySetting, Op, OpError, Plan, Planned};
use crate::projections::galaxy::LocalisedNames;
use crate::session::Session;

/// The year the game counts a save's stage and victory years from.
pub const START_YEAR: u32 = 2200;

/// The words each setting takes. The game holds them itself: its scripts list the settings and
/// not their words, so a test checks these against the names its localisation gives.
pub const SETTING_WORDS: &[(&str, &[&str])] = &[
    (
        keys::DIFFICULTY,
        &[
            "civilian",
            "cadet",
            "ensign",
            "captain",
            "commodore",
            "admiral",
            "grand_admiral",
        ],
    ),
    (
        keys::SCALING,
        &["scaling_off", "scaling_mid", "scaling_late"],
    ),
    (keys::AGGRESSIVENESS, &["low", "normal", "high"]),
    (
        keys::CRISIS_TYPE,
        &[
            "any",
            "all",
            "prethoryn",
            "unbidden",
            "contingency",
            "synth_queen",
        ],
    ),
    (
        keys::TECHNOLOGY_DIFFICULTY_SCALE,
        &[
            "scaling_off",
            "scaling_low",
            "scaling_normal",
            "scaling_high",
            "scaling_extreme",
        ],
    ),
];

/// The version each word came in with, for those newer than 3.4, the oldest save the editor
/// edits: Paradox's notes for 3.5 bring in Civilian and All, and for 3.12 the Synthetic Queen.
pub const SETTING_WORDS_SINCE: &[(&str, &str)] =
    &[("civilian", "3.5"), ("all", "3.5"), ("synth_queen", "3.12")];

/// How a 3.4 save writes `scaling` when it is off. No save seen has it on in that form.
pub const OLD_SCALING_OFF: &str = "no";

/// One setting as the file holds it: its key, the message naming it and its value.
struct Line<'a> {
    key: &'static str,
    name: &'static str,
    value: Value<'a>,
}

#[derive(Clone, Copy)]
enum Value<'a> {
    /// A word, and what stands before it in the localisation key that names it.
    Word(&'a str, &'static str),
    Flag(bool),
    /// Years after [`START_YEAR`].
    Year(u32),
    Count(u32),
    Number(f64),
}

impl Value<'_> {
    /// The value as the file writes it, refused where it would break the line.
    fn text(self) -> Result<String, OpError> {
        match self {
            Self::Word(word, _) => {
                check_text("errors.what.galaxy_setting", word, Form::Bare)?;
                Ok(word.to_owned())
            }
            Self::Flag(on) => Ok(yes_no(on).to_owned()),
            Self::Year(n) | Self::Count(n) => Ok(n.to_string()),
            Self::Number(n) if n.is_finite() => Ok(emit::coord(n)),
            Self::Number(_) => Err(OpError::NotFinite),
        }
    }

    /// Whether `old`, the line's text, already says this value, whose own text is `text`.
    fn stands_as(self, old: &str, text: &str) -> bool {
        match self {
            Self::Word(..) | Self::Flag(_) => old == text,
            Self::Year(_) | Self::Count(_) | Self::Number(_) => old
                .parse()
                .is_ok_and(|n: f64| n.is_finite() && emit::coord(n) == text),
        }
    }

    /// The value as the player reads it, `text` being how the file writes it.
    fn named(self, text: &str, names: &LocalisedNames) -> String {
        match self {
            Self::Word(word, prefix) => names
                .get(&format!("{prefix}{}", word.to_uppercase()))
                .unwrap_or_else(|| {
                    let word = word.strip_prefix("scaling_").unwrap_or(word);
                    word.replace('_', " ")
                }),
            Self::Year(n) => START_YEAR.saturating_add(n).to_string(),
            Self::Flag(_) | Self::Count(_) | Self::Number(_) => text.to_owned(),
        }
    }
}

fn yes_no(on: bool) -> &'static str {
    if on { "yes" } else { "no" }
}

fn line(setting: &GalaxySetting) -> Line<'_> {
    use GalaxySetting as S;
    use Value::{Count, Flag, Number, Word, Year};
    let (key, name, value) = match setting {
        S::Difficulty(w) => (
            keys::DIFFICULTY,
            "ops.galaxy_setting.difficulty",
            Word(w, "DIFFICULTY_"),
        ),
        S::DifficultyAdjustedAiModifiers(on) => (
            keys::DIFFICULTY_ADJUSTED_AI_MODIFIERS,
            "ops.galaxy_setting.difficulty_adjusted_ai_modifiers",
            Flag(*on),
        ),
        S::Scaling(w) => (keys::SCALING, "ops.galaxy_setting.scaling", Word(w, "")),
        S::Aggressiveness(w) => (
            keys::AGGRESSIVENESS,
            "ops.galaxy_setting.aggressiveness",
            Word(w, "AGGRESSIVENESS_"),
        ),
        S::CrisisType(w) => (
            keys::CRISIS_TYPE,
            "ops.galaxy_setting.crisis_type",
            Word(w, "CRISIS_TYPE_"),
        ),
        S::CrisisStrength(n) => (keys::CRISES, "ops.galaxy_setting.crises", Number(*n)),
        S::MidGameStart(n) => (
            keys::MID_GAME_START,
            "ops.galaxy_setting.mid_game_start",
            Year(*n),
        ),
        S::EndGameStart(n) => (
            keys::END_GAME_START,
            "ops.galaxy_setting.end_game_start",
            Year(*n),
        ),
        S::VictoryYear(n) => (
            keys::VICTORY_YEAR,
            "ops.galaxy_setting.victory_year",
            Year(*n),
        ),
        S::CosmicStormEarlyGameSpawnChanceScale(n) => (
            keys::COSMIC_STORM_EARLY_GAME_SPAWN_CHANCE_SCALE,
            "ops.galaxy_setting.storm_chance_early",
            Number(*n),
        ),
        S::CosmicStormMidGameSpawnChanceScale(n) => (
            keys::COSMIC_STORM_MID_GAME_SPAWN_CHANCE_SCALE,
            "ops.galaxy_setting.storm_chance_mid",
            Number(*n),
        ),
        S::CosmicStormLateGameSpawnChanceScale(n) => (
            keys::COSMIC_STORM_LATE_GAME_SPAWN_CHANCE_SCALE,
            "ops.galaxy_setting.storm_chance_late",
            Number(*n),
        ),
        S::CosmicStormEarlyGameSpawnMaxCap(n) => (
            keys::COSMIC_STORM_EARLY_GAME_SPAWN_MAX_CAP,
            "ops.galaxy_setting.storm_cap_early",
            Count(*n),
        ),
        S::CosmicStormMidGameSpawnMaxCap(n) => (
            keys::COSMIC_STORM_MID_GAME_SPAWN_MAX_CAP,
            "ops.galaxy_setting.storm_cap_mid",
            Count(*n),
        ),
        S::CosmicStormLateGameSpawnMaxCap(n) => (
            keys::COSMIC_STORM_LATE_GAME_SPAWN_MAX_CAP,
            "ops.galaxy_setting.storm_cap_late",
            Count(*n),
        ),
        S::CosmicStormSpawnCooldownScale(n) => (
            keys::COSMIC_STORM_SPAWN_COOLDOWN_SCALE,
            "ops.galaxy_setting.storm_cooldown",
            Number(*n),
        ),
        S::CosmicStormDevastation(n) => (
            keys::COSMIC_STORM_DEVASTATION,
            "ops.galaxy_setting.storm_devastation",
            Number(*n),
        ),
        S::VoidwormsScaling(n) => (
            keys::VOIDWORMS_SCALING,
            "ops.galaxy_setting.voidworms_scaling",
            Number(*n),
        ),
        S::CutholoidsScaling(n) => (
            keys::CUTHOLOIDS_SCALING,
            "ops.galaxy_setting.cutholoids_scaling",
            Number(*n),
        ),
        S::FallenEmpireStrengthScale(n) => (
            keys::FALLEN_EMPIRE_STRENGTH_SCALE,
            "ops.galaxy_setting.fallen_empire_strength",
            Number(*n),
        ),
        S::Technology(n) => (
            keys::TECHNOLOGY,
            "ops.galaxy_setting.technology",
            Number(*n),
        ),
        S::Traditions(n) => (
            keys::TRADITIONS,
            "ops.galaxy_setting.traditions",
            Number(*n),
        ),
        S::TechnologyDifficultyScale(w) => (
            keys::TECHNOLOGY_DIFFICULTY_SCALE,
            "ops.galaxy_setting.technology_difficulty_scale",
            Word(w, "DIFF_TECH_"),
        ),
        S::NavalCapacityMult(n) => (
            keys::NAVAL_CAPACITY_MULT,
            "ops.galaxy_setting.naval_capacity",
            Number(*n),
        ),
        S::CommandLimitGalaxyMult(n) => (
            keys::COMMAND_LIMIT_GALAXY_MULT,
            "ops.galaxy_setting.command_limit",
            Number(*n),
        ),
        S::LogisticCeiling(n) => (
            keys::LOGISTIC_CEILING,
            "ops.galaxy_setting.logistic_ceiling",
            Number(*n),
        ),
        S::LogisticCeilingV2(n) => (
            keys::LOGISTIC_CEILING_V2,
            "ops.galaxy_setting.logistic_ceiling",
            Number(*n),
        ),
        S::GrowthScale(n) => (
            keys::GROWTH_SCALE,
            "ops.galaxy_setting.growth_scale",
            Number(*n),
        ),
        S::LogisticsFleetUpkeepCosts(n) => (
            keys::LOGISTICS_FLEET_UPKEEP_COSTS,
            "ops.galaxy_setting.fleet_upkeep",
            Number(*n),
        ),
        S::LogisticsPlanetDeficitCosts(n) => (
            keys::LOGISTICS_PLANET_DEFICIT_COSTS,
            "ops.galaxy_setting.planet_deficit",
            Number(*n),
        ),
        S::IdeologyReachScaling(n) => (
            keys::IDEOLOGY_REACH_SCALING,
            "ops.galaxy_setting.ideology_reach",
            Number(*n),
        ),
    };
    Line { key, name, value }
}

/// One setting in a save's top-level `galaxy` block, which the game goes on reading after the game
/// has started: the value of its line, a word written as given and a number with up to five
/// decimals. The rest of the block stays as it is, and a key the block lacks goes after its last
/// entry.
pub(crate) fn plan_set(
    plan: &mut Plan,
    s: &Session,
    setting: &GalaxySetting,
) -> Result<Planned, OpError> {
    let Line { key, name, value } = line(setting);
    let text = value.text()?;
    let shown = value.named(&text, &s.graph.names);
    let edit = plan.edit_settings(&s.doc)?;
    let held = edit.entity()?.find(key, &edit.buf);
    if held
        .and_then(|node| node.scalar_str(&edit.buf))
        .is_some_and(|old| value.stands_as(old, &text))
    {
        return Err(OpError::unchanged(
            Message::new("errors.unchanged.galaxy_setting")
                .arg("setting", Message::new(name))
                .arg("value", shown),
        ));
    }
    let description = Message::new("ops.set_galaxy_setting")
        .arg("setting", Message::new(name))
        .arg("value", shown);
    write(plan, s, key, Some(&text), &description)
}

pub(crate) fn plan_restore(
    plan: &mut Plan,
    s: &Session,
    description: &Message,
    key: &str,
    text: Option<&str>,
) -> Result<Planned, OpError> {
    write(plan, s, key, text, description)
}

/// `text` as `key`'s value in the settings block: in place of the value the first `key` has,
/// on a line of its own after the block's last entry when there is none, or, when `None`, the
/// line taken out.
fn write(
    plan: &mut Plan,
    s: &Session,
    key: &str,
    text: Option<&str>,
    description: &Message,
) -> Result<Planned, OpError> {
    let edit = plan.edit_settings(&s.doc)?;
    let block = edit.entity()?;
    let held: Option<(Span, Span)> = block
        .find(key, &edit.buf)
        .map(|node| (node.span(), node.value_span()));
    let last = block.children().last().map(Node::span);
    let braces = block.value_span();
    let old = held.map(|(_, value)| edit.text(value).to_owned());
    match (held, text) {
        (Some((_, value)), Some(text)) => edit.replace_span(value, text),
        (Some((statement, _)), None) => edit.bytes().remove_statement(statement),
        (None, Some(text)) => {
            let statement = format!("{key}={text}");
            match last {
                Some(last) => edit.bytes().insert_after(last.end, &statement),
                None => edit.insert_first(braces, None, &statement),
            }
        }
        (None, None) => {}
    }
    Ok(Planned {
        description: description.clone(),
        inverse: Op::RestoreGalaxySetting {
            description: description.clone(),
            key: key.to_owned(),
            text: old,
        },
    })
}
