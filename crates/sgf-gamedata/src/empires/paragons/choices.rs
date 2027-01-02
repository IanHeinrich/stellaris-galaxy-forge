//! The install's paragons as an open save has them, a row for each one a picker lists.

use serde::{Deserialize, Serialize};
use sgf_core::entity::{
    EntityError, GRAY, GrayPresence, event_story, get_government, get_gray_presence,
    get_leader_empire, get_leaders, get_paragon_presence, move_leaves_story, story_can_start,
};
use sgf_core::session::Session;
use sgf_core::views::leader_roster::{ParagonHints, ParagonPresence, ParagonStory};
use sgf_core::views::leaders::LeaderView;
use ts_rs::TS;

use super::made::sets_country_flag;
use super::{ParagonOffer, ParagonVersion, ParagonView};
use crate::GameData;
use crate::textures::TextureKey;

/// A paragon as one leader class, and whether the open save has them.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ParagonChoice {
    /// As in [`ParagonView`].
    pub key: String,
    pub name: String,
    pub source: Option<String>,
    pub version: ParagonVersion,
    /// The texture key of their portrait; `None` when it is not known or cannot be drawn.
    pub face: Option<String>,
    pub state: ParagonState,
}

/// Where the open save has a paragon.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ParagonState {
    /// A living leader of country `country`, as its leaders list them.
    Alive {
        country: u32,
        leader: Box<LeaderView>,
        /// Their story waits there and can't start in the empire that asks, so moving them to it
        /// ends it.
        leaves_story: bool,
    },
    /// Gray, whom the game has made: a leader, a ship or an army of empire `country`, or of one
    /// the save does not name.
    Joined {
        country: Option<u32>,
    },
    /// Gray, whom the game makes for empire `country` once it is played on.
    OnTheWay {
        country: u32,
    },
    /// They served an empire and died or left it.
    Gone,
    Absent,
}

impl From<GrayPresence> for ParagonState {
    fn from(presence: GrayPresence) -> Self {
        match presence {
            GrayPresence::Joined { country } => Self::Joined { country },
            GrayPresence::OnTheWay { country } => Self::OnTheWay { country },
            GrayPresence::Absent => Self::Absent,
        }
    }
}

impl GameData {
    /// Each of `views`, those of [`GameData::paragon_views`], as the save has them and as an add
    /// to empire `country` leaves them: without a story that can't start there. Someone
    /// who can be of several classes has a choice for each, but one for the leader they are
    /// while they live, so that nobody is offered twice. Gray is never told by the leader they
    /// may be, who comes and goes as they change form.
    pub fn paragon_choices(
        &self,
        views: Vec<ParagonView>,
        session: &Session,
        country: u32,
    ) -> Result<Vec<ParagonChoice>, EntityError> {
        let asking = country;
        let hints: Vec<ParagonHints> = (views.iter())
            .flat_map(|view| view.versions.iter().map(|version| version.hints.clone()))
            .collect();
        let founder = get_government(session.doc(), country).ok().flatten();
        let own = founder.and_then(|government| Some(government.founder?.class));
        let mut found = get_paragon_presence(session.doc(), &hints)?.into_iter();
        let mut choices = Vec::new();
        for view in views {
            let versions: Vec<_> = view.versions.into_iter().zip(found.by_ref()).collect();
            let choice = |version: ParagonVersion, face, state| ParagonChoice {
                key: view.key.clone(),
                name: view.name.clone(),
                source: view.source.clone(),
                version,
                face,
                state,
            };
            let absent = |mut version: ParagonVersion, state| {
                leave_out_stuck_story(&mut version.offer, session, country);
                self.settle_look(&view.key, &mut version, session, own.as_deref());
                let face = self.paragon_face(version.portrait.as_deref());
                choice(version, face, state)
            };
            if view.key == GRAY.name {
                let state = ParagonState::from(get_gray_presence(session.doc(), session.graph())?);
                let versions = versions.into_iter();
                choices.extend(versions.map(|(version, _)| absent(version, state.clone())));
                continue;
            }
            let mut living: Vec<ParagonChoice> = Vec::new();
            for (version, presence) in &versions {
                let &ParagonPresence::Alive { country, leader } = presence else {
                    continue;
                };
                let leaves_story = move_leaves_story(session.doc(), leader, country, asking);
                let Some(leader) = self.living(session, country, leader)? else {
                    continue;
                };
                let same = living.iter_mut().find(|known| {
                    matches!(&known.state, ParagonState::Alive { leader: held, .. }
                        if held.id == leader.id)
                });
                match same {
                    Some(same) if version.class == leader.class => same.version = version.clone(),
                    Some(_) => {}
                    None => {
                        let face = leader.face.as_ref().map(|face| face.key.clone());
                        let leader = Box::new(leader);
                        let state = ParagonState::Alive {
                            country,
                            leader,
                            leaves_story,
                        };
                        living.push(choice(version.clone(), face, state));
                    }
                }
            }
            if !living.is_empty() {
                choices.append(&mut living);
                continue;
            }
            let gone = versions
                .iter()
                .any(|(_, presence)| *presence == ParagonPresence::Gone);
            let state = match gone {
                true => ParagonState::Gone,
                false => ParagonState::Absent,
            };
            let versions = versions.into_iter();
            choices.extend(versions.map(|(version, _)| absent(version, state.clone())));
        }
        Ok(choices)
    }

    /// Give `version` of paragon `name` the look they have in the save, in an empire whose own
    /// species is of class `own`.
    fn settle_look(
        &self,
        name: &str,
        version: &mut ParagonVersion,
        session: &Session,
        own: Option<&str>,
    ) {
        let ParagonOffer::Add { paragon, .. } = &mut version.offer else {
            return;
        };
        let gender = paragon.gender.as_deref();
        if let Some(look) = self.look_in(name, &version.looks, session, own, gender) {
            paragon.species = look.species;
            paragon.portrait = look.portrait;
            paragon.gender = look.gender;
        }
        version.portrait = Some(paragon.portrait.clone());
    }

    /// Leader `id` of country `country`, with the portrait to draw them with.
    fn living(
        &self,
        session: &Session,
        country: u32,
        id: u32,
    ) -> Result<Option<LeaderView>, EntityError> {
        let leaders = get_leaders(session.doc(), session.graph(), country)?;
        let mut own: Vec<LeaderView> = leaders.into_iter().filter(|l| l.id == id).collect();
        let empire = get_leader_empire(session.doc(), country, &own);
        self.resolve_leader_faces(&mut own, &empire);
        Ok(own.pop())
    }

    /// The look the op writes a paragon of portrait `name` with, the first of each choice.
    fn paragon_face(&self, name: Option<&str>) -> Option<String> {
        let name = name?;
        self.empires.portraits.get(name)?.entity.as_ref()?;
        Some(TextureKey::portrait(name, [0, 0, 0])?.to_string())
    }
}

/// Leave the story out of `offer` when it can't start for country `country`: its event, and the
/// flag that goes with it.
fn leave_out_stuck_story(offer: &mut ParagonOffer, session: &Session, country: u32) {
    let ParagonOffer::Add {
        paragon,
        story,
        left_out,
        ..
    } = offer
    else {
        return;
    };
    let Some(known) = event_story(&paragon.flags).filter(|known| known.story == *story) else {
        return;
    };
    if story_can_start(session.doc(), country, known) {
        return;
    }
    *story = ParagonStory::NotStarted;
    paragon.events.retain(|event| event.event != known.event);
    paragon
        .country_flags
        .retain(|flag| flag != known.country_flag);
    left_out.push(sets_country_flag(known.country_flag).to_string());
}
