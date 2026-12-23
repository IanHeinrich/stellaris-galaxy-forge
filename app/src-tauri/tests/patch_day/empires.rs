//! The edits of empires and their leaders, of what an empire knows, of the events' marks and of the
//! settings of the whole game.

use std::collections::BTreeSet;

use serde::Deserialize;
use serde_json::json;
use sgf_core::date::GameDate;
use sgf_core::entity::PlanetPage;
use sgf_core::ops::{GalaxySetting, Op};
use sgf_core::projections::galaxy::LGateOutcome;
use sgf_core::views::MapKnowledge;
use sgf_core::views::details::ResourceAmount;
use sgf_core::views::leader_roster::{LeaderCandidates, NewLeader};
use sgf_core::views::leaders::LeaderView;
use sgf_core::views::species::{EmpireSpecies, SpeciesView};
use sgf_gamedata::empire_precursor::{HeldPrecursor, PrecursorPlanetChoice};
use sgf_gamedata::flag_catalogue::view::FlagRow;
use sgf_gamedata::paragons::{ParagonChoice, ParagonOffer, ParagonState};
use sgf_gamedata::registries::leader_traits::LeaderTraitKind;
use sgf_gamedata::views::{
    CivicFit, CivicSeat, EthicView, FlagParts, GovernmentView, LeaderClassView, LeaderTraitView,
    MapColor, SpeciesTraitKind, SpeciesTraitView, StrategicResourceView,
};

use super::run::{Edit, Miss, Run, TRIES, Target, Tried, no_target, op};

fn of_country(country: u32, edit: Edit) -> (Vec<Target>, Edit) {
    (vec![Target::Country(country)], edit)
}

pub fn rename_empire(run: &mut Run) -> Tried {
    let picks = (run.empires().into_iter())
        .map(|country| {
            let edit = json!({ "type": "RenameEmpire", "country": country, "name": "Patch Day" });
            of_country(country, op(edit))
        })
        .collect();
    run.first("no empire", picks)
}

/// Another emblem of the same group on another background.
pub fn set_empire_flag(run: &mut Run) -> Tried {
    let parts: FlagParts = run.call("get_flag_parts", json!({}))?;
    let picks = (run.empires().into_iter())
        .filter_map(|id| {
            let country = run.country(id);
            let (icon, background) = (country.flag_icon?, country.flag_background?);
            let group = parts.emblems.iter().find(|e| e.name == icon.category)?;
            let emblem = group.files.iter().find(|f| f.file != icon.file)?;
            let other = parts
                .backgrounds
                .iter()
                .find(|f| f.file != background.file)?;
            let edit = op(json!({
                "type": "SetEmpireFlag", "country": id,
                "flag": {
                    "icon_category": icon.category, "icon_file": emblem.file,
                    "background": other.file,
                    "primary": country.colors.first()?, "secondary": country.colors.get(1)?,
                },
            }));
            Some(of_country(id, edit))
        })
        .collect();
    run.first("no empire with a flag the install has", picks)
}

pub fn set_map_colors(run: &mut Run) -> Tried {
    let colors: Vec<MapColor> = run.call("get_map_colors", json!({}))?;
    let picks = (run.empires().into_iter())
        .filter_map(|id| {
            let country = run.country(id);
            if country.has_map_colors != Some(true) {
                return None;
            }
            let mut other = (colors.iter().map(|color| &color.name))
                .filter(|name| !country.colors.contains(name));
            let pair = json!({ "border": other.next()?, "fill": other.next()? });
            let edit = json!({ "type": "SetEmpireMapColors", "country": id, "colors": pair });
            Some(of_country(id, op(edit)))
        })
        .collect();
    run.first("no empire with map colours", picks)
}

pub fn set_stored_resource(run: &mut Run) -> Tried {
    let defs: Vec<StrategicResourceView> = run.call("get_strategic_resources", json!({}))?;
    let mut picks = Vec::new();
    for country in run.empires() {
        let held: Option<Vec<ResourceAmount>> =
            run.call("get_stored_resources", json!({ "id": country }))?;
        let first = held.and_then(|held| held.into_iter().next());
        if let Some(ResourceAmount { resource, amount }) = first {
            let after: Vec<&str> = (defs.iter().map(|def| def.key.as_str()))
                .take_while(|key| *key != resource)
                .collect();
            let edit = json!({
                "type": "SetStoredResource", "country": country,
                "resource": resource, "amount": amount.round() + 1000.0, "after": after,
            });
            picks.push(of_country(country, op(edit)));
        }
    }
    run.first("no empire with a stockpile", picks)
}

fn governments(run: &Run) -> Result<Vec<(u32, GovernmentView)>, Miss> {
    let mut found = Vec::new();
    for country in run.empires() {
        let view: Option<GovernmentView> = run.call("get_government", json!({ "id": country }))?;
        found.extend(view.map(|view| (country, view)));
    }
    Ok(found)
}

/// One ethic changed for another of the same cost, which the empire has the points for.
pub fn set_ethics(run: &mut Run) -> Tried {
    let defs: Vec<EthicView> = run.call("get_ethics", json!({}))?;
    let def = |key: &String| defs.iter().find(|def| &def.key == key);
    let picks = (governments(run)?.into_iter())
        .filter_map(|(country, view)| {
            let mut ethics = view.held.ethics;
            let out = def(ethics.last()?).filter(|def| !def.gestalt)?;
            let kept: Vec<_> = (ethics.iter().filter(|key| **key != out.key))
                .filter_map(def)
                .collect();
            let taken = defs.iter().find(|other| {
                !other.gestalt
                    && other.cost == out.cost
                    && other.axis != out.axis
                    && kept.iter().all(|held| held.axis != other.axis)
            })?;
            *ethics.last_mut()? = taken.key.clone();
            let edit = Op::SetEmpireEthics { country, ethics };
            Some(of_country(country, Edit::of(edit)))
        })
        .collect();
    run.first("no empire with ethics to change", picks)
}

pub fn add_civic(run: &mut Run) -> Tried {
    let picks = (governments(run)?.into_iter())
        .filter_map(|(country, view)| {
            let fits = view
                .civics
                .iter()
                .find(|row| row.fit == CivicFit::Fits && !view.held.civics.contains(&row.civic))?;
            let civic = fits.civic.clone();
            Some(of_country(
                country,
                Edit::of(Op::AddCivic { country, civic }),
            ))
        })
        .collect();
    run.first("no empire a civic fits", picks)
}

pub fn remove_civic(run: &mut Run) -> Tried {
    let picks = (governments(run)?.into_iter())
        .filter_map(|(country, view)| {
            let civic = view.held.civics.first()?.clone();
            let row = view.civics.into_iter().find(|row| row.civic == civic);
            let seat = match row.map(|row| row.seat) {
                Some(CivicSeat::Picked { seat }) => Some(seat),
                _ => None,
            };
            let edit = Op::RemoveCivic {
                country,
                civic,
                seat,
            };
            Some(of_country(country, Edit::of(edit)))
        })
        .collect();
    run.first("no empire with a civic", picks)
}

fn edit_leader(
    run: &mut Run,
    what: &str,
    want: impl Fn(&LeaderView) -> bool,
    make: impl Fn(&Run, u32, &LeaderView) -> Result<Option<Edit>, Miss>,
) -> Tried {
    let mut picks = Vec::new();
    for (country, leader) in run.leaders(want)?.into_iter().take(TRIES) {
        if let Some(edit) = make(run, country, &leader)? {
            picks.push((vec![Target::Leader(leader.id)], edit));
        }
    }
    run.first(what, picks)
}

pub fn set_leader_level(run: &mut Run) -> Tried {
    edit_leader(
        run,
        "no leader",
        |_| true,
        |run, country, leader| {
            let args =
                json!({ "country": country, "leader": leader.id, "level": leader.level + 1 });
            Ok(Some(Edit::of(run.call("leader_level_op", args)?)))
        },
    )
}

pub fn set_leader_age(run: &mut Run) -> Tried {
    edit_leader(
        run,
        "no leader",
        |_| true,
        |_, _, leader| {
            let age = leader.age + 5;
            Ok(Some(Edit::of(Op::SetLeaderAge {
                leader: leader.id,
                age,
            })))
        },
    )
}

pub fn rename_leader(run: &mut Run) -> Tried {
    edit_leader(
        run,
        "no leader the editor renames",
        |leader| leader.renamable,
        |_, _, leader| {
            Ok(Some(Edit::of(Op::RenameLeader {
                leader: leader.id,
                name: "Patch Day".to_owned(),
            })))
        },
    )
}

pub fn add_leader_trait(run: &mut Run) -> Tried {
    let defs: Vec<LeaderTraitView> = run.call("get_leader_traits", json!({}))?;
    edit_leader(
        run,
        "no leader the install lists a trait for",
        |_| true,
        |_, _, leader| {
            let pick = defs.iter().find(|def| {
                def.kind == LeaderTraitKind::Basic
                    && def.classes.contains(&leader.class)
                    && def.replaces.is_empty()
                    && def.dlcs.is_empty()
                    && !leader.traits.contains(&def.key)
                    && !def.opposites.iter().any(|key| leader.traits.contains(key))
                    // A leader with a higher tier of the trait is not offered this one.
                    && !(defs.iter())
                        .any(|up| leader.traits.contains(&up.key) && up.replaces.contains(&def.key))
            });
            Ok(pick.map(|pick| {
                op(json!({
                    "type": "AddLeaderTrait", "leader": leader.id, "trait": pick.key,
                }))
            }))
        },
    )
}

pub fn remove_leader_trait(run: &mut Run) -> Tried {
    edit_leader(
        run,
        "no leader with a trait",
        |leader| !leader.traits.is_empty(),
        |_, _, leader| {
            let last = leader.traits.last();
            Ok(last.map(|key| {
                op(json!({ "type": "RemoveLeaderTrait", "leader": leader.id, "trait": key }))
            }))
        },
    )
}

/// The species of the empires that no edit has taken, each with the edit `make` finds for it.
fn edit_species(
    run: &mut Run,
    what: &str,
    make: impl Fn(&SpeciesView, &[SpeciesTraitView]) -> Option<Edit>,
) -> Tried {
    let defs: Vec<SpeciesTraitView> = run.call("get_species_traits", json!({}))?;
    let mut seen = BTreeSet::new();
    let mut picks = Vec::new();
    for country in run.empires() {
        let held: Vec<EmpireSpecies> = run.call("get_empire_species", json!({ "id": country }))?;
        for species in held {
            let target = Target::Species(species.id);
            if run.taken.contains(&target) || !seen.insert(species.id) {
                continue;
            }
            let species: SpeciesView = run.call("get_species", json!({ "id": species.id }))?;
            picks.extend(make(&species, &defs).map(|edit| (vec![target], edit)));
        }
        if picks.len() >= TRIES {
            break;
        }
    }
    run.first(what, picks)
}

/// A trait with a price that the game offers a species of its class.
pub fn add_species_trait(run: &mut Run) -> Tried {
    edit_species(
        run,
        "no species the install lists a trait for",
        |species, defs| {
            let class = species.class.as_ref()?;
            let pick = defs.iter().find(|def| {
                def.kind == SpeciesTraitKind::Positive
                    && !def.hidden
                    && def.climate.is_none()
                    && !def.barred_classes.contains(class)
                    && !species.traits.contains(&def.key)
                    && !def.opposites.iter().any(|key| species.traits.contains(key))
            })?;
            Some(op(json!({
                "type": "AddSpeciesTrait", "species": species.id, "trait": pick.key,
            })))
        },
    )
}

/// A trait with a price, because the game puts some of the others back.
pub fn remove_species_trait(run: &mut Run) -> Tried {
    edit_species(
        run,
        "no species with a trait that has a price",
        |species, defs| {
            let priced = |key: &&String| {
                defs.iter().any(|def| {
                    def.key == **key
                        && matches!(
                            def.kind,
                            SpeciesTraitKind::Positive | SpeciesTraitKind::Negative
                        )
                })
            };
            let key = species.traits.iter().find(priced)?;
            Some(op(json!({
                "type": "RemoveSpeciesTrait", "species": species.id, "trait": key,
            })))
        },
    )
}

pub fn recruit_leader(run: &mut Run) -> Tried {
    let mut picks = Vec::new();
    for country in run.empires() {
        let pool: LeaderCandidates = run.call("get_leader_candidates", json!({ "id": country }))?;
        let waiting = pool.leaders.iter().map(|leader| leader.id);
        let free = waiting.filter(|&id| !run.taken.contains(&Target::Leader(id)));
        picks.extend(free.map(|leader| {
            let edit = Op::RecruitLeader { leader };
            (vec![Target::Leader(leader)], Edit::of(edit))
        }));
        if picks.len() >= TRIES {
            break;
        }
    }
    run.first("no leader waits to be hired", picks)
}

fn roster(run: &Run, country: u32) -> Result<BTreeSet<Target>, Miss> {
    let leaders: Vec<LeaderView> = run.call("get_leaders", json!({ "id": country }))?;
    Ok(leaders.iter().map(|l| Target::Leader(l.id)).collect())
}

/// Sends the first of `edits`, each of which gives `country` a leader, and takes that leader.
fn give_leader(run: &mut Run, country: u32, what: &str, edits: Vec<Op>) -> Tried {
    let before = roster(run, country)?;
    let picks = (edits.into_iter())
        .map(|op| (Vec::new(), Edit::of(op)))
        .collect();
    run.first(what, picks)?;
    run.taken.extend(&roster(run, country)? - &before);
    Ok(())
}

pub fn add_leader(run: &mut Run) -> Tried {
    let country = run.player()?;
    let classes: Vec<LeaderClassView> = run.call("get_leader_classes", json!({}))?;
    let mut edits = Vec::new();
    for class in classes {
        let args = json!({ "id": country, "class": class.key, "seed": 1 });
        if let Some(leader) = run.call::<Option<NewLeader>>("roll_new_leader", args)? {
            let leader = Box::new(leader);
            edits.push(Op::AddLeader { country, leader });
        }
    }
    let what = "the install rolls no leader for the player";
    give_leader(run, country, what, edits)
}

fn paragons(run: &Run, country: u32) -> Result<Vec<ParagonChoice>, Miss> {
    let choices: Vec<ParagonChoice> = run.call("get_paragons", json!({ "country": country }))?;
    Ok((choices.into_iter())
        .filter(|choice| matches!(choice.state, ParagonState::Absent))
        .collect())
}

pub fn add_paragon(run: &mut Run) -> Tried {
    let country = run.player()?;
    let edits = (paragons(run, country)?.into_iter())
        .filter_map(|choice| match choice.version.offer {
            ParagonOffer::Add { paragon, .. } => Some(Op::AddParagon { country, paragon }),
            _ => None,
        })
        .collect();
    give_leader(run, country, "no paragon the editor adds", edits)
}

/// Gray joins a day into play, so there is no leader to take yet.
pub fn add_gray(run: &mut Run) -> Tried {
    let country = run.player()?;
    let offered = (paragons(run, country)?.iter())
        .any(|choice| matches!(choice.version.offer, ParagonOffer::Gray));
    if !offered {
        return no_target("Gray is in the save already or not in the install");
    }
    run.first("", vec![(Vec::new(), Edit::of(Op::AddGray { country }))])
}

pub fn remove_leader(run: &mut Run) -> Tried {
    edit_leader(
        run,
        "no leader but rulers",
        |leader| !leader.ruler && !leader.heir,
        |_, _, leader| Ok(Some(Edit::of(Op::RemoveLeader { leader: leader.id }))),
    )
}

/// A leader of the player's sent to another empire, else one of another empire's to the player.
pub fn set_leader_empire(run: &mut Run) -> Tried {
    let player = run.player()?;
    let empires = run.empires();
    let Some(&other) = empires.iter().find(|&&id| id != player) else {
        return no_target("the player's is the only empire");
    };
    edit_leader(
        run,
        "no leader but rulers",
        |leader| !leader.ruler && !leader.heir,
        |_, country, leader| {
            let to = if country == player { other } else { player };
            Ok(Some(Edit::of(Op::SetLeaderEmpire {
                leader: leader.id,
                country: to,
            })))
        },
    )
}

pub fn set_pre_ftl_age(run: &mut Run) -> Tried {
    let ages: Vec<String> = run.call("get_pre_ftl_ages", json!({}))?;
    let mut picks = Vec::new();
    for country in run.countries("primitive") {
        let held = run.country(country).preftl_age;
        let at = ages.iter().position(|age| Some(age) == held.as_ref());
        let next = ages.get(at.map_or(0, |at| at + 1)).or(ages.first());
        if let Some(age) = next {
            let args = json!({ "country": country, "age": age });
            picks.push(of_country(
                country,
                Edit::of(run.call("pre_ftl_age_op", args)?),
            ));
        }
    }
    run.first("no pre-FTL civilisation", picks)
}

pub fn delete_pre_ftl(run: &mut Run) -> Tried {
    let picks = (run.countries("primitive").into_iter())
        .map(|country| {
            let leave = json!({ "kind": "planet" });
            let edit = json!({ "type": "DeletePreFtl", "country": country, "leave": leave });
            of_country(country, op(edit))
        })
        .collect();
    run.first("no pre-FTL civilisation", picks)
}

fn knowledge(run: &Run, country: u32, systems: Option<&[u32]>) -> Result<MapKnowledge, Miss> {
    run.call(
        "get_map_knowledge",
        json!({ "id": country, "systems": systems }),
    )
}

/// The first empire that does not know the whole galaxy, and the nearest free systems `unknown`
/// holds for, the player's before another's.
fn unknown_systems(
    run: &Run,
    n: usize,
    unknown: impl Fn(&MapKnowledge) -> bool,
) -> Result<(u32, Vec<u32>), Miss> {
    let near = run.systems();
    for country in std::iter::once(run.player()?).chain(run.empires()) {
        if !unknown(&knowledge(run, country, None)?) {
            continue;
        }
        let mut found = Vec::new();
        for some in near.chunks(50) {
            if !unknown(&knowledge(run, country, Some(some))?) {
                continue;
            }
            for &system in some {
                if unknown(&knowledge(run, country, Some(&[system]))?) {
                    found.push(system);
                }
                if found.len() == n {
                    return Ok((country, found));
                }
            }
        }
    }
    no_target("every empire knows every system")
}

fn unsurveyed(known: &MapKnowledge) -> bool {
    known.bodies_surveyed < known.bodies
}

fn unvisited(known: &MapKnowledge) -> bool {
    known.systems_visited < known.systems
}

pub fn set_surveyed(run: &mut Run) -> Tried {
    let (country, systems) = unknown_systems(run, 1, unsurveyed)?;
    let details = run.details(&systems)?.remove(0);
    for body in details.planets {
        let page: PlanetPage = run.call("get_planet_page", json!({ "id": body.id }))?;
        if !page.surveyors.contains(&country) {
            let edit = json!({
                "type": "SetSurveyed", "country": country, "body": body.id, "surveyed": true,
            });
            return run.first("", vec![(vec![Target::System(details.id)], op(edit))]);
        }
    }
    no_target("no body to survey")
}

pub fn set_surveyed_bodies(run: &mut Run) -> Tried {
    let (country, systems) = unknown_systems(run, 2, unsurveyed)?;
    let args = json!({ "country": country, "systems": systems, "surveyed": true });
    let edit = Edit::of(run.call("survey_op", args)?);
    let targets = systems.into_iter().map(Target::System).collect();
    run.first("", vec![(targets, edit)])
}

pub fn add_visited_system(run: &mut Run) -> Tried {
    let (country, systems) = unknown_systems(run, 1, unvisited)?;
    let system = systems[0];
    let edit = Op::AddVisitedSystem { country, system };
    run.first("", vec![(vec![Target::System(system)], Edit::of(edit))])
}

pub fn add_visited_systems(run: &mut Run) -> Tried {
    let (country, systems) = unknown_systems(run, 3, unvisited)?;
    let targets = systems.iter().copied().map(Target::System).collect();
    let edit = Op::AddVisitedSystems { country, systems };
    run.first("", vec![(targets, Edit::of(edit))])
}

#[derive(Deserialize)]
struct Offer {
    key: String,
    refused: Option<serde_json::Value>,
    places: Option<serde_json::Value>,
}

#[derive(Deserialize)]
struct Holder {
    country: u32,
    held: Option<Vec<HeldPrecursor>>,
}

#[derive(Deserialize)]
struct Precursors {
    empires: Vec<Holder>,
    offers: Vec<Offer>,
}

/// One the empire does not hold. An empire can hold several.
pub fn add_precursor(run: &mut Run) -> Tried {
    let read: Precursors = run.call("get_empire_precursors", json!({}))?;
    let mut picks = Vec::new();
    for holder in &read.empires {
        let held = |key: &String| {
            (holder.held.iter().flatten()).any(|held| match held {
                HeldPrecursor::Given { precursor }
                | HeldPrecursor::Progressed { precursor }
                | HeldPrecursor::Other { precursor } => precursor == key,
            })
        };
        let offers =
            (read.offers.iter()).filter(|offer| offer.refused.is_none() && !held(&offer.key));
        for offer in offers {
            let mut targets = vec![Target::Precursor(holder.country, offer.key.clone())];
            let mut body = None;
            if offer.places.is_some() {
                let args = json!({ "country": holder.country, "precursor": offer.key });
                let planets: Vec<PrecursorPlanetChoice> =
                    run.call("get_precursor_planets", args)?;
                let free = planets.iter().find(|planet| {
                    planet.refused.is_none() && !run.taken.contains(&Target::System(planet.system))
                });
                let Some(planet) = free else { continue };
                targets.push(Target::System(planet.system));
                body = Some(planet.body);
            }
            let args = json!({
                "country": holder.country, "precursor": offer.key, "body": body,
            });
            picks.push((targets, Edit::of(run.call("add_precursor_op", args)?)));
        }
    }
    run.first("no precursor the editor gives", picks)
}

/// The precursors no edit has taken whose story has yet to begin.
fn given_precursors(run: &Run) -> Result<Vec<(u32, String)>, Miss> {
    let read: Precursors = run.call("get_empire_precursors", json!({}))?;
    Ok((read.empires.into_iter())
        .flat_map(|holder| {
            let held = holder.held.unwrap_or_default();
            held.into_iter().map(move |held| (holder.country, held))
        })
        .filter_map(|(country, held)| match held {
            HeldPrecursor::Given { precursor } => Some((country, precursor)),
            _ => None,
        })
        .filter(|(country, key)| {
            !run.taken
                .contains(&Target::Precursor(*country, key.clone()))
        })
        .collect())
}

pub fn remove_precursor(run: &mut Run) -> Tried {
    if given_precursors(run)?.is_empty() {
        run.make_two(add_precursor)?;
    }
    let mut picks = Vec::new();
    for (country, precursor) in given_precursors(run)? {
        let args = json!({ "country": country, "precursor": precursor });
        let edit = Edit::of(run.call("remove_precursor_op", args)?);
        picks.push((vec![Target::Precursor(country, precursor)], edit));
    }
    run.first("no precursor whose story has yet to begin", picks)
}

/// A system flag an event sets, on a system without it.
pub fn add_flag(run: &mut Run) -> Tried {
    let args = json!({ "level": "system", "group": { "kind": "set_by_event" } });
    let rows: Vec<FlagRow> = run.call("get_flags_in", args)?;
    let Some(flag) = rows.iter().find(|row| row.template.is_none()) else {
        return no_target("the install lists no system flag an event sets");
    };
    let picks = (run.systems().into_iter().take(TRIES))
        .filter(|&id| !run.node(id).has_flag(&flag.name))
        .map(|id| {
            let holder = json!({ "kind": "system", "system": id });
            let edit = json!({ "type": "AddFlag", "holder": holder, "name": flag.name });
            (vec![Target::System(id)], op(edit))
        })
        .collect();
    run.first("no system without the flag", picks)
}

pub fn remove_flag(run: &mut Run) -> Tried {
    let picks = (run.systems().into_iter())
        .filter_map(|id| {
            let name = run.node(id).flags.first()?.name.clone();
            let holder = json!({ "kind": "system", "system": id });
            let edit = json!({ "type": "RemoveFlag", "holder": holder, "name": name });
            Some((vec![Target::System(id)], op(edit)))
        })
        .take(TRIES)
        .collect();
    run.first("no system with a flag", picks)
}

pub fn add_event_target(run: &mut Run) -> Tried {
    let picks = (run.systems().into_iter().take(TRIES))
        .map(|id| {
            let target = json!({ "kind": "system", "system": id });
            let edit = json!({
                "type": "AddEventTarget", "name": "patch_day_target", "target": target,
            });
            (vec![Target::System(id)], op(edit))
        })
        .collect();
    run.first("no system but the player's capital", picks)
}

/// Half a year on, which moves every dated value of the save.
pub fn set_date(run: &mut Run) -> Tried {
    let now: Option<GameDate> = run.date.parse().ok();
    let Some(date) = now.and_then(|now| now.add_days(180)) else {
        return no_target("the save's date does not read");
    };
    run.send(Edit::of(Op::SetDate { date }))
}

pub fn set_galaxy_setting(run: &mut Run) -> Tried {
    let Some(held) = run.read(|s| s.graph().settings.clone()) else {
        return no_target("the save has no galaxy settings");
    };
    let strength = (held.crises).map(|held| GalaxySetting::CrisisStrength(held + 0.5));
    let end = (held.end_game_start).map(|held| GalaxySetting::EndGameStart(held + 25));
    let picks = (strength.into_iter().chain(end))
        .map(|setting| (Vec::new(), Edit::of(Op::SetGalaxySetting { setting })))
        .collect();
    run.first("the save holds no crisis strength or end-game year", picks)
}

pub fn set_lgate_outcome(run: &mut Run) -> Tried {
    let Some(gate) = run.read(|s| s.graph().lgate) else {
        return no_target("the galaxy has no L-Gate");
    };
    if gate.opened {
        return no_target("an L-Gate has been opened");
    }
    let picks = [
        LGateOutcome::LDrakes,
        LGateOutcome::GrayTempest,
        LGateOutcome::DessanuConsonance,
        LGateOutcome::Empty,
    ]
    .into_iter()
    .filter(|&outcome| outcome != gate.outcome)
    .map(|outcome| (Vec::new(), Edit::of(Op::SetLGateOutcome { outcome })))
    .collect();
    run.first("no other outcome", picks)
}
