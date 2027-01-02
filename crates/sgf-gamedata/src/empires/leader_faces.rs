//! Which portrait a leader is drawn with. The save gives the whole of it for a leader with a
//! `design`: one made in the empire creator, or a paragon. For any other it names a portrait or
//! a group of them, and the game picks the face, its colours and its clothes by a rule nobody
//! has found. Here the install's own triggers narrow each choice to what they allow the leader,
//! and the leader's id picks among what is left, so a leader keeps one face.

use sgf_core::rng::unit;
use sgf_core::views::leaders::{LeaderEmpire, LeaderFace, LeaderView};
use sgf_core::views::species::EmpireSpecies;

use crate::GameData;
use crate::condition::{Condition, Subject};
use crate::registries::portraits::{AssetSelector, PortraitGroup, Wardrobe};
use crate::registries::scripted_triggers::ScriptedTriggers;
use crate::rng::Rng;
use crate::textures::TextureKey;

/// The trigger that dresses a commander of armies apart from an admiral.
const GENERAL_UNIFORM: &str = "leader_should_wear_general_uniform";
/// The gender of a leader whose species has none, for whom a save writes no `gender`.
const NO_GENDER: &str = "indeterminable";
/// The gender a save writes for a species that has both.
pub(crate) const BOTH_GENDERS: &str = "not_set";

/// A choice the leader's id settles, each drawn apart from the others.
#[derive(Clone, Copy)]
enum Choice {
    Portrait = 1,
    Texture,
    Clothes,
    Attachment,
}

/// A leader as a portrait's triggers see them.
#[derive(Clone, Copy)]
struct Sitter<'a> {
    leader: &'a LeaderView,
    empire: &'a LeaderEmpire,
    triggers: &'a ScriptedTriggers,
    /// Whether [`GENERAL_UNIFORM`] holds: the leader is on a planet, in an army of the empire's
    /// or on a transport.
    general: bool,
}

impl Subject for Sitter<'_> {
    fn leaf(&self, leaf: &Condition) -> Option<bool> {
        let Self { leader, empire, .. } = self;
        let is = |have: Option<&String>, want: &String| have.map(|have| have == want);
        match leaf {
            Condition::Is(key, want) => match key.as_str() {
                "gender" => Some(leader.gender.as_deref().unwrap_or(NO_GENDER) == want),
                "leader_class" => Some(leader.class == *want),
                "has_leader_flag" => Some(leader.flags.contains(want)),
                "has_government" => is(empire.government.as_ref(), want),
                "has_authority" => is(empire.authority.as_ref(), want),
                "is_species_class" => is(empire.species_classes.get(&leader.species?), want),
                _ => None,
            },
            Condition::Call(name, want) if name == "is_ruler" => Some(leader.ruler == *want),
            Condition::Exists(scope) if reached(scope) => Some(true),
            _ => None,
        }
    }

    fn scope(&self, key: &str) -> Option<&dyn Subject> {
        reached(key).then_some(self)
    }

    fn triggers(&self) -> Option<&ScriptedTriggers> {
        Some(self.triggers)
    }

    fn known_trigger(&self, name: &str) -> Option<bool> {
        (name == GENERAL_UNIFORM).then_some(self.general)
    }
}

/// Whether `scope` is one a [`Sitter`] answers for: the leader's empire or species.
fn reached(scope: &str) -> bool {
    matches!(scope, "owner" | "species")
}

/// A leader's portrait being chosen.
struct Picking<'a> {
    sitter: Sitter<'a>,
    /// The leader is on a ship, which may be a transport.
    aboard: bool,
    /// Nothing so far was drawn, or rested on what the save and the install do not say.
    settled: bool,
}

impl<'a> Picking<'a> {
    fn new(leader: &'a LeaderView, empire: &'a LeaderEmpire, gd: &'a GameData) -> Self {
        let posted = |kind: &str| leader.posting.as_ref().is_some_and(|at| at.kind == kind);
        Self {
            sitter: Sitter {
                leader,
                empire,
                triggers: &gd.scripted_triggers,
                general: posted("planet") || posted("army"),
            },
            aboard: posted("ship"),
            settled: true,
        }
    }

    fn judge(&mut self, when: &Condition) -> bool {
        let answer = when.evaluate(&self.sitter);
        self.settled &= answer.is_some();
        if self.aboard {
            let general = Sitter {
                general: true,
                ..self.sitter
            };
            self.settled &= when.evaluate(&general) == answer;
        }
        answer == Some(true)
    }

    /// One place of `count`, the same for this leader every time.
    fn draw(&mut self, choice: Choice, count: usize) -> usize {
        if count < 2 {
            return 0;
        }
        self.settled = false;
        let share = unit(u64::from(self.sitter.leader.id), choice as u32);
        ((share * count as f64) as usize).min(count - 1)
    }

    /// The place `saved` names of `count`. One the install does not have leaves the choice
    /// open, but for the first, which a save writes for a portrait with nothing to choose.
    fn saved(&mut self, saved: Option<u32>, count: usize) -> Option<usize> {
        let at = usize::try_from(saved?).ok();
        let held = at.filter(|at| *at < count);
        self.settled &= held.is_some() || at == Some(0);
        held
    }

    /// The member of `group` the leader is, of those `known` has.
    fn member<'g>(
        &mut self,
        group: &'g PortraitGroup,
        known: impl Fn(&str) -> bool,
    ) -> Option<&'g str> {
        let mut allowed: Vec<&str> = Vec::new();
        for members in group.members(self.sitter.leader.ruler) {
            if self.judge(&members.when) {
                if members.alone {
                    allowed.clear();
                }
                allowed.extend(members.portraits.iter().map(String::as_str));
            }
        }
        allowed.retain(|name| known(name));
        match allowed.len() {
            0 => group.default.as_deref().filter(|name| known(name)),
            count => allowed.get(self.draw(Choice::Portrait, count)).copied(),
        }
    }

    /// The texture of `selector` the save names, else the one its triggers give the leader.
    fn worn(
        &mut self,
        choice: Choice,
        saved: Option<u32>,
        selector: Option<&AssetSelector>,
    ) -> usize {
        let count = selector.map_or(0, |selector| selector.textures.len());
        if let Some(at) = self.saved(saved, count) {
            return at;
        }
        let Some(selector) = selector else {
            return 0;
        };
        let Wardrobe { default, options } = selector.wardrobe(self.sitter.leader.ruler);
        for outfit in options.iter().filter(|o| !o.textures.is_empty()) {
            if self.judge(&outfit.when) {
                return outfit.textures[self.draw(choice, outfit.textures.len())];
            }
        }
        *default
    }
}

/// A leader of species `id` who holds no office, and an empire that has them.
fn unattached(
    id: u32,
    portrait: String,
    class: Option<String>,
    gender: Option<String>,
) -> (LeaderView, LeaderEmpire) {
    let one = LeaderView {
        id,
        portrait,
        gender,
        species: Some(id),
        ..LeaderView::default()
    };
    let empire = LeaderEmpire {
        species_classes: class.map(|class| (id, class)).into_iter().collect(),
        ..LeaderEmpire::default()
    };
    (one, empire)
}

impl GameData {
    /// Gives each of `leaders`, those of `empire`, the portrait to draw them with. One whose
    /// portrait this install lacks, or draws as a flat picture, keeps none.
    pub fn resolve_leader_faces(&self, leaders: &mut [LeaderView], empire: &LeaderEmpire) {
        for leader in leaders {
            leader.face = self.leader_face(leader, empire);
        }
    }

    /// The portrait to draw `species` with: that of a leader of it who holds no office. `None`
    /// where a leader would have none.
    pub fn species_face(
        &self,
        species: u32,
        portrait: String,
        class: Option<String>,
        gender: Option<String>,
    ) -> Option<LeaderFace> {
        let gender = gender.filter(|gender| gender != BOTH_GENDERS);
        let (one, empire) = unattached(species, portrait, class, gender);
        self.leader_face(&one, &empire)
    }

    /// Gives each of `list` the portrait [`Self::species_face`] draws it with.
    pub fn resolve_species_faces(&self, list: &mut [EmpireSpecies]) {
        for species in list {
            let look = species.look.clone();
            species.face = self.species_face(look.id, look.portrait, look.class, look.gender);
        }
    }

    /// The portrait of a leader of a species of class `class` with portrait `name`: that one, or
    /// for a group one of its members they can have. `None` when the install has none to draw.
    pub(crate) fn drawn_portrait(
        &self,
        name: &str,
        class: Option<&str>,
        gender: Option<&str>,
        rng: &mut Rng,
    ) -> Option<String> {
        let drawn =
            |name: &str| (self.empires.portraits.get(name)).is_some_and(|p| p.entity.is_some());
        let Some(group) = self.empires.portraits.group(name) else {
            return drawn(name).then(|| name.to_owned());
        };
        let id = rng.next_u64() as u32;
        let owned = |text: Option<&str>| text.map(str::to_owned);
        let (one, empire) = unattached(id, name.to_owned(), owned(class), owned(gender));
        let member = Picking::new(&one, &empire, self).member(group, drawn);
        member.map(str::to_owned)
    }

    fn leader_face(&self, leader: &LeaderView, empire: &LeaderEmpire) -> Option<LeaderFace> {
        let portraits = &*self.empires.portraits;
        let mut picking = Picking::new(leader, empire, self);
        let design = leader
            .design
            .as_ref()
            .filter(|design| portraits.get(&design.portrait).is_some());
        picking.settled &= design.is_some() == leader.design.is_some();
        let name = match design {
            Some(design) => design.portrait.as_str(),
            // A group often has the name of one of its portraits.
            None => match portraits.group(&leader.portrait) {
                Some(group) => picking.member(group, |name| portraits.get(name).is_some())?,
                None => leader.portrait.as_str(),
            },
        };
        let portrait = portraits.get(name)?;
        portrait.entity.as_ref()?;
        picking.settled &= !portrait.evolves;
        let (texture, clothes, attachment) = design.map_or((None, None, None), |design| {
            (design.texture, design.clothes, design.attachment)
        });
        let count = portrait.character_textures.len();
        let texture = picking
            .saved(texture, count)
            .unwrap_or_else(|| picking.draw(Choice::Texture, count));
        let selector = |name: &Option<String>| portraits.selector(name.as_deref());
        let clothes = picking.worn(
            Choice::Clothes,
            clothes,
            selector(&portrait.clothes_selector),
        );
        let attachment = picking.worn(
            Choice::Attachment,
            attachment,
            selector(&portrait.attachment_selector),
        );
        Some(LeaderFace {
            key: TextureKey::portrait(name, [texture, clothes, attachment])?.to_string(),
            exact: picking.settled,
        })
    }
}
