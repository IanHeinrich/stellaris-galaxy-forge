//! The relics of the install, and those of a save's empires.

use serde::{Deserialize, Serialize};
use sgf_core::entity::{self, EntityError};
use sgf_core::session::Session;
use sgf_core::views::relics::EmpireRelics;
use ts_rs::TS;

use crate::GameData;
use crate::empires::technology_offers::Researcher;
use crate::generate::layouts::SaveFacts;
use crate::registries::relics::{RelicBonus, RelicDef};

/// A relic an empire can have.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelicView {
    pub key: String,
    /// Its localised name, or the key made readable.
    pub name: String,
    /// What the game says of it, with its icon and colour markup.
    pub description: Option<String>,
    /// A texture key; `None` when the install has no picture for it.
    pub icon: Option<String>,
    /// Whether part of what it does needs the events that give it in the game.
    pub event_bound: bool,
    /// The mod whose definition of it the game uses; `None` for the base game's.
    pub source: Option<String>,
}

/// The relics of an empire, and of the others.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelicsView {
    /// Each by the save's own key, in the order it got them.
    pub held: Vec<String>,
    /// The other empires that have any, by id.
    pub elsewhere: Vec<EmpireRelics>,
    /// What having each of the install's relics does for this empire, in definition order; empty
    /// without game data.
    pub effects: Vec<RelicEffects>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelicEffects {
    pub relic: String,
    /// A line each, as the game's tooltip prints them.
    pub lines: Vec<String>,
}

impl RelicsView {
    /// The relics of save country `id` of `session` and of its other empires; `None` for a country
    /// that researches nothing, such as a space creature, which can have none.
    pub fn without_game_data(session: &Session, id: u32) -> Result<Option<Self>, EntityError> {
        if entity::get_technologies(session.doc(), id)?.is_none() {
            return Ok(None);
        }
        let (own, elsewhere): (Vec<_>, Vec<_>) = entity::get_relics(session.doc())?
            .into_iter()
            .partition(|empire| empire.country == id);
        Ok(Some(Self {
            held: own.into_iter().flat_map(|empire| empire.relics).collect(),
            elsewhere,
            effects: Vec::new(),
        }))
    }
}

/// The game's words for a relic that does nothing, "N/A".
const NOTHING: &str = "LABEL_NA";

impl GameData {
    /// Every relic, in definition order.
    pub fn relic_views(&self) -> Vec<RelicView> {
        let view = |def: &RelicDef| RelicView {
            key: def.key.clone(),
            name: self.loc.name_or_readable(&def.key),
            description: self.loc.rich_whole(&format!("{}_desc", def.key)),
            icon: def.icon.as_deref().and_then(|icon| self.icon_key(icon)),
            event_bound: def.event_bound,
            source: self.layout.mod_of(&def.source),
        };
        self.empires.relics.iter().map(view).collect()
    }

    /// The relics of save country `id` of `session` and of its other empires, with what each does
    /// for it. A bonus it is not the kind of empire for is left out. `None` for a country that
    /// researches nothing.
    pub fn relics_view(
        &self,
        session: &Session,
        id: u32,
    ) -> Result<Option<RelicsView>, EntityError> {
        let doc = session.doc();
        let Some(view) = RelicsView::without_game_data(session, id)? else {
            return Ok(None);
        };
        let Some(held) = entity::get_technologies(doc, id)? else {
            return Ok(None);
        };
        let government = entity::get_government(doc, id)?;
        let past = entity::get_empire_past(doc, id)?;
        let save = SaveFacts::read(session);
        let graph = session.graph();
        let empire = Researcher::new(
            self,
            government.as_ref(),
            &past,
            &held,
            &save,
            graph.global_flags.iter().map(|flag| flag.name.as_str()),
            !graph.player_countries.contains(&id),
        );
        let effects = |def: &RelicDef| RelicEffects {
            relic: def.key.clone(),
            lines: (def.bonuses.iter())
                .filter(|bonus| bonus.when.evaluate(&empire) != Some(false))
                .flat_map(|bonus| self.bonus_lines(bonus))
                .collect(),
        };
        Ok(Some(RelicsView {
            effects: self.empires.relics.iter().map(effects).collect(),
            ..view
        }))
    }

    fn bonus_lines(&self, bonus: &RelicBonus) -> Vec<String> {
        let modifiers = (bonus.modifiers.iter())
            .filter(|(key, _)| self.loc.names_modifier(key))
            .map(|(key, value)| self.loc.modifier_line(key, *value));
        let text = bonus.text.iter().filter(|key| *key != NOTHING);
        modifiers
            .chain(text.flat_map(|key| self.loc.whole_lines(key)))
            .collect()
    }
}
