//! The cross-references a save holds between its tables: every id one entry names stands
//! for a live entry, and the two ends of a link name each other. A save is checked as
//! bytes and their index, so the check reads the file as opened and as written alike.
//!
//! Each rule is one row of [`RULES`] with its class. [`IssueCode::ReferenceBroken`] is for a
//! rule the game was seen to crash or to break a wormhole without, as `docs/format-notes.md`
//! records, and only for the entries that evidence is about. Every other rule is an
//! [`IssueCode::ReferenceMismatch`]: the game itself leaves some of them broken for a while.
//! A finding is an error in the first case and a warning in the second, or a note where
//! an op leaves the link to the game. The key a missing row is reported under, and what it may
//! name, come from the table of [`super::links`].
//! Lanes and bypasses that share a slot are the validator's.

mod read;
mod rules;
mod table;

use crate::message::{Message, MessageList};
use crate::projections::galaxy::ProjectionError;
use crate::scan::Index;

use super::links::Place;
use super::{Issue, IssueCode, Severity};
use read::{Kind, Ref, Save};

/// What is known of a save that breaks a rule: the code and the severity its findings take.
#[derive(Clone, Copy)]
struct Class {
    code: IssueCode,
    severity: Severity,
}

/// One rule: its class, and the check that finds what breaks it.
struct Rule {
    class: Class,
    check: fn(&mut Findings),
}

const BROKEN: Class = Class {
    code: IssueCode::ReferenceBroken,
    severity: IssueCode::ReferenceBroken.severity(),
};
const MISMATCH: Class = Class {
    code: IssueCode::ReferenceMismatch,
    severity: IssueCode::ReferenceMismatch.severity(),
};
/// A link an op leaves broken on purpose, as the game fills it in on load or lets it stand:
/// the bypasses of a wormhole pair `AddWormholePair` adds, and a nebula's line for a system
/// `DeleteSystem` takes. A save never asks about one.
const LEFT: Class = Class {
    severity: Severity::Info,
    ..MISMATCH
};

/// Every rule, the ones the game is known to need first.
const RULES: &[Rule] = &[
    Rule {
        class: BROKEN,
        check: rules::system_ids_dense,
    },
    Rule {
        class: BROKEN,
        check: rules::cluster_objects_live,
    },
    Rule {
        class: BROKEN,
        check: rules::colony_planet_live,
    },
    Rule {
        class: BROKEN,
        check: rules::system_bypasses_live,
    },
    Rule {
        class: BROKEN,
        check: rules::stray_bypass,
    },
    Rule {
        class: BROKEN,
        check: rules::wormhole_listed_by_system,
    },
    Rule {
        class: BROKEN,
        check: rules::crash_slots_unique,
    },
    Rule {
        class: BROKEN,
        check: rules::fleet_has_a_ship,
    },
    Rule {
        class: MISMATCH,
        check: rules::colony_planet_names_back,
    },
    Rule {
        class: MISMATCH,
        check: rules::idle_fleet_system_live,
    },
    Rule {
        class: MISMATCH,
        check: rules::starbase_station_live,
    },
    Rule {
        class: MISMATCH,
        check: rules::megastructure_system_live,
    },
    Rule {
        class: MISMATCH,
        check: rules::megastructure_listed_by_system,
    },
    Rule {
        class: LEFT,
        check: rules::owned_bypass_listed,
    },
    Rule {
        class: MISMATCH,
        check: rules::wormhole_system_live,
    },
    Rule {
        class: MISMATCH,
        check: rules::ids_unique,
    },
    Rule {
        class: MISMATCH,
        check: rules::live_slots_unique,
    },
    Rule {
        class: MISMATCH,
        check: rules::system_counter,
    },
    Rule {
        class: MISMATCH,
        check: rules::system_planets_live,
    },
    Rule {
        class: MISMATCH,
        check: rules::planet_listed_once,
    },
    Rule {
        class: MISMATCH,
        check: rules::moon_listed_by_parent,
    },
    Rule {
        class: MISMATCH,
        check: rules::moon_same_system,
    },
    Rule {
        class: MISMATCH,
        check: rules::moons_name_back,
    },
    Rule {
        class: MISMATCH,
        check: rules::planet_deposits_agree,
    },
    Rule {
        class: MISMATCH,
        check: rules::deposit_listed_by_holder,
    },
    Rule {
        class: MISMATCH,
        check: rules::fleet_presence_agrees,
    },
    Rule {
        class: MISMATCH,
        check: rules::idle_fleet_in_presence,
    },
    Rule {
        class: MISMATCH,
        check: rules::fleet_ships_agree,
    },
    Rule {
        class: MISMATCH,
        check: rules::ship_listed_by_fleet,
    },
    Rule {
        class: MISMATCH,
        check: rules::starbase_listed_once,
    },
    Rule {
        class: MISMATCH,
        check: rules::system_ambient_objects,
    },
    Rule {
        class: MISMATCH,
        check: rules::system_orbital_lines,
    },
    Rule {
        class: MISMATCH,
        check: rules::system_colonies,
    },
    Rule {
        class: MISMATCH,
        check: rules::system_wormholes_live,
    },
    Rule {
        class: LEFT,
        check: rules::nebula_systems_live,
    },
    Rule {
        class: MISMATCH,
        check: rules::system_sector_agrees,
    },
    Rule {
        class: MISMATCH,
        check: rules::sector_systems_agree,
    },
    Rule {
        class: MISMATCH,
        check: rules::bypass_owners_agree,
    },
    Rule {
        class: MISMATCH,
        check: rules::megastructure_bypass_agrees,
    },
    Rule {
        class: MISMATCH,
        check: rules::wormhole_bypass_live,
    },
    Rule {
        class: MISMATCH,
        check: rules::bypass_links_agree,
    },
    Rule {
        class: MISMATCH,
        check: rules::planet_owners_live,
    },
    Rule {
        class: MISMATCH,
        check: rules::owner_lists_planet,
    },
    Rule {
        class: MISMATCH,
        check: rules::country_lists_live,
    },
    Rule {
        class: MISMATCH,
        check: rules::planet_station_live,
    },
];

/// How many rules the check holds a save to.
pub const RULE_COUNT: usize = RULES.len();

/// Every reference of the save `src`, indexed as `index`, that breaks a rule, sorted as the
/// validator sorts its issues. An entry that can't be read counts as there, and what it holds as
/// unknown. Refused only when a section holding a table can't be read.
pub fn check(src: &[u8], index: &Index) -> Result<Vec<Issue>, ProjectionError> {
    let save = Save::read(src, index)?;
    let mut issues = Vec::new();
    for rule in RULES {
        let mut findings = Findings {
            save: &save,
            found: Vec::new(),
        };
        (rule.check)(&mut findings);
        issues.extend(findings.found.into_iter().map(|(message, systems)| {
            let Class { code, severity } = rule.class;
            Issue::at(severity, code, message, systems)
        }));
    }
    super::sort(&mut issues);
    Ok(issues)
}

/// What one rule finds, each finding with the live systems of the entries it names.
struct Findings<'s> {
    save: &'s Save,
    found: Vec<(Message, Vec<u32>)>,
}

impl Findings<'_> {
    fn push(&mut self, message: Message, about: &[Ref]) {
        let mut systems = Vec::new();
        for &of in about {
            if let Some(system) = self.save.system_of(of)
                && !systems.contains(&system)
            {
                systems.push(system);
            }
        }
        self.found.push((message, systems));
    }

    /// `holder` names `target` at `place`, and it is gone.
    fn missing(&mut self, holder: Ref, place: &Place, target: Ref) {
        debug_assert!(
            matches!(target.kind, Kind::Row(table) if place.can_name(table)),
            "{} is no {target:?}",
            place.path
        );
        let message = Message::new("validation.references.missing")
            .arg("holder", holder.text())
            .arg("key", place.key())
            .arg("target", target.text());
        self.push(message, &[holder, target]);
    }

    /// `holder`'s `key` names `target`, whose list `list` leaves `holder` out.
    fn unlisted(&mut self, holder: Ref, key: &str, target: Ref, list: &str) {
        let message = Message::new("validation.references.unlisted")
            .arg("holder", holder.text())
            .arg("key", key)
            .arg("target", target.text())
            .arg("list", list);
        self.push(message, &[holder, target]);
    }

    /// No entry of `table` lists `target` in its `list`.
    fn orphan(&mut self, target: Ref, table: Kind, list: &str) {
        let message = Message::new("validation.references.orphan")
            .arg("table", table.path())
            .arg("target", target.text())
            .arg("list", list);
        self.push(message, &[target]);
    }

    /// `holder`'s `key` names `target`, whose `back` names `other` rather than `holder`.
    fn disagree(&mut self, holder: Ref, key: &str, target: Ref, back: &str, other: Option<Ref>) {
        let message = match other {
            Some(other) => {
                Message::new("validation.references.disagree").arg("other", other.text())
            }
            None => Message::new("validation.references.disagree_none"),
        };
        let message = message
            .arg("holder", holder.text())
            .arg("key", key)
            .arg("target", target.text())
            .arg("back", back);
        let mut about = vec![holder, target];
        about.extend(other);
        self.push(message, &about);
    }

    /// `target` stands in the list `list` of each of `holders`, which only one may hold.
    fn listed_twice(&mut self, target: Ref, holders: &[Ref], list: &str) {
        let message = Message::new("validation.references.listed_twice")
            .arg("target", target.text())
            .arg("list", list)
            .arg(
                "holders",
                MessageList::and(holders.iter().map(|h| h.text())),
            );
        let mut about = vec![target];
        about.extend_from_slice(holders);
        self.push(message, &about);
    }
}
