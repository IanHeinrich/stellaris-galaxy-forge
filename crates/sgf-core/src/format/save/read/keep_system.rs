//! A save system read back as the [`KeptSystem`] that adds it again, with its unsaved edits, and
//! a count of what an add can't write.

use std::collections::BTreeMap;

use crate::as_u32;
use crate::cst::Node;
use crate::emit::system::{FIXED_NAME_FLAG, PREVENT_ANOMALY_FLAG};
use crate::emit::{coord, rounded};
use crate::entity::facts::planet::made_by_structure;
use crate::format::save::galaxy::starbases::station_fleet;
use crate::format::save::read::bodies::frame_bodies;
use crate::format::save::read::body_specs::{body_name, spec_of};
use crate::format::save::read::keep_megastructures::{Structures, modifiers_left, structures};
use crate::format::save::read::keep_sections::kept_variables;
use crate::format::save::read::planet_entry::{is_habitat, refused_on};
use crate::format::save::read_spec::{belts, bodies, written_angle};
use crate::format::save::ring_world::is_segment;
use crate::format::save::spec_checks::{
    check_belt, check_body, check_moon, check_orbiter, check_ring, check_star_parent,
};
use crate::format::save::system_spec::{
    BodyKind, BodySpec, PrimaryName, SpecAnomaly, SpecBody, SpecOrbitLine, StarLetter, body_spec,
    order, polar,
};
use crate::format::save::{entity, planet_entity, system_statement};
use crate::keys;
use crate::message::Message;
use crate::ops::rules::bodies::check_deposit_kind;
use crate::ops::rules::{Form, check_text, named};
use crate::ops::{
    BodyMarks, BodyName, BodyNaming, GivenName, MegastructureDismantle, OpError, RingMarks, Subject,
};
use crate::projections::geometry::{Body, STORED_ORBIT_SLACK, find, normalised, point};
use crate::projections::name::NameTemplate;
use crate::projections::name::{MOON_NAME, PLANET_NAME};
use crate::projections::read;
use crate::saved_system::{
    ANOMALY_CATEGORY, DIG_SITE_TYPE, INNER_RADIUS, Kept, KeptDigSite, KeptSystem, LayoutFlags,
    LeftBehind, LeftKind, MAX_BELTS, MAX_BODIES, MAX_DEPOSITS, MAX_FLAGS, MAX_MODIFIERS,
    MAX_ORBIT_LINES, ORBIT_LINE, check_kept_name,
};
use crate::session::Session;

const CENTRE: (f64, f64) = (0.0, 0.0);

pub(crate) fn keep(
    s: &Session,
    system: u32,
    gone: &MegastructureDismantle,
    flags: &LayoutFlags,
    carried: &BodyMarks,
) -> Result<Kept, OpError> {
    let anchor = system_statement(&s.doc, system).ok_or(OpError::UnknownSystem(system))?;
    let (node, src) = entity(&s.doc, Subject::System(system), anchor)?;
    let Some(&primary) = bodies(&s.doc, system)?.first() else {
        return Err(OpError::refused(
            Message::new("errors.op.keep_no_bodies").arg("system", named(&s.graph, system)),
        ));
    };
    let name = read::name(&node, src);
    let mut reader = Reader {
        s,
        gone,
        flags,
        frame: frame_bodies(s, system)?,
        primary,
        kept: Vec::new(),
    };
    let (mut star, planets) = reader.read()?;
    let star_name = primary_name(s, primary, &name)?;
    let habitats = reader.habitats(&star, &planets)?;
    let sections = reader.sections()?;
    let structures = reader.structures((&node, src), system, &star, &planets, carried)?;
    let ringed = |kind: &str| s.ring_world_types().is_ring_row(kind);
    let ring = match sections.is_empty() && !structures.kept.iter().any(|row| ringed(&row.kind)) {
        true => &RingMarks::default(),
        false => &flags.ring,
    };
    let (star_node, star_src) = planet_entity(&s.doc, primary)?;
    let star_flags = [&flags.planet[..], &ring.star_flags].concat();
    star.flags = kept_flags(&star_node, star_src, &star_flags);
    let mut left = standing(s, system)?;
    left.extend([
        (LeftKind::Megastructure, structures.left),
        (
            LeftKind::SystemModifier,
            modifiers_left(&node, src, &gone.modifiers, &structures),
        ),
    ]);
    reader.leave_rest(&mut left)?;
    let found = reader.found(system, &star, &planets, &mut left)?;
    let name = match name.literal {
        true => BodyName::Typed(name.key),
        false => BodyName::Fixed(name.key),
    };
    let belts = belts(&s.doc, system)?.into_iter();
    let kept = KeptSystem {
        name: writable(name.clone()).unwrap_or(name),
        star_class: read::text(&node, keys::STAR_CLASS, src),
        initializer: read::text(&node, keys::INITIALIZER, src),
        star_name,
        star,
        planets,
        belts: (belts.filter(|belt| check_belt(belt).is_ok()))
            .take(MAX_BELTS)
            .collect(),
        flags: kept_flags(
            &node,
            src,
            &[&flags.star[..], &structures.flags, &ring.system_flags].concat(),
        ),
        variables: kept_variables(&node, src, &ring.system_variables),
        anomalies: found.anomalies,
        dig_sites: found.dig_sites,
        orbit_lines: found.orbit_lines,
        inner_radius: found.inner_radius,
        habitats,
        sections,
        megastructures: structures.kept,
    };
    kept.check()?;
    if kept.overfills() {
        return Err(OpError::refused(
            Message::new("errors.op.keep_too_large").arg("system", named(&s.graph, system)),
        ));
    }
    let left = left.into_iter().filter(|&(_, count)| count > 0);
    Ok(Kept {
        system: kept,
        left: left
            .map(|(kind, count)| LeftBehind { kind, count })
            .collect(),
    })
}

/// What stands in the system besides its bodies, what is found on them and its megastructures.
fn standing(s: &Session, system: u32) -> Result<BTreeMap<LeftKind, u32>, OpError> {
    let mut left = BTreeMap::new();
    let details = s.details()?;
    let Some(raw) = details.raw(system) else {
        return Ok(left);
    };
    let mut stations = Vec::new();
    for starbase in &raw.starbases {
        stations.extend(station_fleet(&s.doc, starbase.id)?);
    }
    let fleets = raw.fleets.iter().filter(|f| !stations.contains(&f.id));
    let colonies = raw.planets.iter().filter(|p| p.colonised);
    left.extend([
        (LeftKind::Colony, as_u32(colonies.count())),
        (LeftKind::Starbase, as_u32(raw.starbases.len())),
        (LeftKind::Fleet, as_u32(fleets.count())),
        (LeftKind::Wormhole, as_u32(raw.wormholes.len())),
    ]);
    Ok(left)
}

/// How the star `primary` of the system named `system` is named. A name built from variables is
/// its lettering.
fn primary_name(s: &Session, primary: u32, system: &NameTemplate) -> Result<PrimaryName, OpError> {
    let (node, src) = planet_entity(&s.doc, primary)?;
    let name = read::name(&node, src);
    let fixed = flags(&node, src) & FIXED_NAME_FLAG != 0;
    Ok(match body_name(name.clone()) {
        Some(_) if name == *system && !fixed => PrimaryName::System,
        given => match given.and_then(writable) {
            Some(name) => PrimaryName::Named(GivenName { name, fixed }),
            None => PrimaryName::Lettered,
        },
    })
}

/// `name` as the add can write it, with apostrophes for its quotation marks when it has some;
/// `None` when it can't be written so either.
pub(super) fn writable(name: BodyName) -> Option<BodyName> {
    let fits = |name: &BodyName| check_kept_name(name.text()).is_ok();
    if fits(&name) {
        return Some(name);
    }
    let unquoted = |text: String| text.replace('"', "'");
    let name = match name {
        BodyName::Typed(text) => BodyName::Typed(unquoted(text)),
        BodyName::Fixed(key) => BodyName::Fixed(unquoted(key)),
    };
    fits(&name).then_some(name)
}

/// The letter a star named after its system has.
fn star_letter(node: &Node, src: &[u8]) -> Option<StarLetter> {
    let name = read::name(node, src);
    match name.variables.is_empty() {
        true => None,
        false => StarLetter::parse(&name.key),
    }
}

pub(super) fn flags(node: &Node, src: &[u8]) -> u32 {
    read::scalar_u32(node, keys::BINARY_FLAGS, src).unwrap_or(0)
}

/// The flags of `node` that `kept` lists, each once.
pub(super) fn kept_flags(node: &Node, src: &[u8], kept: &[String]) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for flag in read::entity_flags(node, src) {
        if kept.contains(&flag.name)
            && !names.contains(&flag.name)
            && check_text("errors.what.flag", &flag.name, Form::Bare).is_ok()
        {
            names.push(flag.name);
        }
    }
    names.truncate(MAX_FLAGS);
    names
}

/// What a body orbits, which decides what an add takes there.
#[derive(Clone, Copy)]
pub(super) enum Round {
    Centre,
    Star,
    Planet,
    /// A planet of a star.
    StarsPlanet,
}

/// What is found on the bodies kept, and what is drawn about them.
#[derive(Default)]
struct Found {
    anomalies: Vec<SpecAnomaly>,
    dig_sites: Vec<KeptDigSite>,
    orbit_lines: Vec<SpecOrbitLine>,
    inner_radius: Option<f64>,
}

pub(super) struct Reader<'s> {
    pub(super) s: &'s Session,
    gone: &'s MegastructureDismantle,
    pub(super) flags: &'s LayoutFlags,
    pub(super) frame: Vec<Body>,
    primary: u32,
    /// The bodies read so far, each before what orbits it, then the habitats and the
    /// sections of a ring world.
    pub(super) kept: Vec<u32>,
}

impl Reader<'_> {
    /// The star with the planets that name it, and the bodies about the centre.
    fn read(&mut self) -> Result<(BodySpec, Vec<BodySpec>), OpError> {
        let primary = self.primary;
        let body = find(&self.frame, primary).ok_or(OpError::UnknownPlanet(primary))?;
        let (node, src) = planet_entity(&self.s.doc, primary)?;
        if unnatural(&node, src).is_some() {
            return Err(refused_on(self.s, "errors.op.keep_primary", primary));
        }
        let spec = self.spec(body, &node, src, CENTRE, Round::Centre);
        let mut star = BodySpec {
            name: None,
            kind: match spec.kind {
                BodyKind::Asteroid => BodyKind::Planet,
                kind => kind,
            },
            star_letter: star_letter(&node, src),
            ..spec
        };
        check_body(&star)?;
        self.kept.push(primary);
        star.moons = self.about(Some(primary), polar(0.0, 0.0, &star), Round::Star)?;
        Ok((star, self.about(None, CENTRE, Round::Centre)?))
    }

    /// The bodies that name `parent`, or with `None` those that name no body the system lists,
    /// in the order it lists them, but for those the add has no place for.
    fn about(
        &mut self,
        parent: Option<u32>,
        centre: (f64, f64),
        round: Round,
    ) -> Result<Vec<BodySpec>, OpError> {
        let orbits = |b: &&Body| {
            let named = b.parent.filter(|&p| find(&self.frame, p).is_some());
            b.id != self.primary && named == parent
        };
        let bodies: Vec<Body> = self.frame.iter().filter(orbits).copied().collect();
        let mut specs = Vec::new();
        for body in bodies {
            let (node, src) = planet_entity(&self.s.doc, body.id)?;
            let mut spec = self.spec(&body, &node, src, centre, round);
            if self.kept.len() == MAX_BODIES
                || unnatural(&node, src).is_some()
                || refuses(&spec, round)
            {
                continue;
            }
            self.kept.push(body.id);
            let under = match (round, spec.kind) {
                (Round::Centre, BodyKind::Star) => Some(Round::Star),
                (Round::Centre, BodyKind::Planet) => Some(Round::Planet),
                (Round::Star, BodyKind::Planet) => Some(Round::StarsPlanet),
                _ => None,
            };
            if let Some(under) = under {
                let at = polar(centre.0, centre.1, &spec);
                spec.moons = self.about(Some(body.id), at, under)?;
            }
            specs.push(spec);
        }
        Ok(specs)
    }

    /// The body `node` holds, without what orbits it and what of it the add can't write. A moon
    /// has no ring, and one named from the asteroid pool is lettered.
    pub(super) fn spec(
        &self,
        body: &Body,
        node: &Node,
        src: &[u8],
        centre: (f64, f64),
        round: Round,
    ) -> BodySpec {
        let mut new = spec_of(&self.s.doc, node, src, None);
        if matches!(round, Round::Planet | Round::StarsPlanet) {
            new.ring = false;
            if new.naming == BodyNaming::Asteroid {
                new.naming = BodyNaming::Numbered;
            }
        }
        let fits = |text: &String| check_text("errors.what.entity_name", text, Form::Bare).is_ok();
        new.entity_name = new.entity_name.filter(fits);
        new.picture = new.picture.filter(fits);
        (new.deposits).retain(|d| !self.gone.deposits.contains(d) && check_deposit_kind(d).is_ok());
        new.deposits.truncate(MAX_DEPOSITS);
        for modifier in &mut new.modifiers {
            if self.gone.modifiers.contains(&modifier.modifier) {
                modifier.days.clear();
                modifier.multiplier = None;
            }
        }
        (new.modifiers).retain(|m| !m.days.is_empty() || m.feature.is_some());
        new.modifiers.truncate(MAX_MODIFIERS);
        let (orbit, angle) = placed(body, centre);
        let mut spec = body_spec(&new, orbit, angle);
        if self.s.star_classes().is_star_body(&spec.class) {
            spec.kind = BodyKind::Star;
        }
        spec.name = spec.name.and_then(|GivenName { name, fixed }| {
            writable(name).map(|name| GivenName { name, fixed })
        });
        if matches!(round, Round::Centre) && spec.kind == BodyKind::Star {
            spec.star_letter = star_letter(node, src);
        }
        spec.prevent_anomaly = flags(node, src) & PREVENT_ANOMALY_FLAG != 0;
        spec.flags = kept_flags(node, src, &self.flags.planet);
        spec
    }

    /// Where the copy has body `id` of the save, `places` being its bodies; `None` for one left
    /// behind, and for a habitat or a section of a ring world.
    pub(super) fn place<'b>(
        &self,
        places: &[(SpecBody, &'b BodySpec)],
        id: u32,
    ) -> Option<(SpecBody, &'b BodySpec)> {
        let at = self.kept.iter().position(|&kept| kept == id)?;
        places.get(at).copied()
    }

    /// The megastructures of `system`, whose entry is `entry` and whose bodies were read as `star`
    /// and `planets`.
    fn structures(
        &self,
        entry: (&Node, &[u8]),
        system: u32,
        star: &BodySpec,
        planets: &[BodySpec],
        carried: &BodyMarks,
    ) -> Result<Structures, OpError> {
        let places = order(star, planets);
        let details = self.s.details()?;
        let rows = (details.raw(system)).map_or(&[][..], |raw| &raw.megastructures);
        structures(self.s, entry, rows, carried, |id| {
            let (at, _) = self.place(&places, id)?;
            Some((at, find(&self.frame, id)?.at))
        })
    }

    /// What `system` has on the bodies read, `star` and `planets`, the rest of it counted.
    fn found(
        &self,
        system: u32,
        star: &BodySpec,
        planets: &[BodySpec],
        left: &mut BTreeMap<LeftKind, u32>,
    ) -> Result<Found, OpError> {
        let mut found = Found::default();
        let details = self.s.details()?;
        let Some(raw) = details.raw(system) else {
            return Ok(found);
        };
        let places = order(star, planets);
        let place = |id| self.place(&places, id);
        let mut leave = |kind| *left.entry(kind).or_default() += 1;
        for body in &raw.planets {
            let Some(category) = &body.anomaly else {
                continue;
            };
            match place(body.id) {
                Some((at, _)) if check_text(ANOMALY_CATEGORY, category, Form::Bare).is_ok() => {
                    found.anomalies.push(SpecAnomaly {
                        body: at,
                        category: category.clone(),
                    });
                }
                _ => leave(LeftKind::Anomaly),
            }
        }
        for site in &raw.sites {
            let takes = |at: SpecBody, body: &BodySpec| {
                at != SpecBody::Star
                    && body.kind != BodyKind::Star
                    && !found.dig_sites.iter().any(|held| held.body == at)
                    && check_text(DIG_SITE_TYPE, &site.kind, Form::Bare).is_ok()
            };
            match place(site.planet) {
                Some((at, body)) if takes(at, body) => found.dig_sites.push(KeptDigSite {
                    body: at,
                    site_type: site.kind.clone(),
                }),
                _ => leave(LeftKind::DigSite),
            }
        }
        for line in &raw.orbit_lines {
            let around = line.around.map(|body| place(body).map(|(at, _)| at));
            if around != Some(None) && check_ring(rounded(line.orbit), ORBIT_LINE).is_ok() {
                found.orbit_lines.push(SpecOrbitLine {
                    orbit: line.orbit,
                    around: around.flatten(),
                });
            }
        }
        found.orbit_lines.truncate(MAX_ORBIT_LINES);
        let fits = |radius: &f64| check_ring(*radius, INNER_RADIUS).is_ok();
        found.inner_radius = raw.inner_radius.filter(fits);
        Ok(found)
    }

    /// Count the bodies that were not read.
    fn leave_rest(&self, left: &mut BTreeMap<LeftKind, u32>) -> Result<(), OpError> {
        for body in self.frame.iter().filter(|b| !self.kept.contains(&b.id)) {
            let (node, src) = planet_entity(&self.s.doc, body.id)?;
            let kind = unnatural(&node, src).unwrap_or(LeftKind::Body);
            *left.entry(kind).or_default() += 1;
        }
        Ok(())
    }
}

/// What a body no layout makes is left behind as: a segment of a ring world, a habitat, or
/// another body a megastructure made. A Grand Archive marks the planet it stands on as it would
/// one it made, but the game numbers only a layout's.
fn unnatural(node: &Node, src: &[u8]) -> Option<LeftKind> {
    if is_segment(&read::text(node, keys::PLANET_CLASS, src)) {
        Some(LeftKind::RingSection)
    } else if is_habitat(node, src) {
        Some(LeftKind::Habitat)
    } else {
        let numbered = [PLANET_NAME, MOON_NAME].contains(&read::name(node, src).key.as_str());
        (made_by_structure(node, src) && !numbered).then_some(LeftKind::Body)
    }
}

/// Whether the add refuses `spec`, its moons aside, about `round`.
fn refuses(spec: &BodySpec, round: Round) -> bool {
    let checked = match round {
        Round::Centre => check_orbiter(spec),
        Round::Star => check_star_parent(spec).and_then(|()| check_orbiter(spec)),
        Round::Planet => check_moon(spec),
        Round::StarsPlanet => check_star_parent(spec).and_then(|()| check_moon(spec)),
    };
    checked.is_err()
}

/// The orbit and the angle that put a body about `centre` back on its point: its stored orbit,
/// negative or not, when that gives the coordinates its entry holds, else its distance. `centre`
/// is where the add puts what it orbits, so a rounded point there does not carry over.
fn placed(body: &Body, centre: (f64, f64)) -> (f64, f64) {
    let distance = (body.at.0 - centre.0).hypot(body.at.1 - centre.1);
    let angle = normalised(written_angle(centre, body.at, body.orbit));
    let (x, y) = point(centre, body.orbit, angle);
    let stands = (coord(x), coord(y)) == (coord(body.at.0), coord(body.at.1));
    if stands && (distance - body.orbit.abs()).abs() <= STORED_ORBIT_SLACK {
        return (body.orbit, angle);
    }
    (distance, written_angle(centre, body.at, distance))
}
