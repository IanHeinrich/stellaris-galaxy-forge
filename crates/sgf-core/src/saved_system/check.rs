//! What of a [`KeptSystem`] no add takes, or no file may hold.

use super::{
    ANOMALY_CATEGORY, DIG_SITE_TYPE, INNER_RADIUS, KeptDigSite, KeptSystem, MAX_BELTS, MAX_BODIES,
    MAX_DEPOSITS, MAX_FLAGS, MAX_HABITATS, MAX_MEGASTRUCTURES, MAX_MODIFIERS, MAX_ORBIT_LINES,
    MAX_SECTIONS, MAX_VARIABLES, ORBIT_LINE, check_kept_name,
};
use crate::emit::rounded;
use crate::format::save::HABITAT;
use crate::format::save::read::planet_entry::is_habitat_class;
use crate::format::save::ring_world::is_segment;
use crate::format::save::spec_checks::{
    check_contents, check_habitat, check_ring, check_section, check_structure,
};
use crate::format::save::system_spec::{
    BodyKind, BodySpec, PrimaryName, SpecBody, SpecMegastructure,
};
use crate::message::Message;
use crate::ops::rules::modifiers::check_variables;
use crate::ops::rules::{Form, check_text};
use crate::ops::{OpError, RowName};

/// Whether two of `items` are the same.
fn shared<T: PartialEq>(items: impl IntoIterator<Item = T>) -> bool {
    let mut seen = Vec::new();
    for item in items {
        if seen.contains(&item) {
            return true;
        }
        seen.push(item);
    }
    false
}

impl KeptSystem {
    /// Refuse what the add would refuse wherever the system goes, more than a file may hold, and
    /// what `keep_system` never keeps: a segment of a ring world or a habitat among the bodies and
    /// a dig site on a star.
    pub(crate) fn check(&self) -> Result<(), OpError> {
        let bodies = self.bodies();
        let too_much = |b: &&BodySpec| {
            b.deposits.len() > MAX_DEPOSITS
                || b.modifiers.len() > MAX_MODIFIERS
                || b.flags.len() > MAX_FLAGS
                || shared(&b.flags)
        };
        fn bypass(row: &SpecMegastructure) -> Option<&str> {
            row.bypass.as_ref().map(|bypass| bypass.kind.as_str())
        }
        let modifiers = || {
            let timed = self
                .megastructures
                .iter()
                .flat_map(|row| &row.system_modifiers);
            timed.map(|timed| timed.modifier.as_str())
        };
        if bodies.len() > MAX_BODIES
            || self.belts.len() > MAX_BELTS
            || self.flags.len() > MAX_FLAGS
            || shared(&self.flags)
            || self.orbit_lines.len() > MAX_ORBIT_LINES
            || self.anomalies.len() > MAX_BODIES
            || self.dig_sites.len() > MAX_BODIES
            || shared(self.anomalies.iter().map(|anomaly| anomaly.body))
            || shared(self.dig_sites.iter().map(|site| site.body))
            || self.habitats.len() > MAX_HABITATS
            || (self.habitats.iter()).any(|habitat| {
                habitat.deposits.len() > MAX_DEPOSITS || habitat.modifiers.len() > MAX_MODIFIERS
            })
            || self.sections.len() > MAX_SECTIONS
            || (self.sections.iter()).any(|section| {
                section.deposits.len() > MAX_DEPOSITS
                    || section.modifiers.len() > MAX_MODIFIERS
                    || section.flags.len() > MAX_FLAGS
            })
            || self.variables.len() > MAX_VARIABLES
            || self.megastructures.len() > MAX_MEGASTRUCTURES
            || shared(self.megastructures.iter().filter_map(bypass))
            || modifiers().count() > MAX_MODIFIERS
            || shared(modifiers())
            || bodies.iter().any(too_much)
        {
            return Err(OpError::refused(Message::new(
                "errors.saved_system.too_much",
            )));
        }
        let made = |b: &&BodySpec| {
            is_segment(&b.class)
                || is_habitat_class(&b.class)
                || b.flags.iter().any(|flag| flag == HABITAT)
        };
        let on_star = |site: &KeptDigSite| {
            let star = |b: &BodySpec| b.kind == BodyKind::Star;
            site.body == SpecBody::Star || self.body(site.body).is_some_and(star)
        };
        if bodies.iter().any(made) || self.dig_sites.iter().any(on_star) {
            return Err(OpError::refused(Message::new(
                "errors.saved_system.not_carried",
            )));
        }
        let star_name = match &self.star_name {
            PrimaryName::Named(given) => Some(given),
            PrimaryName::Lettered | PrimaryName::System => None,
        };
        let habitats = self.habitats.iter().filter_map(|h| h.name.as_ref());
        let sections = self.sections.iter().filter_map(|s| s.name.as_ref());
        let given = (bodies.iter().filter_map(|b| b.name.as_ref()))
            .chain(habitats)
            .chain(sections);
        check_kept_name(self.name.text())?;
        for given in given.chain(star_name) {
            check_kept_name(given.name.text())?;
        }
        for row in &self.megastructures {
            if let Some(RowName::Own(name)) = &row.name {
                check_kept_name(name.text())?;
            }
        }
        self.check_found()?;
        check_contents(&self.clone().into_spec((0.0, 0.0), false))
    }

    /// Refuse an anomaly, a dig site, an orbit line, a habitat or a megastructure on a body the
    /// system lacks, a key that would break the save's syntax, a radius no line or system has, and
    /// a habitat, ring world section or megastructure [`check_habitat`], [`check_section`] or
    /// [`check_structure`] refuses.
    fn check_found(&self) -> Result<(), OpError> {
        for anomaly in &self.anomalies {
            check_text(ANOMALY_CATEGORY, &anomaly.category, Form::Bare)?;
        }
        for site in &self.dig_sites {
            check_text(DIG_SITE_TYPE, &site.site_type, Form::Bare)?;
        }
        for line in &self.orbit_lines {
            // As the add writes it, so that none is written as 0.
            check_ring(rounded(line.orbit), ORBIT_LINE)?;
        }
        if let Some(radius) = self.inner_radius {
            check_ring(radius, INNER_RADIUS)?;
        }
        self.habitats.iter().try_for_each(check_habitat)?;
        self.sections.iter().try_for_each(check_section)?;
        check_variables(&self.variables)?;
        self.megastructures.iter().try_for_each(check_structure)?;
        let places = (self.anomalies.iter().map(|anomaly| anomaly.body))
            .chain(self.dig_sites.iter().map(|site| site.body))
            .chain(self.orbit_lines.iter().filter_map(|line| line.around))
            .chain(self.habitats.iter().map(|habitat| habitat.host))
            .chain(self.megastructures.iter().filter_map(|row| row.at.body()));
        let held: Vec<SpecBody> = self.order().into_iter().map(|(at, _)| at).collect();
        for at in places {
            if !held.contains(&at) {
                return Err(OpError::refused(
                    Message::new("errors.saved_system.no_body").arg("body", at.named()),
                ));
            }
        }
        Ok(())
    }
}
