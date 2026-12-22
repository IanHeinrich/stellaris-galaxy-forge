//! What a save keeps of an empire's government.

use crate::cst::Node;
use crate::document::Document;
use crate::entity::facts::leader_roster::species_row;
use crate::entity::facts::reference;
use crate::format::save::write::government;
use crate::keys;
use crate::projections::read;
use crate::views::government::{EmpireGovernment, FounderSpecies};

/// The one ethic the game treats as a gestalt consciousness, whatever else defines one.
const GESTALT: &str = "ethic_gestalt_consciousness";

/// The government of the country `node`; `None` for a country without one or without an ethos,
/// such as a space creature.
pub(crate) fn of_country(doc: &Document, node: &Node, src: &[u8]) -> Option<EmpireGovernment> {
    let ethics = government::ethics(node, src).filter(|ethics| !ethics.is_empty())?;
    let government = government::government(node, src)?;
    let owned = |node: &Node, key| read::scalar(node, key, src).map(str::to_owned);
    Some(EmpireGovernment {
        authority: owned(government, keys::AUTHORITY),
        gestalt: ethics.iter().any(|ethic| ethic == GESTALT),
        ethics,
        civics: government::listed(government, keys::CIVICS, src),
        origin: owned(government, keys::ORIGIN),
        seats: government::listed(government, keys::PICKED_COUNCIL_TYPES, src),
        country_type: read::text(node, keys::TYPE, src),
        nomadic: read::scalar(node, keys::IS_NOMADIC, src) == Some("yes"),
        graphical_culture: owned(node, keys::GRAPHICAL_CULTURE),
        founder: reference(node, keys::FOUNDER_SPECIES_REF, src).and_then(|id| founder(doc, id)),
    })
}

fn founder(doc: &Document, id: u32) -> Option<FounderSpecies> {
    let (species, src) = species_row(doc, id)?;
    let traits = species.find(keys::TRAITS, src);
    Some(FounderSpecies {
        class: read::text(&species, keys::CLASS, src),
        traits: traits
            .into_iter()
            .flat_map(|traits| traits.find_all(keys::TRAIT, src))
            .filter_map(|line| Some(line.scalar_str(src)?.to_owned()))
            .collect(),
    })
}
