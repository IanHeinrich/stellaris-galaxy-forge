//! IPC view types for game data; `cargo test -p sgf-gamedata` writes their
//! TypeScript declarations to `app/src/generated/`.

mod bodies;
mod countries;
mod diplomacy;
mod empire_kind;
mod galaxy;
mod governments;
mod initializers;
mod leaders;
mod playset;
mod powers;
mod relics;
mod resources;
mod roll;
mod species_traits;
mod standings;
mod summary;
mod technologies;
mod technology_chances;
mod technology_gifts;
mod technology_givers;
mod trait_effects;

pub use bodies::{
    DepositView, PlanetClassView, ResourceIcon, StarClassModifier, StarClassView,
    TerraformCandidateView,
};
pub use countries::{CountryTypeView, FlagParts, MapColor, ShipSizeView, StarbaseLevelView};
pub use diplomacy::{
    DiplomacyView, EmpireWar, FederationOfEmpire, OpinionPart, OpinionView, OtherEmpire,
    RelationsBand, Subjection, Tie, TruceView,
};
pub use empire_kind::EmpireKind;
pub use galaxy::{GalaxyShapeView, GalaxySizeView, PrecursorView};
pub use governments::{
    AuthorityView, CivicFit, CivicFitView, CivicReason, CivicSeat, CivicView, EthicView,
    GovernmentView,
};
pub use initializers::{InitPlanetView, InitializerDefinition, InitializerView, InlineScriptCall};
pub use leaders::{
    CouncilPositionView, LeaderClassView, LeaderFlagBackground, LeaderTierView, LeaderTraitView,
};
pub use playset::{ModView, PaintModView, WorkshopLinks};
pub use powers::{
    ColonyRow, FallenRow, FederationRow, FederationView, Powers, WarGoalRules, WarGoalView, WarRow,
    WarSideView, WarView, federation_view, powers, war_view,
};
pub use relics::{RelicEffects, RelicView, RelicsView};
pub use resources::StrategicResourceView;
pub use roll::{PlaceholderBody, RolledBody, RolledStructure, SystemRoll};
pub use species_traits::{ClimateTrait, SpeciesTraitKind, SpeciesTraitView};
pub use standings::{BlocView, PairView, Standings, standings};
pub use summary::{BeltKindView, DiagnosticView, GameDataChanged, GameDataSummary, WatchView};
pub use technologies::{
    ResearchView, TechnologyBar, TechnologyStanding, TechnologyStatus, TechnologyView, TierView,
};
pub use technology_chances::{ChanceReason, ChanceView, TechnologyChance};
pub use technology_gifts::{EffectView, UnlockView};
pub use technology_givers::GiverView;
pub use trait_effects::{TraitAudience, TraitEffectsView, TraitEmpireEffects};

fn hex(rgb: [u8; 3]) -> String {
    format!("#{:02x}{:02x}{:02x}", rgb[0], rgb[1], rgb[2])
}
