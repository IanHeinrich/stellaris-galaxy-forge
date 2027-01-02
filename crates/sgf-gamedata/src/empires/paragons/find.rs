//! The leaders the scripts offer for hire, looked for in the events that hire them out and in
//! those that lead there.

use std::collections::{HashMap, HashSet, VecDeque};

use sgf_core::cst::Node;

use super::gate::Offer;
use super::made::{Hire, Made, Offered, Species, sets_country_flag};
use super::read::{At, Reader, Scope, Thing, World};
use crate::GameData;
use crate::condition::Condition;
use crate::install::script::find_deep;
use crate::install::walk::{self, Scan, Script, once};
use crate::registries::leader_traits::LeaderTraitKind;
use crate::scripts::index::{FALLEN_EMPIRES_DIR, ParsedScript, SiteKind};
use crate::scripts::said::SaidEffect;
use crate::scripts::scope::SAVES_TARGET;

/// The tag of the option that hires the leader a window offers, and of the one that turns them
/// away.
pub(crate) const HIRE: &str = "hire_leader";
const DISMISS: &str = "dismiss_leader";

/// The on_action of an empire whose ethics changed.
const ETHICS_CHANGED: &str = "on_country_ethos_changed";

/// The most events looked through for the one that made a leader another hires out, and of those
/// that hiring them fires.
pub(super) const MAKERS: usize = 64;

/// Every leader the option of an event tagged [`HIRE`] takes on, in the order of their files,
/// then every one who takes turns with a ship or an army.
pub(crate) fn offered(gd: &GameData) -> Vec<Offered> {
    let mut found = Vec::new();
    let mut walks = Walks::default();
    for file in gd.scripts.hire_files() {
        let Some(parsed) = gd.scripts.parsed(file) else {
            continue;
        };
        for event in parsed.root.children() {
            let src = &parsed.src;
            let hires = tagged(event, HIRE, src);
            let Some(id) = event.find("id", src).and_then(|id| id.scalar_str(src)) else {
                continue;
            };
            let wins = (gd.scripts.event(id))
                .is_some_and(|loc| loc.file == *file && event.span().range().contains(&loc.offset));
            if !wins || hires.is_empty() {
                continue;
            }
            let (offer_flags, unsure_flags) = turned_away(gd, &parsed, event);
            for option in hires {
                let Some((mut made, mut hire)) = hired(gd, &mut walks, &parsed, id, event, option)
                else {
                    continue;
                };
                made.unsure |= unsure_flags;
                let offer = Offer {
                    gd,
                    parsed: &parsed,
                    id,
                    event,
                    option,
                };
                let mut flags = offer_flags.clone();
                for flag in offer.flags_on_the_way() {
                    if offer.closed_by(&Condition::GlobalFlag(flag.clone())) {
                        once(&mut flags, flag);
                    }
                }
                flags.retain(|flag| !hire.undone.contains(flag));
                for (flag, conditional) in std::mem::take(&mut hire.cleared) {
                    match flags.iter().position(|held| *held == flag) {
                        Some(at) => {
                            made.unsure |= conditional;
                            flags.remove(at);
                        }
                        None => {
                            let left =
                                SaidEffect::new("remove_global_flag", Some(&flag), conditional);
                            once(&mut hire.left_out, left);
                        }
                    }
                }
                for (flag, conditional) in std::mem::take(&mut hire.set) {
                    let known = flags.contains(&flag);
                    if known || !hire.story || offer.closed_by(&Condition::GlobalFlag(flag.clone()))
                    {
                        made.unsure |= conditional;
                        once(&mut flags, flag);
                    } else {
                        let left = SaidEffect::new("set_global_flag", Some(&flag), conditional);
                        once(&mut hire.left_out, left);
                    }
                }
                hire.global_flags = flags;
                made.template_target =
                    (made.template_target.take()).filter(|target| offer.waits_on_target(target));
                for flag in std::mem::take(&mut made.hired_flags) {
                    let read = Condition::Is("has_leader_flag".to_owned(), flag.clone());
                    let theirs = !hire.story
                        || made.target.as_ref() == Some(&flag)
                        || offer.shares(&flag)
                        || offer.closed_by(&read);
                    if !theirs {
                        let left = SaidEffect::new("set_leader_flag", Some(&flag), false);
                        once(&mut hire.left_out, left);
                        made.flags.retain(|held| *held != flag);
                    }
                }
                found.push(Offered {
                    made,
                    hire,
                    takes_turns: false,
                    file: file.clone(),
                });
            }
        }
    }
    found.extend(taking_turns(gd));
    found
}

/// The leader flags the events of [`ETHICS_CHANGED`] look for: a leader with one of them loses
/// heart or leaves when the empire's ethics change.
pub(crate) fn flags_minding_ethics(gd: &GameData) -> HashSet<String> {
    let mut flags = HashSet::new();
    for id in gd.scripts.events_fired_by(ETHICS_CHANGED) {
        let Some(event) = gd.scripts.event_script(id) else {
            continue;
        };
        let script = event.script(&gd.variables);
        let scripts = Some(&*gd.scripts);
        walk::scan(&script, event.node(), scripts, &mut |statement| match (
            statement.key,
            statement.value,
        ) {
            ("NOT" | "NOR", _) => Scan::Skip,
            ("has_leader_flag", Some(flag)) => {
                flags.insert(flag.to_owned());
                Scan::Skip
            }
            _ => Scan::Enter,
        });
    }
    flags
}

/// What walking a whole event left, by event, for the events a hire's leader is looked for in.
type Walks = HashMap<String, World>;

/// Each `option` of `event` with `tag = <tag>`.
pub(super) fn tagged<'n>(event: &'n Node, tag: &'n str, src: &'n [u8]) -> Vec<&'n Node> {
    let has = |option: &&Node| {
        let mut tags = option.find_all("tag", src);
        tags.any(|each| each.scalar_str(src) == Some(tag))
    };
    event.find_all("option", src).filter(has).collect()
}

/// The global flags the options of `event` that turn the leader away take back, which the game
/// set as it offered them, and whether that depends on a condition.
fn turned_away(gd: &GameData, parsed: &ParsedScript, event: &Node) -> (Vec<String>, bool) {
    let script = parsed.script(&gd.variables);
    let mut reader = Reader::new(gd, World::default());
    reader.hire = Some(Hire::default());
    let at = At::of_event(event, &parsed.src);
    for option in tagged(event, DISMISS, &parsed.src) {
        walk::block(&mut reader, &script, &at, option);
    }
    let hire = reader.hire.unwrap_or_default();
    let conditional = hire.cleared.iter().any(|(_, conditional)| *conditional);
    let flags = hire.cleared.into_iter().map(|(flag, _)| flag).collect();
    (flags, conditional || reader.world.lost)
}

/// The leader `option` of event `id` hires, made in that event or in one it follows on.
fn hired(
    gd: &GameData,
    walks: &mut Walks,
    parsed: &ParsedScript,
    id: &str,
    event: &Node,
    option: &Node,
) -> Option<(Made, Hire)> {
    let script = parsed.script(&gd.variables);
    let run = |world: World| {
        let mut reader = Reader::new(gd, world);
        let at = At::of_event(event, &parsed.src);
        reader.blocks(&script, &at, event, &["immediate"]);
        reader.offered = reader.world.leaders.clone();
        // Who is hired is still read when making them ran out.
        reader.statements = 0;
        reader.hire = Some(std::mem::take(&mut reader.world.before).always());
        walk::block(&mut reader, &script, &at, option);
        reader.blocks(&script, &at, event, &["after"]);
        reader.follow_fired();
        reader
    };
    let mut reader = run(World::default());
    if reader.hired().is_none() {
        let wanted = reader.hire.take()?.wanted;
        reader = run(maker(gd, walks, parsed, id, &wanted)?);
    }
    let mut made = reader.hired()?;
    if made.species.is_empty()
        && let Some(target) = &made.species_target
    {
        made.species.extend(species_made_for(gd, target));
    }
    made.unsure |= reader.world.lost;
    let fixes_none = |traits: &[String]| {
        let kind = |key| gd.leaders.leader_traits.get(key).map(|def| def.kind);
        (traits.iter()).all(|key| kind(key) == Some(LeaderTraitKind::Subclass))
    };
    made.unsure |= made.rolled && fixes_none(&made.traits);
    let mut hire = reader.hire?;
    hire.state |= made.variables || hire.variables.changed;
    for (flag, _) in &hire.country_flags {
        once(&mut hire.left_out, sets_country_flag(flag));
    }
    for line in &made.left_out {
        once(&mut hire.left_out, line.clone());
    }
    Some((made, hire))
}

/// The species a script makes and saves as global event target `target`, such as that of a fallen
/// empire.
fn species_made_for(gd: &GameData, target: &str) -> Option<Species> {
    let scripts = &gd.scripts;
    let named = scripts
        .references(target)
        .iter()
        .filter_map(|site| match site.kind {
            SiteKind::Event => Some(scripts.event(&site.owner)?.file.clone()),
            SiteKind::ScriptedEffect => Some(scripts.effect(&site.owner)?.file.clone()),
            SiteKind::Initializer | SiteKind::OnAction => None,
        });
    let files = gd.layout.files_in(FALLEN_EMPIRES_DIR).into_iter();
    files.chain(named).find_map(|file| {
        let parsed = scripts.parsed(&file)?;
        let src = &parsed.src;
        let mut makes = Vec::new();
        find_deep(&parsed.root, "create_species", src, &mut makes);
        let node = makes.into_iter().find(|node| {
            let effect = node.find("effect", src);
            let mut saves = effect
                .into_iter()
                .flat_map(|effect| effect.find_all(SAVES_TARGET[0], src));
            saves.any(|name| name.scalar_str(src) == Some(target))
        })?;
        let mut reader = Reader::new(gd, World::default());
        let at = At {
            scope: Scope::Other,
            root: Scope::Other,
            branch: 0,
        };
        reader.create_species(&parsed.script(&gd.variables), &at, node);
        reader.world.species.into_iter().next()
    })
}

/// What an event that makes the leader one of `wanted` names left: the events that lead to
/// event `id`, the nearest first, then those of its file that name the target, then any other
/// that does. What the other events that lead there may do to them is noted on them.
fn maker(
    gd: &GameData,
    walks: &mut Walks,
    parsed: &ParsedScript,
    id: &str,
    wanted: &[String],
) -> Option<World> {
    let mut makes = |event: &str| {
        let world = walks
            .entry(event.to_owned())
            .or_insert_with(|| whole_event(gd, event).unwrap_or_default());
        let named = |target: &String| matches!(world.targets.get(target), Some(Thing::Leader(_)));
        wanted.iter().any(named).then(|| world.clone())
    };
    let mut found = None;
    let mut between = Vec::new();
    let mut seen = HashSet::from([id.to_owned()]);
    let mut next = VecDeque::from([id.to_owned()]);
    while let Some(event) = next.pop_front() {
        for caller in gd.scripts.callers_of(&event) {
            if seen.len() < MAKERS && seen.insert(caller.clone()) {
                if let Some(world) = makes(caller) {
                    found.get_or_insert(world);
                } else {
                    between.push(caller.clone());
                    next.push_back(caller.clone());
                }
            }
        }
    }
    let mut world = found.or_else(|| {
        let src = &parsed.src;
        let names_one = |event: &&Node| {
            let text = String::from_utf8_lossy(&src[event.span().range()]);
            wanted.iter().any(|target| text.contains(target.as_str()))
        };
        let in_file = parsed.root.children().iter();
        let in_file = in_file
            .filter(names_one)
            .filter_map(|event| event.find("id", src)?.scalar_str(src));
        let elsewhere = wanted
            .iter()
            .flat_map(|target| gd.scripts.references(target))
            .map(|site| site.owner.as_str());
        in_file.chain(elsewhere).take(MAKERS).find_map(&mut makes)
    })?;
    for event in between {
        may_change(gd, &event, &mut world);
    }
    Some(world)
}

/// What event `id` leaves, each of its options a branch of its own.
fn whole_event(gd: &GameData, id: &str) -> Option<World> {
    let mut reader = Reader::new(gd, World::default());
    reader.event(id, None, false)?;
    Some(reader.world)
}

/// Note on each leader of `world` what event `id` would do to them if it ran before the hire.
fn may_change(gd: &GameData, id: &str, world: &mut World) {
    let mut reader = Reader::new(gd, world.clone());
    if reader.event(id, None, true).is_none() {
        return;
    }
    world.lost |= reader.world.lost;
    for (made, changed) in world.leaders.iter_mut().zip(&reader.world.leaders) {
        made.unsure |= !changed.alike(made);
        for line in &changed.left_out {
            once(&mut made.left_out, line.clone());
        }
    }
}

/// The leaders the scripted effects make as they put a ship or an army away.
fn taking_turns(gd: &GameData) -> Vec<Offered> {
    let mut found = Vec::new();
    for effect in gd.scripts.effects() {
        let mut makes = Vec::new();
        find_deep(&effect.node, "create_leader", &effect.src, &mut makes);
        if makes.is_empty() {
            continue;
        }
        let mut reader = Reader::new(gd, World::default());
        let at = At {
            scope: Scope::Empire,
            root: Scope::Empire,
            branch: 0,
        };
        walk::block(&mut reader, &Script::of_def(effect), &at, &effect.node);
        let made = reader.world.leaders.into_iter();
        found.extend(made.filter(|made| made.in_turn).map(|made| Offered {
            made,
            hire: Hire::default(),
            takes_turns: true,
            file: effect.file.clone(),
        }));
    }
    found
}
