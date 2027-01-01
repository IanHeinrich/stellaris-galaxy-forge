//! What can give a technology the game never deals: a perk, an event, a relic and the like, each
//! by the name the player sees.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::GameData;
use crate::empires::technology_givers::{GiftSort, GiverKind, Givers, Place};
use crate::registries::technologies::TechnologyDef;
use crate::views::technology_gifts::LONGEST_NAME;

/// How many of what gives a technology are named before the rest is counted.
const NAMED: usize = 8;
/// How many events with no window of their own are followed back to what fires them. Farther back
/// the first one says little of the technology: a first contact leads to an enclave, whose leader
/// years later can give one.
const HIDDEN_EVENTS: usize = 2;
/// The longest way back from an effect, as special projects are followed too.
const LONGEST_WAY: usize = 8;

/// Something that can give a technology.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct GiverView {
    pub name: String,
    pub kind: GiverKind,
    /// The most of the technology it can give.
    pub gives: GiftSort,
    /// An `icon:` or `sprite:` texture key.
    pub icon: Option<String>,
    /// What the game says of it, with its icon and colour markup.
    pub description: Option<String>,
}

/// What leads to an effect.
#[derive(Default)]
struct Ways<'g> {
    named: Vec<&'g Place>,
    /// Whether something else does that has no name.
    other: bool,
}

/// Where the game keeps the icons of a kind, each under its key.
fn icon_folder(kind: GiverKind) -> Option<&'static str> {
    Some(match kind {
        GiverKind::AscensionPerk => "gfx/interface/icons/ascension_perks",
        GiverKind::Tradition => "gfx/interface/icons/traditions",
        GiverKind::Origin | GiverKind::Civic => "gfx/interface/icons/governments/civics",
        GiverKind::Relic => "gfx/interface/icons/relics",
        GiverKind::Patron => "gfx/interface/icons/patrons",
        GiverKind::Decision => "gfx/interface/icons/decisions",
        GiverKind::Building => "gfx/interface/icons/buildings",
        GiverKind::Megastructure => "gfx/interface/icons/megastructures",
        _ => return None,
    })
}

/// The game's own icon for everything of a kind, for something with no picture of its own.
fn kind_icon(kind: GiverKind) -> &'static str {
    match kind {
        GiverKind::AscensionPerk => "gfx/interface/icons/concepts/concept_ascension_perks.dds",
        GiverKind::Tradition => "gfx/interface/icons/concepts/concept_traditions.dds",
        GiverKind::Origin | GiverKind::Civic => {
            "gfx/interface/icons/situation_log/situation_log_planet.dds"
        }
        GiverKind::Relic => "gfx/interface/icons/icon_specimen.dds",
        GiverKind::Patron => "gfx/interface/icons/system_psionic_aura_icon.dds",
        GiverKind::CrisisLevel | GiverKind::CrisisPerk => {
            "gfx/interface/icons/situation_log/categories/category_crisis.dds"
        }
        GiverKind::Decision => "gfx/interface/icons/text_icons/tooltip_decision.dds",
        GiverKind::Edict => "gfx/interface/icons/concepts/concept_edicts.dds",
        GiverKind::Policy => "gfx/interface/icons/menu_icon_policies.dds",
        GiverKind::Building => "gfx/interface/icons/text_icons/tooltip_building.dds",
        GiverKind::Megastructure => "gfx/interface/icons/text_icons/text_icon_megastructure.dds",
        GiverKind::ArtifactAction => {
            "gfx/interface/icons/situation_log/situation_log_precursor.dds"
        }
        GiverKind::AstralAction | GiverKind::AstralRift => {
            "gfx/interface/icons/situation_log/situation_log_astral_rift.dds"
        }
        GiverKind::ArchaeologicalSite => {
            "gfx/interface/icons/situation_log/situation_log_archaeology.dds"
        }
        GiverKind::Anomaly => "gfx/interface/icons/situation_log/situation_log_alert.dds",
        GiverKind::Situation => "gfx/interface/icons/situation_log/situation_log_main_quest.dds",
        GiverKind::Operation => "gfx/interface/icons/situation_log/situation_log_radar.dds",
        GiverKind::SpecialProject => {
            "gfx/interface/icons/situation_log/situation_log_engineering.dds"
        }
        GiverKind::Event => "gfx/interface/icons/situation_log/situation_log_quest.dds",
    }
}

/// The localisation keys the name of something may be under, the best first.
fn name_keys(kind: GiverKind, key: &str) -> Vec<String> {
    let plain = || vec![key.to_owned(), format!("{key}_name")];
    match kind {
        GiverKind::Edict => vec![format!("edict_{key}"), key.to_owned()],
        GiverKind::Policy => vec![format!("policy_{key}"), key.to_owned()],
        // A rift's key alone, such as `library`, can be the name of something else.
        GiverKind::AstralRift => vec![format!("astral_rift_{key}")],
        // A situation's own name can hold its target's: "Planetary Revolt on [Target.GetName]".
        GiverKind::Situation => [plain(), vec![format!("{key}_type")]].concat(),
        _ => plain(),
    }
}

impl GameData {
    /// The name the player sees; `None` for one that the game fills in as it runs, and for an
    /// event that shows no window.
    fn giver_name(&self, givers: &Givers, place: &Place) -> Option<String> {
        let kind = place.kind?;
        let keys = match kind {
            GiverKind::Event => vec![givers.written(place)?.title.clone()?],
            _ => name_keys(kind, &place.key),
        };
        let filled_in = |key: &String| {
            let text = self.loc.resolved(key)?;
            Some(text.replace("['", "").contains(['[', '$']))
        };
        (keys.iter())
            .filter(|key| filled_in(key) == Some(false))
            .filter_map(|key| self.loc.name(key))
            .find(|name| name.chars().count() < LONGEST_NAME)
    }

    /// What leads to `place`, the last of `way`. An event or a project that a perk, a dig site or
    /// the like starts is known by that, and by its own name where anything else starts it.
    fn ways_to<'g>(
        &self,
        givers: &'g Givers,
        place: &'g Place,
        way: &mut Vec<&'g Place>,
    ) -> Ways<'g> {
        let named = self.giver_name(givers, place).is_some();
        let mut ways = Ways::default();
        if place.kind.is_some_and(GiverKind::is_step) {
            let callers = givers.callers(place);
            ways.other = callers.is_empty();
            for caller in callers.iter() {
                if way.contains(&caller) {
                    continue;
                }
                let hidden = (way.iter().skip(1)).filter(|step| step.is_event()).count();
                let too_far = way.len() >= LONGEST_WAY
                    || (caller.is_event() && hidden >= HIDDEN_EVENTS)
                    || (caller.is_event()
                        && named
                        && place.is_event()
                        && self.giver_name(givers, caller).is_some());
                if too_far {
                    ways.other = true;
                    continue;
                }
                way.push(caller);
                let found = self.ways_to(givers, caller, way);
                way.pop();
                ways.other |= found.other;
                for each in found.named {
                    let replaced =
                        named && caller.is_event() && each.kind.is_some_and(GiverKind::is_step);
                    if replaced {
                        ways.other = true;
                    } else if !ways.named.contains(&each) {
                        ways.named.push(each);
                    }
                }
            }
        }
        if !named {
            ways.other |= ways.named.is_empty();
        } else if ways.other || ways.named.is_empty() {
            ways.other = false;
            ways.named.push(place);
        }
        ways
    }

    /// What can give `def`, the most first, for one the game never deals, and how many more can
    /// than that names.
    pub(super) fn giver_views(
        &self,
        def: &TechnologyDef,
        givers: &Givers,
    ) -> (Vec<GiverView>, u32) {
        if def.weight.is_some() {
            return (Vec::new(), 0);
        }
        let mut found: BTreeMap<(GiverKind, String), (GiftSort, Place)> = BTreeMap::new();
        for gift in givers.of(&def.key) {
            let mut places: Vec<Place> = (self.ways_to(givers, &gift.by, &mut vec![&gift.by]))
                .named
                .into_iter()
                .cloned()
                .collect();
            if places.is_empty() {
                places = self.founding(&gift.founded_with);
            }
            for place in places {
                let Some(name) = self.giver_name(givers, &place) else {
                    continue;
                };
                let Some(kind) = place.kind else { continue };
                let held = found.entry((kind, name)).or_insert((gift.sort, place));
                held.0 = held.0.max(gift.sort);
            }
        }
        let mut found: Vec<_> = found.into_iter().collect();
        found.sort_by_key(|(_, (sort, _))| std::cmp::Reverse(*sort));
        let more = found.len().saturating_sub(NAMED) as u32;
        let views = (found.into_iter().take(NAMED))
            .map(|((kind, name), (gives, place))| GiverView {
                name,
                kind,
                gives,
                icon: self.giver_icon(givers, kind, &place),
                description: self.giver_description(givers, kind, &place),
            })
            .collect();
        (views, more)
    }

    /// The origins and civics `keys` name.
    fn founding(&self, keys: &[String]) -> Vec<Place> {
        let place = |key: &String| {
            let civic = self.empires.civics.get(key)?;
            let kind = match civic.is_origin {
                true => GiverKind::Origin,
                false => GiverKind::Civic,
            };
            Some(Place {
                kind: Some(kind),
                key: key.clone(),
            })
        };
        keys.iter().filter_map(place).collect()
    }

    fn giver_icon(&self, givers: &Givers, kind: GiverKind, place: &Place) -> Option<String> {
        let called = |name: &str| {
            (self.icon_key(name))
                .or_else(|| self.icon_key(&format!("{}/{name}.dds", icon_folder(kind)?)))
                .or_else(|| self.sprite_key(&format!("GFX_{name}")))
        };
        let civic = || self.empires.civics.get(&place.key)?.icon.as_deref();
        let own = givers.written(place).and_then(|own| own.icon.as_deref());
        (own.or_else(civic).and_then(called))
            .or_else(|| called(&place.key))
            .or_else(|| self.icon_key(kind_icon(kind)))
    }

    fn giver_description(&self, givers: &Givers, kind: GiverKind, place: &Place) -> Option<String> {
        if place.is_event() {
            return self.loc.rich(givers.written(place)?.text.as_deref()?);
        }
        (name_keys(kind, &place.key).iter()).find_map(|key| {
            (self.loc.rich(&format!("{key}_desc")))
                .or_else(|| self.loc.rich(&format!("{key}_DESC")))
        })
    }
}
