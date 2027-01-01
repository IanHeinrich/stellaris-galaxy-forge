//! What an edit needs from the player's install: the parts of an op that only the game's files
//! know, filled in before it is applied, and what a session is told of the install.

use sgf_core::cst;
use sgf_core::entity::{EntityAddr, EntityKind, get_diplomacy, get_entity_source, get_government};
use sgf_core::message::Message;
use sgf_core::ops::{
    ClassChange, Op, PlanetClassRule, PreFtlRemains, SystemRadii, TombWorld, WarFlags,
};
use sgf_core::session::Session;
use sgf_core::views::{ErrorKind, SgfError};

use crate::GameData;
use crate::construction::body_marks::with_body_marks;
use crate::construction::ring_world::ring_world_types;
use crate::empires::leader_offer::leader_level_op;
use crate::generate::layouts::SaveFacts;
use crate::generate::model_built;
use crate::views::CivicSeat;

/// Why an edit could not take what it needs from the install.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum CompleteError {
    /// A planet class change, whose rules only the install has.
    NoGameData,
    NoClass(String),
    /// A batch with an edit filled in from the document after one that may change what it reads.
    OneAtATime,
}

impl CompleteError {
    /// The failure as the player reads it; `Display` is its English.
    pub fn message(&self) -> Message {
        match self {
            Self::NoGameData => Message::new("errors.no_game_data")
                .arg("action", Message::new("errors.action.change_planet_class")),
            Self::NoClass(class) => Message::new("errors.no_planet_class").arg("class", class),
            Self::OneAtATime => Message::new("errors.batch_one_at_a_time"),
        }
    }
}

impl std::fmt::Display for CompleteError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.message().fmt(f)
    }
}

impl From<CompleteError> for SgfError {
    fn from(e: CompleteError) -> Self {
        match e {
            CompleteError::NoGameData => {
                Self::no_game_data(Message::new("errors.action.change_planet_class"))
            }
            e => Self::new(ErrorKind::Op, e.message()),
        }
    }
}

impl GameData {
    /// `op`, an edit to `session`'s document, with what it needs from the install filled in from
    /// `gd`. What the op names already is kept, but for the two class rules of a planet class
    /// change, which are the install's whatever the caller sent. A megastructure type change that
    /// names the types it may take is kept whole. Each op of a batch is filled in from the document
    /// as it stands before the batch, so one that reads the document is refused unless it comes
    /// first or after ops it is [`apart`] from. Without game data a planet class change is refused
    /// and any other op is left as it is.
    pub fn complete(gd: Option<&Self>, session: &Session, op: Op) -> Result<Op, CompleteError> {
        match (op, gd) {
            (Op::Batch { description, ops }, gd) => Ok(Op::Batch {
                description,
                ops: Self::members(gd, session, ops)?,
            }),
            (
                Op::SetBodyClass {
                    body,
                    from,
                    to,
                    districts,
                    model,
                },
                gd,
            ) => {
                let gd = gd.ok_or(CompleteError::NoGameData)?;
                let (from, to) = (gd.class_rule(&from.class)?, gd.class_rule(&to.class)?);
                Ok(Op::SetBodyClass {
                    body,
                    districts: match districts.is_empty() {
                        true => gd.district_changes(&from.class, &to.class),
                        false => districts,
                    },
                    model: model.or_else(|| model_built(gd, session, body, &to)),
                    from,
                    to,
                })
            }
            (op, Some(gd)) => Ok(gd.filled(session, op)),
            (op, None) => Ok(op),
        }
    }

    /// The ops of a batch, each completed.
    fn members(
        gd: Option<&Self>,
        session: &Session,
        ops: Vec<Op>,
    ) -> Result<Vec<Op>, CompleteError> {
        let mut members = Vec::with_capacity(ops.len());
        for op in ops {
            let reads = gd.is_some_and(|gd| gd.reads_document(&op));
            if reads && !members.iter().all(|earlier| apart(earlier, &op)) {
                return Err(CompleteError::OneAtATime);
            }
            members.push(Self::complete(gd, session, op)?);
        }
        Ok(members)
    }

    /// Whether [`Self::complete`] fills `op` in from the document. A removed civic is left out: its
    /// seat is looked up there, but no edit gives an empire a seat, and the op passes over one that
    /// has gone.
    fn reads_document(&self, op: &Op) -> bool {
        match op {
            Op::DeleteMegastructure {
                dismantle, marks, ..
            } => dismantle.is_none() || marks.is_empty(),
            Op::MoveMegastructure { marks, .. } => marks.is_empty(),
            Op::SetMegastructureType { kinds, .. } => kinds.is_empty(),
            Op::SetBodyClass {
                to, model: None, ..
            } => self
                .planet_class_rule(&to.class)
                .is_some_and(|to| matches!(to.change, ClassChange::Structure(_))),
            Op::SetPreFtlAge { start, .. } => start.is_empty(),
            Op::DeleteWar { flags, .. } => flags.is_empty(),
            Op::DeletePreFtl {
                leave: PreFtlRemains::TombWorld(world),
                ..
            } => *world == TombWorld::default(),
            Op::SetLeaderLevel { offer, .. } => offer.is_empty(),
            _ => false,
        }
    }

    /// Tell `session` what `gd` says of the systems, stars, names and ring worlds of its
    /// document. Without game data systems take the base game's sizes, and stars and ring worlds
    /// go by their keys.
    pub fn fit(gd: Option<&Self>, session: &mut Session) {
        session.set_radii(gd.map_or(SystemRadii::VANILLA, |gd| gd.galaxy.system_radii));
        session.set_star_classes(gd.map(Self::session_star_classes).unwrap_or_default());
        session.set_names(gd.map(Self::session_names).unwrap_or_default());
        session.set_ring_world_types(gd.map(ring_world_types).unwrap_or_default());
    }

    /// Read what rolling a new leader draws on, which the first roll otherwise reads from disk.
    pub fn read_recruits(&self) {
        self.recruits();
    }

    fn class_rule(&self, class: &str) -> Result<PlanetClassRule, CompleteError> {
        self.planet_class_rule(class)
            .ok_or_else(|| CompleteError::NoClass(class.to_owned()))
    }

    /// `op` with each part its caller left empty as the install has it.
    fn filled(&self, session: &Session, op: Op) -> Op {
        match with_body_marks(self, session, op) {
            Op::DeleteMegastructure {
                megastructure,
                dismantle: None,
                marks,
            } => Op::DeleteMegastructure {
                megastructure,
                dismantle: session
                    .save("errors.doing.read_megastructure_type")
                    .ok()
                    .and_then(|save| save.megastructure_kind(megastructure))
                    .and_then(|kind| {
                        Some(self.structures.megastructures.get(&kind)?.dismantle.clone())
                    })
                    .filter(|dismantle| !dismantle.is_empty()),
                marks,
            },
            Op::DeleteRingWorld {
                system,
                radius,
                rings: None,
            } => Op::DeleteRingWorld {
                system,
                radius,
                rings: Some(self.ring_flags().to_vec()),
            },
            Op::SetPreFtlAge {
                country,
                age,
                name,
                start,
            } if start.is_empty() => match self.set_pre_ftl_age(session, country, &age).op {
                Op::SetPreFtlAge {
                    name: given, start, ..
                } => Op::SetPreFtlAge {
                    country,
                    age,
                    name: name.or(given),
                    start,
                },
                op => op,
            },
            Op::DeletePreFtl {
                country,
                leave: PreFtlRemains::TombWorld(world),
            } if world == TombWorld::default() => self.delete_pre_ftl(session, country, true).op,
            Op::DeleteWar { war, truce, flags } if flags.is_empty() => Op::DeleteWar {
                flags: self.war_flags(session, war),
                war,
                truce,
            },
            Op::SetStoredResource {
                country,
                resource,
                amount,
                after,
            } if after.is_empty() => Op::SetStoredResource {
                after: (self.empires.strategic_resources.iter())
                    .map(|def| def.key.clone())
                    .take_while(|key| *key != resource)
                    .collect(),
                country,
                resource,
                amount,
            },
            Op::RemoveCivic {
                country,
                civic,
                seat: None,
            } => Op::RemoveCivic {
                seat: self.seat_held(session, country, &civic),
                country,
                civic,
            },
            Op::SetLeaderLevel {
                leader,
                level,
                offer,
                top_level,
            } => Op::SetLeaderLevel {
                offer: match offer.is_empty() {
                    true => self.leader_offer(session, leader, level),
                    false => offer,
                },
                leader,
                level,
                top_level: top_level.or(Some(self.leaders.leader_picks.top_level)),
            },
            Op::AddDigSite {
                body,
                site_type,
                difficulty,
                days,
            } => Op::AddDigSite {
                body,
                site_type,
                difficulty,
                days: days.or(Some(self.bodies.dig_site_days)),
            },
            Op::AddPrecursor {
                country,
                precursor,
                name,
                body,
                mut start,
            } => {
                if let Some(site) = &mut start.planet.dig_site {
                    site.days = site.days.or(Some(self.bodies.dig_site_days));
                }
                Op::AddPrecursor {
                    country,
                    precursor,
                    name,
                    body,
                    start,
                }
            }
            Op::AddLeaderTrait {
                leader,
                r#trait,
                replaces,
            } if replaces.is_empty() => Op::AddLeaderTrait {
                replaces: (self.leaders.leader_traits.lower(&r#trait).into_iter())
                    .map(str::to_owned)
                    .collect(),
                leader,
                r#trait,
            },
            op => op,
        }
    }

    /// The first of the trait picks a raise of `leader` to `level` brings; none for a leader no
    /// country owns.
    fn leader_offer(&self, session: &Session, leader: u32, level: u32) -> Vec<String> {
        let op = employer(session, leader)
            .and_then(|country| leader_level_op(Some(self), session, country, leader, level).ok());
        match op {
            Some(Op::SetLeaderLevel { offer, .. }) => offer,
            _ => Vec::new(),
        }
    }

    /// The galaxy's flags that change as war `war` ends.
    fn war_flags(&self, session: &Session, war: u32) -> WarFlags {
        let wars = get_diplomacy(session.doc()).wars;
        (wars.into_iter().find(|each| each.id == war))
            .and_then(|war| self.empires.war_goals.get(&war.attackers.goal?))
            .map(|goal| goal.flags.clone())
            .unwrap_or_default()
    }

    /// The council seat of country `country` that goes with its civic `civic`.
    fn seat_held(&self, session: &Session, country: u32, civic: &str) -> Option<String> {
        let held = get_government(session.doc(), country).ok()??;
        let view = self.government_view(held, &SaveFacts::read(session));
        let civic = view.civics.into_iter().find(|row| row.civic == civic)?;
        match civic.seat {
            CivicSeat::Picked { seat } => Some(seat),
            _ => None,
        }
    }
}

/// Whether `op` reads nothing `earlier` changes: they are one kind of edit of two things, and that
/// kind reads only what it is of. A megastructure's new type or place is not, since it says what
/// the edit of another beside it leaves.
fn apart(earlier: &Op, op: &Op) -> bool {
    match (earlier, op) {
        (
            Op::DeleteMegastructure {
                megastructure: a, ..
            },
            Op::DeleteMegastructure {
                megastructure: b, ..
            },
        )
        | (Op::SetBodyClass { body: a, .. }, Op::SetBodyClass { body: b, .. })
        | (Op::SetPreFtlAge { country: a, .. }, Op::SetPreFtlAge { country: b, .. })
        | (Op::DeleteWar { war: a, .. }, Op::DeleteWar { war: b, .. })
        | (Op::DeletePreFtl { country: a, .. }, Op::DeletePreFtl { country: b, .. })
        | (Op::SetLeaderLevel { leader: a, .. }, Op::SetLeaderLevel { leader: b, .. }) => a != b,
        _ => false,
    }
}

/// The country save leader `leader` names as theirs, which may only have them for hire.
fn employer(session: &Session, leader: u32) -> Option<u32> {
    let addr = EntityAddr::new(EntityKind::Leader, leader);
    let source = get_entity_source(session.doc(), addr).ok()?;
    let src = source.text.as_bytes();
    let root = cst::parse(src, 0).ok()?;
    let country = root.children().first()?.find("country", src)?;
    country.scalar_str(src)?.parse().ok()
}
