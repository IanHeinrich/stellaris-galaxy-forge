//! A save's bodies as game data resolves them: which planet classes are stars, and the star
//! class each star body is drawn as.

use sgf_core::format::save::details::DetailsProjection;
use sgf_core::projections::galaxy::StarClasses;
use sgf_core::views::details::SystemDetails;

use crate::GameData;

impl GameData {
    /// Save system `id`, of star class `star_class`, as `details` read it, resolved through the
    /// install; `None` when they do not hold it.
    pub fn save_system_details(
        &self,
        details: &DetailsProjection,
        id: u32,
        star_class: &str,
    ) -> Option<SystemDetails> {
        let mut resolved = details.resolve(id, self, true)?;
        self.resolve_save_bodies(&mut resolved, star_class);
        Some(resolved)
    }

    /// Save system details with the star class each star is drawn as, in a system of star
    /// class `system`, and whether each body's class draws its own orbit line. Which bodies
    /// are stars is the session's to say, from [`Self::session_star_classes`].
    pub fn resolve_save_bodies(&self, details: &mut SystemDetails, system: &str) {
        for planet in &mut details.planets {
            planet.star_class = self.drawn_star_class(&planet.class, system);
            planet.own_line = self.own_orbit_line(&planet.class);
        }
    }

    /// Whether a body of `class` has a line along its orbit: every class but a star and one
    /// the install defines with `orbit_lines = no`.
    pub fn own_orbit_line(&self, class: &str) -> bool {
        self.planet_classes.get(class).is_none_or(|c| c.orbit_lines)
    }

    /// What the install says of stars, for a session: the planet classes flagged `star`, the
    /// star class each initializer that names one gives a scenario system, and the models that
    /// leave nothing to see of a star.
    pub fn session_star_classes(&self) -> StarClasses {
        StarClasses {
            bodies: Some(
                self.planet_classes
                    .iter()
                    .filter(|c| c.star)
                    .map(|c| c.key.clone())
                    .collect(),
            ),
            initializers: self
                .initializers
                .iter()
                .filter_map(|i| {
                    let class = i.class.as_deref().filter(|c| c.starts_with("sc_"))?;
                    Some((i.name.clone(), class.to_owned()))
                })
                .collect(),
            ordinary: self
                .planet_classes
                .iter()
                .filter(|c| c.is_ordinary_star())
                .map(|c| c.key.clone())
                .collect(),
            hiding: self.models_hiding_stars(),
        }
    }
}
