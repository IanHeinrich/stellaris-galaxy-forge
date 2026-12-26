//! What an edit needs from the player's install: the parts of an op that only the game's files
//! know, filled in before it is applied, and what a session is told of the install.

use sgf_core::cst;
use sgf_core::entity::{EntityAddr, EntityKind, get_entity_source, get_government};
use sgf_core::message::Message;
use sgf_core::ops::{Op, PlanetClassRule, PreFtlRemains, SystemRadii, TombWorld};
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
}

impl CompleteError {
    /// The failure as the player reads it; `Display` is its English.
    pub fn message(&self) -> Message {
        match self {
            Self::NoGameData => Message::new("errors.no_game_data")
                .arg("action", Message::new("errors.action.change_planet_class")),
            Self::NoClass(class) => Message::new("errors.no_planet_class").arg("class", class),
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
    /// `gd`, each op of a batch from the document as it stands before the batch. A planet class
    /// change takes the install's word whatever the caller sent, and is refused without game
    /// data. Any other op keeps what it names already, and without game data all it names.
    pub fn complete(gd: Option<&Self>, session: &Session, op: Op) -> Result<Op, CompleteError> {
        match (op, gd) {
            (Op::Batch { description, ops }, gd) => Ok(Op::Batch {
                description,
                ops: ops
                    .into_iter()
                    .map(|op| Self::complete(gd, session, op))
                    .collect::<Result<_, _>>()?,
            }),
            (Op::SetBodyClass { body, from, to, .. }, gd) => gd
                .ok_or(CompleteError::NoGameData)?
                .class_change(session, body, &from.class, &to.class),
            (op, Some(gd)) => Ok(gd.filled(session, op)),
            (op, None) => Ok(op),
        }
    }

    /// Tell `session` what `gd` says of the systems, stars, names and ring worlds of its
    /// document. Without game data systems take the base game's sizes, and stars and ring worlds
    /// go by their keys.
    pub fn fit(gd: Option<&Self>, session: &mut Session) {
        session.set_radii(gd.map_or(SystemRadii::VANILLA, |gd| gd.system_radii));
        session.set_star_classes(gd.map(Self::session_star_classes).unwrap_or_default());
        session.set_names(gd.map(Self::session_names).unwrap_or_default());
        session.set_ring_world_types(gd.map(ring_world_types).unwrap_or_default());
    }

    /// Read what rolling a new leader draws on, which the first roll otherwise reads from disk.
    pub fn read_recruits(&self) {
        self.recruits();
    }

    fn class_change(
        &self,
        session: &Session,
        body: u32,
        from: &str,
        to: &str,
    ) -> Result<Op, CompleteError> {
        let rule = |class: &str| -> Result<PlanetClassRule, CompleteError> {
            self.planet_class_rule(class)
                .ok_or_else(|| CompleteError::NoClass(class.to_owned()))
        };
        let (from, to) = (rule(from)?, rule(to)?);
        Ok(Op::SetBodyClass {
            body,
            districts: self.district_changes(&from.class, &to.class),
            model: model_built(self, session, body, &to),
            from,
            to,
        })
    }

    /// `op` with each part its caller left empty as the install has it.
    fn filled(&self, session: &Session, op: Op) -> Op {
        match with_body_marks(Some(self), session, op) {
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
                    .and_then(|kind| Some(self.megastructures.get(&kind)?.dismantle.clone()))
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
            Op::SetStoredResource {
                country,
                resource,
                amount,
                after,
            } if after.is_empty() => Op::SetStoredResource {
                after: (self.strategic_resources.iter())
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
            } if offer.is_empty() => employer(session, leader)
                .and_then(|country| {
                    leader_level_op(Some(self), session, country, leader, level).ok()
                })
                .unwrap_or(Op::SetLeaderLevel {
                    leader,
                    level,
                    offer,
                }),
            Op::AddLeaderTrait {
                leader,
                r#trait,
                replaces,
            } if replaces.is_empty() => Op::AddLeaderTrait {
                replaces: (self.leader_traits.lower(&r#trait).into_iter())
                    .map(str::to_owned)
                    .collect(),
                leader,
                r#trait,
            },
            op => op,
        }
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

/// The country save leader `leader` names as theirs, which may only have them for hire.
fn employer(session: &Session, leader: u32) -> Option<u32> {
    let addr = EntityAddr::new(EntityKind::Leader, leader);
    let source = get_entity_source(session.doc(), addr).ok()?;
    let src = source.text.as_bytes();
    let root = cst::parse(src, 0).ok()?;
    let country = root.children().first()?.find("country", src)?;
    country.scalar_str(src)?.parse().ok()
}
