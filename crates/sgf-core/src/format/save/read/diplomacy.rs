//! How the empires of a save stand with each other: the relations each country holds, the truces
//! they name, the wars, the federations and the agreements between overlords and subjects.

use std::collections::{BTreeMap, HashMap, HashSet};

use crate::cst::Node;
use crate::document::Document;
use crate::entity::facts::leader::date;
use crate::format::save::added::each_row;
use crate::format::save::read::government::block;
use crate::format::save::read::table_rows::{some_id, some_ids};
use crate::keys;
use crate::projections::galaxy::Skipped;
use crate::projections::read;
use crate::validate::links::Table;
use crate::views::diplomacy::{
    Bloc, BlocHead, Diplomacy, EmpireStanding, EmpireStandingKind, Federation, HeldColony,
    OpinionReason, Pact, Relation, Subject, Truce, War, WarMember, WarSide,
};

/// The key a relation names each pact by, in the order of [`Pact`].
const PACTS: [(Pact, &str); 8] = [
    (Pact::Alliance, keys::ALLIANCE),
    (Pact::Defensive, keys::DEFENSIVE_PACT),
    (Pact::Guarantee, keys::GUARANTEE),
    (Pact::NonAggression, keys::NON_AGGRESSION_PLEDGE),
    (Pact::Commercial, keys::COMMERCIAL_PACT),
    (Pact::Research, keys::RESEARCH_AGREEMENT),
    (Pact::Migration, keys::MIGRATION_ACCESS),
    (Pact::Embassy, keys::EMBASSY),
];

pub(crate) const FALLEN_EMPIRE: &str = "fallen_empire";
pub(crate) const AWAKENED_FALLEN_EMPIRE: &str = "awakened_fallen_empire";
/// The `active_status` of an agreement in force.
pub(crate) const ACTIVE: &str = "active";
/// The `call_type` of the country that leads its side of a war.
pub(crate) const PRIMARY: &str = "primary";

/// The diplomacy of `doc`, one row parsed at a time; what can't be read is counted.
pub(crate) fn of_save(doc: &Document) -> Diplomacy {
    let mut skipped = Skipped::default();
    let mut truces = HashMap::new();
    each_row(doc, Table::Truce, &mut skipped, |row, _| {
        truces.insert(row.id, truce(&row.node, row.src));
    });
    let mut wars = Vec::new();
    each_row(doc, Table::War, &mut skipped, |row, _| {
        wars.push(war(row.id, &row.node, row.src));
    });
    let mut federations = Vec::new();
    each_row(doc, Table::Federation, &mut skipped, |row, _| {
        federations.push(federation(row.id, &row.node, row.src));
    });
    let mut subjects = Vec::new();
    each_row(doc, Table::Agreement, &mut skipped, |row, _| {
        subjects.extend(subject(row.id, &row.node, row.src));
    });
    let mut empires = Vec::new();
    let mut relations = Vec::new();
    each_row(doc, Table::Country, &mut skipped, |row, _| {
        empires.extend(standing(row.id, &row.node, row.src));
        let manager = block(&row.node, keys::RELATIONS_MANAGER, row.src);
        for held in manager
            .into_iter()
            .flat_map(|manager| manager.find_all(keys::RELATION, row.src))
        {
            relations.extend(relation(row.id, held, row.src, &truces));
        }
    });
    empires.sort_by_key(|empire: &EmpireStanding| empire.country);
    relations.sort_by_key(|relation: &Relation| (relation.country, relation.other));
    Diplomacy {
        empires,
        blocs: blocs(&federations, &subjects),
        relations,
        wars,
        federations,
        subjects,
        unread: u32::try_from(skipped.len()).unwrap_or(u32::MAX),
    }
}

/// The colonies of `countries`, in file order, with who holds each. What can't be read is left out.
pub(crate) fn colonies_of(doc: &Document, countries: &[u32]) -> Vec<HeldColony> {
    let mut found = Vec::new();
    each_row(doc, Table::Planet, &mut Skipped::default(), |row, _| {
        let owner = some_id(&row.node, keys::OWNER, row.src);
        let Some(owner) = owner.filter(|owner| countries.contains(owner)) else {
            return;
        };
        found.push(HeldColony {
            planet: row.id,
            name: read::name(&row.node, row.src),
            owner,
            controller: some_id(&row.node, keys::CONTROLLER, row.src).unwrap_or(owner),
        });
    });
    found
}

/// Whether the country `row` makes pacts. The game gives the module for it to the empires a player
/// or the computer runs, and to no other.
pub(crate) fn makes_pacts(row: &Node, src: &[u8]) -> bool {
    block(row, keys::MODULES, src)
        .is_some_and(|modules| modules.find(keys::STANDARD_DIPLOMACY_MODULE, src).is_some())
}

/// Whether the country `row` is a fallen empire, awake or not.
pub(crate) fn is_fallen(row: &Node, src: &[u8]) -> bool {
    matches!(
        read::scalar(row, keys::TYPE, src),
        Some(FALLEN_EMPIRE | AWAKENED_FALLEN_EMPIRE)
    )
}

/// How `country` deals with others; `None` for one that is no empire.
fn standing(country: u32, row: &Node, src: &[u8]) -> Option<EmpireStanding> {
    let kind = match read::scalar(row, keys::TYPE, src) {
        Some(FALLEN_EMPIRE) => EmpireStandingKind::Fallen,
        Some(AWAKENED_FALLEN_EMPIRE) => EmpireStandingKind::Awakened,
        _ if makes_pacts(row, src) => EmpireStandingKind::Empire,
        _ => return None,
    };
    Some(EmpireStanding { country, kind })
}

/// What `country` holds of the country `held` names; `None` when the two have not met.
fn relation(
    country: u32,
    held: &Node,
    src: &[u8],
    truces: &HashMap<u32, Truce>,
) -> Option<Relation> {
    if !set(held, keys::COMMUNICATIONS, src) {
        return None;
    }
    Some(Relation {
        country,
        other: some_id(held, keys::COUNTRY, src)?,
        level: read::scalar_f64(held, keys::RELATION_CURRENT, src),
        reasons: (held.find_all(keys::MODIFIER, src))
            .filter_map(|reason| {
                Some(OpinionReason {
                    modifier: read::scalar(reason, keys::MODIFIER, src)?.to_owned(),
                    value: number(reason, keys::VALUE, src),
                })
            })
            .collect(),
        trust: number(held, keys::TRUST, src),
        favours: read::scalar_u32(held, keys::NUM_FAVORS, src).unwrap_or_default(),
        pacts: (PACTS.into_iter())
            .filter(|&(_, key)| set(held, key, src))
            .map(|(pact, _)| pact)
            .collect(),
        rival: set(held, keys::IS_RIVAL, src),
        closed_borders: set(held, keys::CLOSED_BORDERS, src),
        truce: some_id(held, keys::TRUCE, src).and_then(|id| truces.get(&id).cloned()),
    })
}

/// Whether `key` of `node` is on: some are written `yes`, some `1`, and one that is off is left
/// out.
fn set(node: &Node, key: &str, src: &[u8]) -> bool {
    read::scalar(node, key, src).is_some_and(|value| !matches!(value, "no" | "0"))
}

fn number(node: &Node, key: &str, src: &[u8]) -> f64 {
    read::scalar_f64(node, key, src).unwrap_or_default()
}

fn truce(row: &Node, src: &[u8]) -> Truce {
    Truce {
        since: date(row, keys::START_DATE, src),
        kind: read::text(row, keys::TRUCE_TYPE, src),
    }
}

fn war(id: u32, row: &Node, src: &[u8]) -> War {
    let side = |members, goal, exhaustion, forced_peace| WarSide {
        members: block(row, members, src)
            .map_or(&[][..], Node::children)
            .iter()
            .filter_map(|member| war_member(member, src))
            .collect(),
        goal: block(row, goal, src)
            .and_then(|goal| Some(read::scalar(goal, keys::TYPE, src)?.to_owned())),
        exhaustion: number(row, exhaustion, src),
        forced_peace: date(row, forced_peace, src),
    };
    War {
        id,
        name: read::name(row, src),
        since: date(row, keys::START_DATE, src),
        attackers: side(
            keys::ATTACKERS,
            keys::ATTACKER_WAR_GOAL,
            keys::ATTACKER_WAR_EXHAUSTION,
            keys::ATTACKER_FORCE_PEACE_DATE,
        ),
        defenders: side(
            keys::DEFENDERS,
            keys::DEFENDER_WAR_GOAL,
            keys::DEFENDER_WAR_EXHAUSTION,
            keys::DEFENDER_FORCE_PEACE_DATE,
        ),
    }
}

fn war_member(member: &Node, src: &[u8]) -> Option<WarMember> {
    Some(WarMember {
        country: some_id(member, keys::COUNTRY, src)?,
        leader: read::scalar(member, keys::CALL_TYPE, src) == Some(PRIMARY),
        caller: some_id(member, keys::CALLER, src),
    })
}

fn federation(id: u32, row: &Node, src: &[u8]) -> Federation {
    let progression = block(row, keys::FEDERATION_PROGRESSION, src);
    let progress = |key| progression.map_or(0.0, |progression| number(progression, key, src));
    Federation {
        id,
        name: read::name(row, src),
        kind: progression.map_or_else(String::new, |progression| {
            read::text(progression, keys::FEDERATION_TYPE, src)
        }),
        leader: some_id(row, keys::LEADER, src),
        members: some_ids(row, keys::MEMBERS, src),
        associates: some_ids(row, keys::ASSOCIATES, src),
        level: progression
            .and_then(|progression| read::scalar_u32(progression, keys::LEVELS, src))
            .unwrap_or_default(),
        experience: progress(keys::EXPERIENCE),
        cohesion: progress(keys::COHESION),
        since: date(row, keys::START_DATE, src),
    }
}

/// The agreement `row` where it is in force.
fn subject(agreement: u32, row: &Node, src: &[u8]) -> Option<Subject> {
    if read::scalar(row, keys::ACTIVE_STATUS, src) != Some(ACTIVE) {
        return None;
    }
    Some(Subject {
        agreement,
        overlord: some_id(row, keys::OWNER, src)?,
        subject: some_id(row, keys::TARGET, src)?,
        preset: block(row, keys::TERM_DATA, src).map_or_else(String::new, |terms| {
            read::text(terms, keys::AGREEMENT_PRESET, src)
        }),
        since: date(row, keys::DATE_ADDED, src),
    })
}

/// The countries that stand together. A country goes with its own federation first, and one
/// outside any goes where its overlord goes.
fn blocs(federations: &[Federation], subjects: &[Subject]) -> Vec<Bloc> {
    let joined: HashMap<u32, u32> = federations
        .iter()
        .flat_map(|each| each.members.iter().map(|&member| (member, each.id)))
        .collect();
    let overlords: HashMap<u32, u32> = (subjects.iter())
        .map(|each| (each.subject, each.overlord))
        .collect();
    let head = |country: u32| {
        let mut at = country;
        let mut passed = HashSet::from([at]);
        loop {
            if let Some(&federation) = joined.get(&at) {
                return BlocHead::Federation(federation);
            }
            // A damaged save could have two countries each the other's overlord.
            match overlords.get(&at) {
                Some(&overlord) if passed.insert(overlord) => at = overlord,
                _ => return BlocHead::Overlord(at),
            }
        }
    };
    let mut countries: Vec<u32> = (joined.keys().copied())
        .chain(
            subjects
                .iter()
                .flat_map(|each| [each.overlord, each.subject]),
        )
        .collect();
    countries.sort_unstable();
    countries.dedup();
    let mut found: BTreeMap<BlocHead, Vec<u32>> = BTreeMap::new();
    for country in countries {
        found.entry(head(country)).or_default().push(country);
    }
    let in_order = (federations.iter())
        .filter_map(|each| found.remove_entry(&BlocHead::Federation(each.id)))
        .collect::<Vec<_>>();
    (in_order.into_iter().chain(found))
        .map(|(head, countries)| Bloc { head, countries })
        .collect()
}
