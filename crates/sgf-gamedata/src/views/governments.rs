use serde::{Deserialize, Serialize};
use sgf_core::views::government::{EmpireGovernment, standard_seat};
use ts_rs::TS;

use crate::GameData;
use crate::condition::Condition;
use crate::empires::requirements::{Empire, Fit, Holding, Keys, Reason, judge};
use crate::generate::layouts::{Dlc, SaveFacts};
use crate::registries::civics::CivicDef;
use crate::registries::defines::VANILLA_ETHIC_POINTS;
use crate::registries::ethics::EthicDef;
use crate::views::empire_kind::EmpireKind;

const ETHIC_ICONS: &str = "gfx/interface/icons/ethics";
const AUTHORITY_ICONS: &str = "gfx/interface/icons/governments/authorities";
const CIVIC_ICONS: &str = "gfx/interface/icons/governments/civics";

/// An ethic an empire can hold.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EthicView {
    pub key: String,
    /// Its localised name, or the key made readable.
    pub name: String,
    pub description: Option<String>,
    /// An `icon:` texture key; `None` when the install has no icon for it.
    pub icon: Option<String>,
    /// The points it takes of those an empire has.
    pub cost: u32,
    /// An empire has one ethic of each axis at most.
    pub axis: String,
    /// The regular ethic a fanatic or absolute one is a stronger form of.
    pub regular: Option<String>,
    /// The fanatic form of a regular or absolute one.
    pub fanatic: Option<String>,
    pub gestalt: bool,
    /// The mod whose file defines it; `None` for the base game.
    pub source: Option<String>,
}

/// Who holds power in an empire.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct AuthorityView {
    pub key: String,
    pub name: String,
    pub icon: Option<String>,
    pub source: Option<String>,
}

/// A civic, or an origin, which the game defines as one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CivicView {
    pub key: String,
    pub name: String,
    /// What it does, a line each.
    pub effects: Vec<String>,
    /// Its flavour text; `None` when the install has none.
    pub description: Option<String>,
    /// An `icon:` or `sprite:` texture key; `None` when the install has no icon for it.
    pub icon: Option<String>,
    pub origin: bool,
    /// A megacorporation's civic.
    pub corporate: bool,
    /// A hive mind's or a machine intelligence's civic.
    pub gestalt: bool,
    /// Whether a reform in the game can't add it.
    pub locked: bool,
    /// Whether part of what it does happens only when a game starts.
    pub start_effects: bool,
    /// The council seat it brings, by its `type` in a save.
    pub seat: Option<String>,
    /// The mod whose file defines it; `None` for the base game.
    pub source: Option<String>,
}

/// An empire's government, with whether it meets what each civic of the install asks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct GovernmentView {
    pub held: EmpireGovernment,
    /// `None` where it can't be told, as without game data.
    pub kind: Option<EmpireKind>,
    /// The points of ethics an empire has.
    pub ethic_points: u32,
    /// Every civic of the install in definition order, origins left out, then those the empire
    /// has that the install does not define, which without game data is all of them.
    pub civics: Vec<CivicFitView>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CivicFitView {
    pub civic: String,
    /// `Unknown` for a civic that asks something the save does not answer.
    pub fit: CivicFit,
    /// Why an empire does not meet its requirements, or for a civic it lacks the DLC the save is
    /// without; empty but for `Fails`.
    pub reasons: Vec<CivicReason>,
    pub seat: CivicSeat,
}

/// The council seat of an empire that goes with a civic of its.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[ts(export)]
pub enum CivicSeat {
    /// It brings none, or one the empire has not picked.
    None,
    Picked {
        seat: String,
    },
    /// No install defines the civic, and the empire has a seat nothing explains, which may be
    /// its.
    Unsure,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum CivicFit {
    Fits,
    Fails,
    Unknown,
}

/// Something a civic asks that an empire does not meet, its names localised.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[ts(export)]
pub enum CivicReason {
    /// It asks for one of these.
    Needs { names: Vec<String> },
    /// The empire has these, which it can't go with.
    Excludes { names: Vec<String> },
    /// What the game says it asks.
    Rule { text: String },
    /// Only a nomadic empire can have it.
    NomadsOnly,
    /// No nomadic empire can have it.
    NoNomads,
    /// Only another kind of country, such as an enclave, can have it.
    OtherCountries,
}

impl GovernmentView {
    pub fn without_game_data(held: EmpireGovernment) -> Self {
        Self {
            ethic_points: VANILLA_ETHIC_POINTS,
            civics: held
                .civics
                .iter()
                .map(|civic| CivicFitView::undefined(civic, &held, |_| false))
                .collect(),
            kind: None,
            held,
        }
    }
}

impl CivicFitView {
    /// A civic `held` has and no install says anything of. Its seat is the one named after it, as
    /// most of the game's own are. Without one, it may be a seat of another name: one that is not
    /// standard, not named after another civic, and not among those `defined` knows.
    fn undefined(civic: &str, held: &EmpireGovernment, defined: impl Fn(&str) -> bool) -> Self {
        let own = seat_named_after(civic);
        let explained = |seat: &String| {
            standard_seat(seat)
                || defined(seat)
                || held
                    .civics
                    .iter()
                    .any(|each| seat_named_after(each) == *seat)
        };
        let seat = if held.seats.contains(&own) {
            CivicSeat::Picked { seat: own }
        } else if held.seats.iter().all(explained) {
            CivicSeat::None
        } else {
            CivicSeat::Unsure
        };
        Self {
            civic: civic.to_owned(),
            fit: CivicFit::Unknown,
            reasons: Vec::new(),
            seat,
        }
    }
}

/// `councilor_technocracy` for `civic_technocracy`.
fn seat_named_after(civic: &str) -> String {
    format!(
        "councilor_{}",
        civic.strip_prefix("civic_").unwrap_or(civic)
    )
}

impl GameData {
    /// Every ethic, in definition order.
    pub fn ethic_views(&self) -> Vec<EthicView> {
        let view = |def: &EthicDef| EthicView {
            key: def.key.clone(),
            name: self.government_name(&def.key),
            description: self.loc.rich(&format!("{}_desc", def.key)),
            icon: self.icon_key(&format!("{ETHIC_ICONS}/{}.dds", def.key)),
            cost: def.cost,
            axis: def.axis.clone(),
            regular: def.regular.clone(),
            fanatic: def.fanatic.clone(),
            gestalt: def.gestalt,
            source: self.layout.mod_of(&def.source),
        };
        self.empires.ethics.iter().map(view).collect()
    }

    /// Every authority, in definition order.
    pub fn authority_views(&self) -> Vec<AuthorityView> {
        self.empires
            .authorities
            .iter()
            .map(|def| AuthorityView {
                key: def.key.clone(),
                name: self.government_name(&def.key),
                icon: self.icon_key(&format!("{AUTHORITY_ICONS}/{}.dds", def.key)),
                source: self.layout.mod_of(&def.source),
            })
            .collect()
    }

    /// Every civic and origin, in definition order.
    pub fn civic_views(&self) -> Vec<CivicView> {
        let view = |def: &CivicDef| {
            let own_file = format!("{CIVIC_ICONS}/{}.dds", def.key);
            CivicView {
                key: def.key.clone(),
                name: self.government_name(&def.key),
                effects: self.civic_effects(def),
                description: self.loc.rich(&format!("{}_desc", def.key)),
                icon: self.icon_key(def.icon.as_deref().unwrap_or(&own_file)),
                origin: def.is_origin,
                corporate: def.corporate(),
                gestalt: def.gestalt(),
                locked: def.locked,
                start_effects: def.start_effects,
                seat: self.seat_of(&def.key),
                source: self.layout.mod_of(&def.source),
            }
        };
        self.empires.civics.iter().map(view).collect()
    }

    /// `held` with whether the empire meets what each civic asks, and for those it lacks whether
    /// `save` has their DLC. What the game makes of a civic an empire has without its DLC is not
    /// known, so none is judged by it.
    pub fn government_view(&self, held: EmpireGovernment, save: &SaveFacts) -> GovernmentView {
        let empire = Empire::new(&held, &self.empires.species_classes);
        let view = |def: &CivicDef| {
            let (fit, mut reasons) = match judge(&def.requirements, &empire) {
                Fit::Fits => (CivicFit::Fits, Vec::new()),
                Fit::Unknown => (CivicFit::Unknown, Vec::new()),
                Fit::Fails(reasons) => (CivicFit::Fails, self.reasons(&reasons)),
            };
            if !held.civics.contains(&def.key) && reasons != [CivicReason::OtherCountries] {
                reasons.extend(self.dlc_reasons(&def.playable, save));
            }
            let picked = self
                .seat_of(&def.key)
                .filter(|seat| held.seats.contains(seat));
            CivicFitView {
                civic: def.key.clone(),
                fit: match reasons.is_empty() {
                    true => fit,
                    false => CivicFit::Fails,
                },
                reasons,
                seat: picked.map_or(CivicSeat::None, |seat| CivicSeat::Picked { seat }),
            }
        };
        let unheard = held
            .civics
            .iter()
            .filter(|civic| self.empires.civics.get(civic).is_none());
        let defined = |seat: &str| self.leaders.council_positions.get(seat).is_some();
        let civics = self
            .empires
            .civics
            .iter()
            .filter(|def| !def.is_origin)
            .map(view)
            .chain(unheard.map(|civic| CivicFitView::undefined(civic, &held, defined)))
            .collect();
        GovernmentView {
            kind: EmpireKind::of(&empire),
            ethic_points: self.empires.ethic_points,
            civics,
            held,
        }
    }

    /// Why `playable` fails for the DLC of `save`; empty where it doesn't, or where it fails for
    /// something else.
    fn dlc_reasons(&self, playable: &Condition, save: &SaveFacts) -> Vec<CivicReason> {
        if playable.evaluate(&Dlc::of(self, Some(save))) != Some(false) {
            return Vec::new();
        }
        let mut named = Vec::new();
        playable.dlcs(&self.scripted_triggers, &mut named);
        let (had, missing): (Vec<String>, Vec<String>) =
            named.into_iter().partition(|dlc| save.has_dlc(dlc));
        let enough: Vec<String> = missing
            .iter()
            .filter(|dlc| playable.evaluate(&Dlc::with(self, save, dlc)) == Some(true))
            .cloned()
            .collect();
        if !enough.is_empty() {
            return vec![CivicReason::Needs { names: enough }];
        }
        if missing.is_empty() && !had.is_empty() {
            return vec![CivicReason::Excludes { names: had }];
        }
        missing
            .into_iter()
            .map(|dlc| CivicReason::Needs { names: vec![dlc] })
            .collect()
    }

    /// The council seat the civic `civic` brings.
    fn seat_of(&self, civic: &str) -> Option<String> {
        self.leaders
            .council_positions
            .iter()
            .find(|seat| seat.civic.as_deref() == Some(civic))
            .map(|seat| seat.key.clone())
    }

    fn reasons(&self, reasons: &[Reason]) -> Vec<CivicReason> {
        let mut told = Vec::new();
        for reason in reasons {
            let next = match reason {
                Reason::Nomadic(true) => CivicReason::NomadsOnly,
                Reason::Nomadic(false) => CivicReason::NoNomads,
                Reason::Never => CivicReason::OtherCountries,
                Reason::Needs(keys) | Reason::Excludes(keys)
                    if keys.what == Holding::CountryType =>
                {
                    CivicReason::OtherCountries
                }
                Reason::Needs(keys) => match self.rule(keys) {
                    Some(text) => CivicReason::Rule { text },
                    None => CivicReason::Needs {
                        names: self.names(&self.plain_ethics(keys)),
                    },
                },
                Reason::Excludes(keys) => match self.rule(keys) {
                    Some(text) => CivicReason::Rule { text },
                    None => CivicReason::Excludes {
                        names: self.names(&keys.keys),
                    },
                },
            };
            if next == CivicReason::OtherCountries {
                return vec![next];
            }
            if !told.contains(&next) {
                told.push(next);
            }
        }
        told
    }

    /// What the game says of `keys` where the keys themselves name nothing a player knows, such
    /// as a ship set's.
    fn rule(&self, keys: &Keys) -> Option<String> {
        match keys.what {
            Holding::Ethics | Holding::Authority | Holding::Civics | Holding::Origin => None,
            _ => self.loc.description(keys.text.as_deref()?),
        }
    }

    /// The keys that are not a stronger form of another of them, and no absolute ethic beside
    /// others, which an empire would hold only if it began as a fallen one.
    fn plain_ethics(&self, keys: &Keys) -> Vec<String> {
        let listed = |key: &Option<String>| key.as_ref().is_some_and(|key| keys.keys.contains(key));
        let plain: Vec<String> = keys
            .keys
            .iter()
            .filter(|key| {
                self.empires
                    .ethics
                    .get(key)
                    .is_none_or(|def| !listed(&def.regular) && !def.is_absolute())
            })
            .cloned()
            .collect();
        match plain.is_empty() {
            true => keys.keys.clone(),
            false => plain,
        }
    }

    fn names(&self, keys: &[String]) -> Vec<String> {
        let mut names: Vec<String> = Vec::new();
        for key in keys {
            let name = self.government_name(key);
            if !names.contains(&name) {
                names.push(name);
            }
        }
        names
    }

    /// The name of an ethic, authority, civic or origin, or its key's words without the kind
    /// they start with.
    fn government_name(&self, key: &str) -> String {
        self.loc.name(key).unwrap_or_else(|| {
            let words = ["ethic_", "auth_", "civic_", "origin_"]
                .into_iter()
                .find_map(|kind| key.strip_prefix(kind));
            self.loc.name_or_readable(words.unwrap_or(key))
        })
    }

    /// The modifiers a civic gives, then what its texts say it does, a line each.
    fn civic_effects(&self, def: &CivicDef) -> Vec<String> {
        let modifiers = def
            .modifiers
            .iter()
            .filter(|(key, _)| self.loc.names_modifier(key))
            .map(|(key, value)| self.loc.modifier_line(key, *value));
        let texts = def
            .effect_texts
            .iter()
            .flat_map(|key| self.loc.whole_lines(key));
        modifiers.chain(texts).collect()
    }
}
