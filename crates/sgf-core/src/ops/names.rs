//! Which entries of a save each op names: the ones its payload addresses by id.

use crate::ops::Op;
use crate::ops::payload::{EventTargetOf, FlagHolder, MegastructurePlace, Parent};
use crate::validate::links::Table;

impl Op {
    /// The nebula the op names, by its place among them.
    pub fn named_nebula(&self) -> Option<usize> {
        match self {
            Self::MoveNebula { index, .. }
            | Self::RemoveNebula { index }
            | Self::SetNebulaRadius { index, .. }
            | Self::RenameNebula { index, .. } => Some(*index),
            Self::SetNebulaTurbulent { nebula, .. } => Some(*nebula),
            _ => None,
        }
    }

    /// The entries of `table` the op names, a batch's members among them.
    pub fn names(&self, table: Table) -> Vec<u32> {
        let mut named = Vec::new();
        self.each_named(&mut |of, id| {
            if of == table {
                named.push(id);
            }
        });
        named
    }

    pub(super) fn each_named(&self, take: &mut dyn FnMut(Table, u32)) {
        use Table::{
            Country, Deposit, Fleet, Leader, Megastructure, OrbitalLine, Planet, Site, Species,
            System, Wormhole,
        };
        match self {
            Self::MoveSystem { system, .. }
            | Self::IsolateSystem { system }
            | Self::RemoveSystem { system }
            | Self::DeleteSystem { system }
            | Self::RenameSystem { system, .. }
            | Self::AddOrbitalLine { system, .. }
            | Self::AddBelt { system, .. }
            | Self::RemoveBelt { system, .. }
            | Self::SetBeltRadius { system, .. }
            | Self::SetBeltKind { system, .. }
            | Self::SetInnerRadius { system, .. }
            | Self::DeleteRingWorld { system, .. } => take(System, *system),
            Self::AddLane { a, b, .. }
            | Self::RemoveLane { a, b }
            | Self::NormaliseLaneLength { a, b }
            | Self::AddWormholePair { a, b, .. }
            | Self::RemoveWormholePair { a, b } => {
                take(System, *a);
                take(System, *b);
            }
            Self::AddLanes { from, to } => {
                take(System, *from);
                to.iter().for_each(|&(to, _)| take(System, to));
            }
            Self::RemoveLanes { from, to } => {
                take(System, *from);
                to.iter().for_each(|&to| take(System, to));
            }
            Self::MoveSystems { moves } => moves.iter().for_each(|m| take(System, m.system)),
            Self::SwapSystems { system, with } => {
                take(System, *system);
                take(System, *with);
            }
            Self::AddLanePairs { lanes } => lanes.iter().for_each(|lane| {
                take(System, lane.a);
                take(System, lane.b);
            }),
            Self::RemoveLanePairs { lanes } => lanes.iter().for_each(|&(a, b)| {
                take(System, a);
                take(System, b);
            }),
            Self::IsolateSystems { systems }
            | Self::NormaliseLaneLengths { systems }
            | Self::RotateSystems { systems, .. }
            | Self::RemoveSystems { systems } => {
                systems.iter().for_each(|&system| take(System, system));
            }
            Self::SetSystemHeights { heights } => {
                heights
                    .iter()
                    .for_each(|height| take(System, height.system));
            }
            Self::AddSystemFromSpec { spec } => {
                spec.lanes.iter().for_each(|&to| take(System, to));
            }
            Self::ReplaceSystemFromSpec { system, spec } => {
                take(System, *system);
                spec.lanes.iter().for_each(|&to| take(System, to));
            }
            Self::SetSystemOwner { system, country } => {
                take(System, *system);
                country.iter().for_each(|&country| take(Country, country));
            }
            Self::MoveWormhole { wormhole, .. } => take(Wormhole, *wormhole),
            Self::MoveFleet {
                fleet,
                system,
                body,
                ..
            } => {
                take(Fleet, *fleet);
                take(System, *system);
                body.iter().for_each(|&body| take(Planet, body));
            }
            Self::DeleteFleet { fleet } => take(Fleet, *fleet),
            Self::AddEventTarget { target, .. } => match *target {
                EventTargetOf::Body { body } => take(Planet, body),
                EventTargetOf::System { system } => take(System, system),
                EventTargetOf::Country { country } => take(Country, country),
            },
            Self::AddFlag { holder, .. } | Self::RemoveFlag { holder, .. } => match *holder {
                FlagHolder::Galaxy => {}
                FlagHolder::System { system } => take(System, system),
                FlagHolder::Body { body } => take(Planet, body),
                FlagHolder::Country { country } => take(Country, country),
            },
            Self::SetStarClass { system, bodies, .. } => {
                take(System, *system);
                bodies.iter().for_each(|star| take(Planet, star.body));
            }
            Self::SetBodySize { body, .. }
            | Self::AddBodyModifier { body, .. }
            | Self::RemoveBodyModifier { body, .. }
            | Self::AddAnomaly { body, .. }
            | Self::RemoveAnomaly { body }
            | Self::AddDeposit { body, .. }
            | Self::SetBodyRing { body, .. }
            | Self::SetBodyModel { body, .. }
            | Self::SetBodyLandscape { body, .. }
            | Self::SetBodyClass { body, .. }
            | Self::RenameBody { body, .. }
            | Self::RemoveColony { body }
            | Self::DeleteBody { body }
            | Self::AddDigSite { body, .. }
            | Self::AddHabitat { body, .. } => take(Planet, *body),
            Self::RemoveDeposit { deposit } => take(Deposit, *deposit),
            Self::RemoveOrbitalLine { system, line } => {
                take(System, *system);
                take(OrbitalLine, *line);
            }
            Self::MoveBody { system, body, .. } => {
                take(System, *system);
                take(Planet, *body);
            }
            Self::SetBodyParent {
                system,
                body,
                parent,
                ..
            } => {
                take(System, *system);
                take(Planet, *body);
                if let Parent::Body(parent) = parent {
                    take(Planet, *parent);
                }
            }
            Self::MoveBodyToSystem { body, to, .. } => {
                take(Planet, *body);
                take(System, *to);
            }
            Self::AddBody { system, spec, .. } => {
                take(System, *system);
                spec.moon_of.iter().for_each(|&body| take(Planet, body));
            }
            Self::RemoveDigSite { site } => take(Site, *site),
            Self::DeleteMegastructure { megastructure, .. }
            | Self::RemoveMegastructure { megastructure }
            | Self::SetMegastructureType { megastructure, .. } => {
                take(Megastructure, *megastructure);
            }
            Self::MoveMegastructure {
                megastructure, at, ..
            } => {
                take(Megastructure, *megastructure);
                match *at {
                    MegastructurePlace::Body { body } | MegastructurePlace::Beside { body, .. } => {
                        take(Planet, body);
                    }
                    MegastructurePlace::Free { .. } => {}
                }
            }
            Self::AddRingWorld { system, owner, .. } => {
                take(System, *system);
                owner.iter().for_each(|&owner| take(Country, owner));
            }
            Self::AddMegastructure { system, spec } => {
                take(System, *system);
                spec.owner.iter().for_each(|&owner| take(Country, owner));
            }
            Self::SetSurveyed { country, body, .. } => {
                take(Country, *country);
                take(Planet, *body);
            }
            Self::SetSurveyedBodies {
                country, bodies, ..
            } => {
                take(Country, *country);
                bodies.iter().for_each(|&body| take(Planet, body));
            }
            Self::MoveRelic { from, to, .. } => {
                take(Country, *from);
                take(Country, *to);
            }
            Self::RemoveTruce { country, other } => {
                take(Country, *country);
                take(Country, *other);
            }
            Self::DeleteWar { .. } => {}
            Self::AddWarInHeaven { first, rival } => {
                take(Country, *first);
                take(Country, *rival);
            }
            Self::RemoveFromWar { country, .. }
            | Self::AddToFederation { country, .. }
            | Self::RemoveFromFederation { country, .. }
            | Self::SetFederationPresident { country, .. } => take(Country, *country),
            Self::SetOverlord { subject, overlord } => {
                take(Country, *subject);
                overlord
                    .iter()
                    .for_each(|&overlord| take(Country, overlord));
            }
            Self::AddVisitedSystem { country, system } => {
                take(Country, *country);
                take(System, *system);
            }
            Self::AddVisitedSystems { country, systems } => {
                take(Country, *country);
                systems.iter().for_each(|&system| take(System, system));
            }
            Self::SetEmpireMapColors { country, .. }
            | Self::SetEmpireFlag { country, .. }
            | Self::SetPreFtlAge { country, .. }
            | Self::DeletePreFtl { country, .. }
            | Self::RenameEmpire { country, .. }
            | Self::SetStoredResource { country, .. }
            | Self::SetTechnologies { country, .. }
            | Self::SetCurrentResearch { country, .. }
            | Self::SetStoredResearch { country, .. }
            | Self::SetTechnologyOnOffer { country, .. }
            | Self::AddRelic { country, .. }
            | Self::RemoveRelic { country, .. }
            | Self::SetEmpireEthics { country, .. }
            | Self::AddCivic { country, .. }
            | Self::RemoveCivic { country, .. }
            | Self::AddParagon { country, .. }
            | Self::AddGray { country } => take(Country, *country),
            Self::AddPrecursor { country, body, .. }
            | Self::RemovePrecursor { country, body, .. } => {
                take(Country, *country);
                body.iter().for_each(|&body| take(Planet, body));
            }
            Self::SetLeaderLevel { leader, .. }
            | Self::SetLeaderAge { leader, .. }
            | Self::SetLeaderTier { leader, .. }
            | Self::SetLeaderImmortal { leader, .. }
            | Self::RenameLeader { leader, .. }
            | Self::AddLeaderTrait { leader, .. }
            | Self::RemoveLeaderTrait { leader, .. }
            | Self::RecruitLeader { leader }
            | Self::RemoveLeader { leader } => take(Leader, *leader),
            Self::AddSpeciesTrait { species, .. } | Self::RemoveSpeciesTrait { species, .. } => {
                take(Species, *species);
            }
            Self::AddLeader { country, leader } => {
                take(Country, *country);
                take(Species, leader.species);
            }
            Self::SetLeaderEmpire { leader, country } => {
                take(Leader, *leader);
                take(Country, *country);
            }
            Self::Batch { ops, .. } => ops.iter().for_each(|op| op.each_named(take)),
            // They name no entry, or a scenario alone takes them.
            Self::MoveNebula { .. }
            | Self::AddNebula { .. }
            | Self::RemoveNebula { .. }
            | Self::SetNebulaRadius { .. }
            | Self::RenameNebula { .. }
            | Self::SetNebulaTurbulent { .. }
            | Self::SetLGateOutcome { .. }
            | Self::SetGalaxySetting { .. }
            | Self::SetDate { .. }
            | Self::AddSystem { .. }
            | Self::AddSystems { .. }
            | Self::SetInitializer { .. }
            | Self::SetHeaderField { .. }
            | Self::SetHeaderKeys { .. }
            | Self::SetHeaderList { .. }
            | Self::SetSpawnWeight { .. }
            | Self::SetSpawnScript { .. }
            | Self::SetFeZone { .. }
            | Self::SetWormholePair { .. }
            | Self::SetWormholeEnds { .. }
            | Self::SetFeLinks { .. }
            | Self::SetFeLinkFlags { .. }
            | Self::SetHomeSystem { .. }
            | Self::PreventLane { .. }
            | Self::AllowLane { .. }
            | Self::AddAmbientObject { .. }
            | Self::MoveAmbientObject { .. }
            | Self::RemoveAmbientObject { .. }
            | Self::AddSystemModifier { .. }
            | Self::RemoveSystemModifier { .. } => {}
        }
    }
}
