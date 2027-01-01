//! What we read of the empires, leaders and species, for the counts.

use sgf_core::document::Document;
use sgf_core::entity::{
    get_government, get_leader_candidates, get_leaders, get_species, get_stored_resources,
    get_technologies,
};
use sgf_core::session::Session;
use sgf_core::views::species::SpeciesView;

use super::{how_many, total};

pub fn empires(session: &Session) -> Vec<(&'static str, u64)> {
    let (doc, graph) = (session.doc(), session.graph());
    let countries = &graph.countries;
    let governments: Vec<_> = countries
        .iter()
        .filter_map(|c| get_government(doc, c.id).expect("a country"))
        .collect();
    let stores: Vec<_> = countries
        .iter()
        .filter_map(|c| get_stored_resources(doc, c.id).expect("a country"))
        .collect();
    let technologies: Vec<_> = countries
        .iter()
        .filter_map(|c| get_technologies(doc, c.id).expect("a country"))
        .collect();
    let leaders: Vec<_> = countries
        .iter()
        .flat_map(|c| get_leaders(doc, graph, c.id).expect("a country"))
        .collect();
    let species = every_species(doc);
    vec![
        ("countries", countries.len() as u64),
        (
            "colonies owned",
            total(countries, |c| c.colony_count as usize),
        ),
        ("country flags", total(countries, |c| c.flags.len())),
        ("global flags", graph.global_flags.len() as u64),
        ("countries with ethics", governments.len() as u64),
        ("ethics", total(&governments, |g| g.ethics.len())),
        ("civics", total(&governments, |g| g.civics.len())),
        ("council seats", total(&governments, |g| g.seats.len())),
        ("countries with a store", stores.len() as u64),
        ("resources stored", total(&stores, Vec::len)),
        (
            "technologies researched",
            total(&technologies, |t| t.technologies.len()),
        ),
        ("leaders", leaders.len() as u64),
        ("leader traits", total(&leaders, |l| l.traits.len())),
        (
            "leaders with a design",
            how_many(&leaders, |l| l.design.is_some()),
        ),
        (
            "leaders on a council",
            how_many(&leaders, |l| l.council_seat.is_some()),
        ),
        (
            "leaders posted",
            how_many(&leaders, |l| l.posting.is_some()),
        ),
        (
            "leaders for hire",
            total(countries, |c| {
                let pool = get_leader_candidates(doc, c.id).expect("a country");
                pool.leaders.len()
            }),
        ),
        ("species", species.len() as u64),
        ("species traits", total(&species, |s| s.traits.len())),
    ]
}

/// A late game has hundreds of species and each page takes a while, so the cores share them.
fn every_species(doc: &Document) -> Vec<SpeciesView> {
    let ids: Vec<u32> = doc
        .index()
        .entities("species_db")
        .iter()
        .map(|row| u32::try_from(row.id).expect("an id"))
        .collect();
    let threads = std::thread::available_parallelism().map_or(1, usize::from);
    std::thread::scope(|scope| {
        let reads: Vec<_> = ids
            .chunks(ids.len().div_ceil(threads).max(1))
            .map(|ids| {
                scope.spawn(move || {
                    let pages = ids.iter().filter_map(|&id| get_species(doc, id).ok());
                    pages.collect::<Vec<_>>()
                })
            })
            .collect();
        reads
            .into_iter()
            .flat_map(|read| read.join().expect("a thread"))
            .collect()
    })
}
