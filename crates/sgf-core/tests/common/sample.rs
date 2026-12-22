//! A sample save and what a random edit can aim at in it.

use sgf_core::entity::{PlanetPage, get_planet_page};
use sgf_core::projections::galaxy::SystemNode;
use sgf_core::session::Session;
use sgf_core::views::details::BodyRole;

/// A body of the save as it opened.
pub struct Body {
    pub id: u32,
    pub system: u32,
    pub role: BodyRole,
}

/// A sample save and what the generators pick from that a step cannot cheaply read.
pub struct Sample {
    pub label: &'static str,
    /// The save as it opened, its details not built: many ops rebuild them when they are,
    /// which costs tens of times what writing the bytes does.
    pub session: Session,
    pub bodies: Vec<Body>,
    pub fleets: Vec<u32>,
    /// Clear places for an added system, each with the system nearest it to lay a lane to.
    pub spots: Vec<((f64, f64), u32)>,
}

impl Sample {
    pub fn new(label: &'static str, session: Session) -> Self {
        let details = super::warm(session.clone()).details().expect("details");
        let graph = session.graph();
        let bodies = graph
            .order
            .iter()
            .filter_map(|&system| Some((system, details.raw(system)?)))
            .flat_map(|(system, raw)| {
                raw.planets.iter().map(move |planet| Body {
                    id: planet.id,
                    system,
                    role: planet.role,
                })
            })
            .collect();
        let fleets = graph
            .order
            .iter()
            .filter_map(|&system| details.raw(system))
            .flat_map(|raw| raw.fleets.iter().map(|fleet| fleet.id))
            .collect();
        let spots = super::free_spots(&session, 6, 40.0)
            .into_iter()
            .map(|(x, y)| {
                let near = graph
                    .systems
                    .values()
                    .min_by(|a, b| distance(a, (x, y)).total_cmp(&distance(b, (x, y))))
                    .expect("a system");
                ((x, y), near.id)
            })
            .collect();
        Self {
            label,
            session,
            bodies,
            fleets,
            spots,
        }
    }

    /// The first of up to 32 bodies of `roles`, from the `at`th on, whose page `wanted`
    /// accepts.
    pub fn body(
        &self,
        session: &Session,
        roles: &[BodyRole],
        at: u32,
        wanted: impl Fn(&PlanetPage) -> bool,
    ) -> Option<(u32, PlanetPage)> {
        let ids: Vec<u32> = self
            .bodies
            .iter()
            .filter(|body| roles.contains(&body.role))
            .map(|body| body.id)
            .collect();
        let start = at as usize % ids.len().max(1);
        ids.iter()
            .cycle()
            .skip(start)
            .take(ids.len().min(32))
            .find_map(|&id| {
                let page = get_planet_page(session.doc(), id).ok()?;
                wanted(&page).then_some((id, page))
            })
    }
}

pub fn distance(system: &SystemNode, (x, y): (f64, f64)) -> f64 {
    (system.x - x).hypot(system.y - y)
}
