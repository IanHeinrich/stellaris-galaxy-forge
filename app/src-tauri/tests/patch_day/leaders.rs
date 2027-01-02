//! The edits of leaders and of the traits of species.

use std::collections::BTreeSet;

use serde_json::json;
use sgf_core::ops::{NewLeader, NewParagon, Op};
use sgf_core::views::leader_roster::{LeaderCandidates, ParagonSpecies, ParagonStory};
use sgf_core::views::leaders::LeaderView;
use sgf_core::views::species::{EmpireSpecies, SpeciesView};
use sgf_gamedata::empires::paragons::{ParagonChoice, ParagonOffer, ParagonState};
use sgf_gamedata::registries::leader_traits::LeaderTraitKind;
use sgf_gamedata::views::{LeaderClassView, LeaderTraitView, SpeciesTraitKind, SpeciesTraitView};

use super::run::{Edit, Miss, Run, TRIES, Target, Tried, no_target, op};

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

pub fn set_leader_tier(run: &mut Run) -> Tried {
    const LEGENDARY: &str = "leader_tier_legendary";
    edit_leader(
        run,
        "no leader of another rarity",
        |leader| leader.tier.as_deref().is_some_and(|tier| tier != LEGENDARY),
        |_, _, leader| {
            Ok(Some(Edit::of(Op::SetLeaderTier {
                leader: leader.id,
                tier: LEGENDARY.to_owned(),
            })))
        },
    )
}

pub fn set_leader_immortal(run: &mut Run) -> Tried {
    edit_leader(
        run,
        "no mortal leader",
        |leader| !leader.immortal,
        |_, _, leader| {
            Ok(Some(Edit::of(Op::SetLeaderImmortal {
                leader: leader.id,
                immortal: true,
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

fn add_paragon_who(
    run: &mut Run,
    what: &str,
    want: impl Fn(&NewParagon, ParagonStory) -> bool,
) -> Tried {
    let country = run.player()?;
    let edits = (paragons(run, country)?.into_iter())
        .filter_map(|choice| match choice.version.offer {
            ParagonOffer::Add { paragon, story, .. } if want(&paragon, story) => {
                Some(Op::AddParagon { country, paragon })
            }
            _ => None,
        })
        .collect();
    give_leader(run, country, what, edits)
}

pub fn add_paragon(run: &mut Run) -> Tried {
    add_paragon_who(run, "no paragon the editor adds", |_, _| true)
}

/// Their traits count by a variable of the empire.
pub fn add_counting_paragon(run: &mut Run) -> Tried {
    let what = "no paragon with a variable to add";
    add_paragon_who(run, what, |paragon, _| {
        !paragon.variables.is_empty() && paragon.capital_deposits.is_empty()
    })
}

fn brings_deposit(paragon: &NewParagon) -> bool {
    !paragon.capital_deposits.is_empty()
}

pub fn add_paragon_with_deposit(run: &mut Run) -> Tried {
    let what = "no paragon with a deposit to add";
    add_paragon_who(run, what, |paragon, _| brings_deposit(paragon))
}

pub fn add_paragon_of_held_species(run: &mut Run) -> Tried {
    let what = "no paragon of a species the save holds to add";
    add_paragon_who(run, what, |paragon, _| {
        matches!(paragon.species, ParagonSpecies::Held { .. })
    })
}

pub fn add_paragon_with_story(run: &mut Run) -> Tried {
    let what = "no paragon with a story to add";
    add_paragon_who(run, what, |_, story| story == ParagonStory::Sero)
}

/// The quest opens an event chain, and holds the leader in the empire until it ends.
pub fn add_paragon_with_quest(run: &mut Run) -> Tried {
    let what = "no paragon with a quest to add";
    add_paragon_who(run, what, |_, story| story == ParagonStory::Seralune)
}

/// The leader whose count works through a deposit on the capital, added first when the save has
/// none, so that the count, its flag and the deposit all go with them.
pub fn move_counting_paragon(run: &mut Run) -> Tried {
    let player = run.player()?;
    let counting = |run: &Run| -> Result<Option<(u32, u32)>, Miss> {
        let choices: Vec<ParagonChoice> = run.call("get_paragons", json!({ "country": player }))?;
        Ok(choices.into_iter().find_map(|choice| {
            let brings = matches!(
                &choice.version.offer,
                ParagonOffer::Add { paragon, .. } if brings_deposit(paragon)
            );
            match choice.state {
                ParagonState::Alive {
                    country, leader, ..
                } if brings => Some((country, leader.id)),
                _ => None,
            }
        }))
    };
    if counting(run)?.is_none() {
        add_paragon_with_deposit(run)?;
    }
    let Some((from, leader)) = counting(run)? else {
        return no_target("the paragon just added is not among the empire's");
    };
    let picks = (run.empires().into_iter())
        .filter(|&country| country != from)
        .map(|country| {
            let edit = Op::SetLeaderEmpire { leader, country };
            (vec![Target::Leader(leader)], Edit::of(edit))
        })
        .collect();
    run.first("the player's is the only empire", picks)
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
