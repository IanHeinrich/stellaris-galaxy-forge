//! The dig sites of `archaeological_sites.sites`: which the save now holds and what each
//! says. Besides its entry, a site is named only by the order of a fleet excavating it.

use crate::NULL_ID;
use crate::cst::Node;
use crate::document::Document;
use crate::format::save::added::{readable_rows, rows};
use crate::format::save::reference::SITE_ON_PLANET;
use crate::keys;
use crate::overlay::Anchor;
use crate::projections::galaxy::{ProjectionError, Skipped};
use crate::projections::read;
use crate::validate::links::Table;

/// What one site's entry says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct DigSite {
    pub id: u32,
    /// The `type`, e.g. `site_lost_moments`.
    pub kind: String,
    /// `location.id` when `location.type` is a planet.
    pub planet: Option<u32>,
    /// `index`: the stages finished.
    pub index: u32,
    pub clues: u32,
    /// The current stage's `difficulty`.
    pub difficulty: i32,
    /// An `excavator_fleet` other than the null id.
    pub excavating: bool,
    /// A `last_excavator_country` other than the null id, a `last_roll` other than 0 or a
    /// `completed`: someone has dug it.
    pub dug: bool,
}

/// Site `id` as its entry `node` says, where a planet is a `location` of type `on_planet`.
fn read_site(id: u32, node: &Node, src: &[u8], on_planet: &str) -> DigSite {
    let location = node.find(keys::LOCATION, src);
    let planet = location
        .filter(|l| read::scalar(l, keys::TYPE, src) == Some(on_planet))
        .and_then(|l| read::scalar_u32(l, keys::ID, src));
    DigSite {
        id,
        kind: read::text(node, keys::TYPE, src),
        planet,
        index: read::scalar_u32(node, keys::INDEX, src).unwrap_or(0),
        clues: read::scalar_u32(node, keys::CLUES, src).unwrap_or(0),
        difficulty: read::scalar(node, keys::DIFFICULTY, src)
            .and_then(|d| d.parse().ok())
            .unwrap_or(0),
        excavating: read::scalar(node, keys::EXCAVATOR_FLEET, src)
            .is_some_and(|fleet| fleet != NULL_ID.to_string()),
        dug: read::scalar(node, keys::LAST_EXCAVATOR_COUNTRY, src)
            .is_some_and(|country| country != NULL_ID.to_string())
            || read::scalar(node, keys::LAST_ROLL, src).is_some_and(|roll| roll != "0")
            || node.find(keys::COMPLETED, src).is_some(),
    }
}

/// Every site as its entry now stands, with its statement, in file order. An entry that can't
/// be read refuses them all, because an edit can't tell which planet it is on.
pub(crate) fn sites(doc: &Document) -> Result<Vec<(Anchor, DigSite)>, ProjectionError> {
    let on_planet = SITE_ON_PLANET.kind_in(doc);
    Ok(rows(doc, Table::Site)?
        .into_iter()
        .map(|row| {
            let site = read_site(row.id, &row.node, row.src, &on_planet);
            (row.anchor, site)
        })
        .collect())
}

/// The sites whose entries can be read, in file order.
pub(crate) fn readable(doc: &Document, skipped: &mut Skipped) -> Vec<DigSite> {
    let on_planet = SITE_ON_PLANET.kind_in(doc);
    readable_rows(doc, Table::Site, skipped)
        .iter()
        .map(|row| read_site(row.id, &row.node, row.src, &on_planet))
        .collect()
}

/// The site on planet `planet`, when it has one; refused as [`sites`] is.
pub(crate) fn on_planet(doc: &Document, planet: u32) -> Result<Option<DigSite>, ProjectionError> {
    Ok(sites(doc)?
        .into_iter()
        .map(|(_, site)| site)
        .find(|site| site.planet == Some(planet)))
}

/// The dig site of `sites` on planet `planet`, which refuses another.
pub(crate) fn site_on(sites: &[(Anchor, DigSite)], planet: u32) -> Option<&DigSite> {
    sites
        .iter()
        .find(|(_, site)| site.planet == Some(planet))
        .map(|(_, site)| site)
}
