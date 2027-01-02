//! Rereading one registry after a file under a layer root changed, without
//! reloading the rest: which registry a path belongs to, and the partial
//! rebuild that shares every other [`Arc`] with the old [`GameData`].

use std::collections::BTreeSet;
use std::path::Path;
use std::sync::Arc;

use crate::empires::technology_givers;
use crate::initializers::Initializer;
use crate::install::layers::Layout;
use crate::install::scenarios::SCENARIO_DIR;
use crate::install::script::VARIABLES_DIR;
use crate::loc::localisation::{self, Localisation};
use crate::registries::anomalies::AnomalyCategoryDef;
use crate::registries::asteroid_belts::AsteroidBeltDef;
use crate::registries::authorities::AuthorityDef;
use crate::registries::bypasses::BypassDef;
use crate::registries::colony_types::ColonyTypeDef;
use crate::registries::country_types::CountryType;
use crate::registries::deposit_categories::DepositCategory;
use crate::registries::deposits::DepositDef;
use crate::registries::dig_site_types::DigSiteTypeDef;
use crate::registries::districts::DistrictDef;
use crate::registries::ethics::EthicDef;
use crate::registries::galaxy_sizes::GalaxySizes;
use crate::registries::graphical_cultures::GraphicalCulture;
use crate::registries::leader_tiers::LeaderTierDef;
use crate::registries::megastructures::MegastructureDef;
use crate::registries::named_colors::NamedColor;
use crate::registries::planet_classes::PlanetClassDef;
use crate::registries::planet_modifiers::PlanetModifierDef;
use crate::registries::portrait_sets::PortraitSetDef;
use crate::registries::pre_ftl_ages::PreFtlAgeDef;
use crate::registries::registry::FromDef;
use crate::registries::relics::RelicDef;
use crate::registries::scripted_triggers::ScriptedTrigger;
use crate::registries::ship_sizes::ShipSizeDef;
use crate::registries::species_archetypes::SpeciesArchetypeDef;
use crate::registries::species_classes::SpeciesClassDef;
use crate::registries::star_classes::StarClass;
use crate::registries::static_modifiers::StaticModifierDef;
use crate::registries::strategic_resources::StrategicResourceDef;
use crate::registries::trait_effects::ScriptValueDef;
use crate::registries::war_goals::WarGoalDef;
use crate::registries::{
    ambient_objects, background_weights, colony_needs, colors, council_positions, flags,
    galaxy_shapes, gfx, leader_classes, name_lists, portraits, precursors, registry,
    section_templates, star_names, starbase_levels, technologies, technology_unlocks,
    terraform_links, traits,
};
use crate::scripts::{ScriptIndex, index};
use crate::textures::{self, MODELS_DIR, WORLDGFX};
use crate::{
    Bypasses, Colors, CountryTypes, DEFINES_DIR, Diagnostic, FlagCatalogue, Flags, GalaxyShapes,
    GameData, Initializers, Meter, Sprites,
};
use sgf_core::message::Message;

/// A registry a watched file can belong to; the others are only rebuilt by
/// a full load.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum RegistryKind {
    Initializers,
    Scripts,
    CountryTypes,
    Bypasses,
    Colors,
    Flags,
    Localisation,
    /// `common/scripted_variables`, which every definition can read: a change rereads all.
    Variables,
    /// The definitions the generator, the planet page and the map read, from the directories
    /// `DIRS` gives this kind. They feed one another and are never rebuilt apart: a change
    /// rereads all.
    Definitions,
    /// `map/galaxy` and `map/setup_scenarios`: the galaxy shapes and sizes a scenario can
    /// offer. Galaxy Forge saves scenarios into `map/setup_scenarios`, so these are reread
    /// on their own.
    GalaxyOptions,
    /// `gfx/models`, `gfx/worldgfx` and the `.gfx` files of `interface`: the models, the star
    /// lighting and the sprites the textures are drawn from.
    Graphics,
    /// The flag catalogue, read from every script of `common`, `events` and `map`. No file
    /// names it: it is reread with the registries whose files it shares, and otherwise at the
    /// next full load.
    FlagCatalogue,
}

const ALL: &[RegistryKind] = &[
    RegistryKind::Initializers,
    RegistryKind::Scripts,
    RegistryKind::CountryTypes,
    RegistryKind::Bypasses,
    RegistryKind::Colors,
    RegistryKind::Flags,
    RegistryKind::Localisation,
    RegistryKind::Variables,
    RegistryKind::Definitions,
    RegistryKind::GalaxyOptions,
    RegistryKind::Graphics,
    RegistryKind::FlagCatalogue,
];

/// The `.txt` directories each registry's loader reads, by path below a layer root.
const DIRS: &[(&str, RegistryKind)] = &[
    (Initializer::DIR, RegistryKind::Initializers),
    (index::INLINE_SCRIPTS_DIR, RegistryKind::Definitions),
    (index::EFFECTS_DIR, RegistryKind::Scripts),
    (index::EVENTS_DIR, RegistryKind::Scripts),
    (index::ON_ACTIONS_DIR, RegistryKind::Scripts),
    (index::PRESCRIPTED_DIR, RegistryKind::Scripts),
    (index::FALLEN_EMPIRES_DIR, RegistryKind::Scripts),
    (VARIABLES_DIR, RegistryKind::Variables),
    (CountryType::DIR, RegistryKind::CountryTypes),
    (BypassDef::DIR, RegistryKind::Bypasses),
    (DepositDef::DIR, RegistryKind::Definitions),
    (DepositCategory::DIR, RegistryKind::Definitions),
    (StarClass::DIR, RegistryKind::Definitions),
    (PlanetClassDef::DIR, RegistryKind::Definitions),
    (ScriptedTrigger::DIR, RegistryKind::Definitions),
    (ScriptValueDef::DIR, RegistryKind::Definitions),
    (StaticModifierDef::DIR, RegistryKind::Definitions),
    (PlanetModifierDef::DIR, RegistryKind::Definitions),
    (AnomalyCategoryDef::DIR, RegistryKind::Definitions),
    (ambient_objects::DIR, RegistryKind::Definitions),
    (ColonyTypeDef::DIR, RegistryKind::Definitions),
    (DigSiteTypeDef::DIR, RegistryKind::Definitions),
    (DistrictDef::DIR, RegistryKind::Definitions),
    (colony_needs::ZONES_DIR, RegistryKind::Definitions),
    (colony_needs::BUILDINGS_DIR, RegistryKind::Definitions),
    (AsteroidBeltDef::DIR, RegistryKind::Definitions),
    (ShipSizeDef::DIR, RegistryKind::Definitions),
    (starbase_levels::DIR, RegistryKind::Definitions),
    (section_templates::DIR, RegistryKind::Definitions),
    (MegastructureDef::DIR, RegistryKind::Definitions),
    (GraphicalCulture::DIR, RegistryKind::Definitions),
    (DEFINES_DIR, RegistryKind::Definitions),
    (star_names::DIR, RegistryKind::Definitions),
    (precursors::DIR, RegistryKind::Definitions),
    (PreFtlAgeDef::DIR, RegistryKind::Definitions),
    (StrategicResourceDef::DIR, RegistryKind::Definitions),
    (RelicDef::DIR, RegistryKind::Definitions),
    (WarGoalDef::DIR, RegistryKind::Definitions),
    (NamedColor::DIR, RegistryKind::Definitions),
    (leader_classes::DIR, RegistryKind::Definitions),
    (portraits::DIR, RegistryKind::Definitions),
    (portraits::SELECTORS_DIR, RegistryKind::Definitions),
    (PortraitSetDef::DIR, RegistryKind::Definitions),
    (LeaderTierDef::DIR, RegistryKind::Definitions),
    (traits::DIR, RegistryKind::Definitions),
    (name_lists::DIR, RegistryKind::Definitions),
    (background_weights::JOBS_DIR, RegistryKind::Definitions),
    (background_weights::STRATA_DIR, RegistryKind::Definitions),
    (council_positions::DIR, RegistryKind::Definitions),
    (council_positions::CIVICS_DIR, RegistryKind::Definitions),
    (EthicDef::DIR, RegistryKind::Definitions),
    (AuthorityDef::DIR, RegistryKind::Definitions),
    (SpeciesArchetypeDef::DIR, RegistryKind::Definitions),
    (SpeciesClassDef::DIR, RegistryKind::Definitions),
    (technologies::DIR, RegistryKind::Definitions),
    (terraform_links::TERRAFORM_DIR, RegistryKind::Definitions),
    (terraform_links::GAME_RULES_DIR, RegistryKind::Definitions),
    (localisation::SCRIPTED_DIR, RegistryKind::Localisation),
    (galaxy_shapes::DIR, RegistryKind::GalaxyOptions),
    (SCENARIO_DIR, RegistryKind::GalaxyOptions),
];

impl RegistryKind {
    /// The registry `path` feeds, by its path relative to the layer root it
    /// sits under. A path under no root, or one no loader reads, is `None`.
    pub fn classify(layout: &Layout, path: &Path) -> Option<Self> {
        let (_, rel) = layout.layer_of(path)?;
        Self::of_relative(&rel.to_ascii_lowercase())
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Initializers => "initializers",
            Self::Scripts => "scripts",
            Self::CountryTypes => "country_types",
            Self::Bypasses => "bypasses",
            Self::Colors => "colors",
            Self::Flags => "flags",
            Self::Localisation => "localisation",
            Self::Variables => "variables",
            Self::Definitions => "definitions",
            Self::GalaxyOptions => "galaxy_options",
            Self::Graphics => "graphics",
            Self::FlagCatalogue => "flag_catalogue",
        }
    }

    fn of_relative(rel: &str) -> Option<Self> {
        let under = |dir: &str| {
            rel.strip_prefix(dir)
                .is_some_and(|below| below.starts_with('/'))
        };
        if rel.ends_with(".txt") {
            if let Some((_, kind)) = DIRS.iter().find(|(dir, _)| under(dir)) {
                return Some(*kind);
            }
            if index::CLASS_USE_DIRS.iter().any(|dir| under(dir)) {
                return Some(Self::Scripts);
            }
            if technology_unlocks::DIRS.iter().any(|(dir, _)| under(dir))
                || under(technology_unlocks::PART_SETS)
                || technology_givers::DIRS.iter().any(|(dir, _)| under(dir))
                || under(technology_givers::PROJECTS_DIR)
            {
                return Some(Self::Definitions);
            }
        }
        if let Some(under) = rel.strip_prefix("flags/") {
            return Some(if under.rsplit('/').next() == Some("colors.txt") {
                Self::Colors
            } else {
                Self::Flags
            });
        }
        if rel.starts_with("localisation/") && rel.ends_with(".yml") {
            return Some(Self::Localisation);
        }
        if under(MODELS_DIR)
            || under(WORLDGFX)
            || (under(gfx::INTERFACE_DIR) && rel.ends_with(".gfx"))
        {
            return Some(Self::Graphics);
        }
        None
    }

    /// `kinds` plus what they feed: the script index holds the initializer definitions, and
    /// the flag catalogue reads their scripts. Galaxy Forge saves scenarios into
    /// `map/setup_scenarios`, so a change there leaves the catalogue to the next full load.
    pub fn closure(kinds: &BTreeSet<Self>) -> BTreeSet<Self> {
        let mut all = kinds.clone();
        if all.contains(&Self::Initializers) {
            all.insert(Self::Scripts);
        }
        let scripts = [
            Self::Initializers,
            Self::Scripts,
            Self::CountryTypes,
            Self::Bypasses,
        ];
        if scripts.iter().any(|kind| all.contains(kind)) {
            all.insert(Self::FlagCatalogue);
        }
        all
    }
}

impl GameData {
    /// Reread `kinds` from disk, sharing every other registry with `self`.
    /// A registry that comes back empty when the old one was not keeps the
    /// old one and raises [`Diagnostic::RebuildFailed`]. Diagnostics of the
    /// reread registries are replaced by what the reread found, kept or not,
    /// and the rest kept. Returns the registries actually replaced beside the
    /// result.
    pub fn rebuild(&self, kinds: &BTreeSet<RegistryKind>) -> (GameData, BTreeSet<RegistryKind>) {
        if kinds.contains(&RegistryKind::Variables) || kinds.contains(&RegistryKind::Definitions) {
            return (self.reread(), ALL.iter().copied().collect());
        }
        let kinds = RegistryKind::closure(kinds);
        let mut fresh = Vec::new();
        let mut replaced = BTreeSet::new();
        let mut out = self.clone();

        if kinds.contains(&RegistryKind::Initializers) {
            let built = Initializers::load(&self.layout, &self.variables, &mut fresh);
            out.initializers = kept(
                RegistryKind::Initializers,
                &self.initializers,
                built,
                Initializers::is_empty,
                &mut replaced,
                &mut fresh,
            );
        }
        if kinds.contains(&RegistryKind::Scripts) {
            let built = ScriptIndex::load(
                &self.layout,
                &out.initializers,
                &self.variables,
                &mut fresh,
                &mut Meter::silent(),
            );
            out.scripts = kept(
                RegistryKind::Scripts,
                &self.scripts,
                built,
                ScriptIndex::is_empty,
                &mut replaced,
                &mut fresh,
            );
        }
        if kinds.contains(&RegistryKind::Graphics) {
            out.drawing.models = Arc::new(textures::Assets::read(
                &self.layout,
                &mut fresh,
                &mut Meter::silent(),
            ));
            out.drawing.worlds = Arc::default();
            out.drawing.ambient_portraits = Arc::default();
            out.drawing.flat_art = Arc::default();
            out.drawing.shattered = Arc::default();
            replaced.insert(RegistryKind::Graphics);
            let (built, text_colors) = gfx::load(&self.layout, &mut fresh, &mut Meter::silent());
            if !built.is_empty() {
                out.drawing.text_colors = Arc::new(text_colors);
            }
            out.drawing.sprites = kept(
                RegistryKind::Graphics,
                &self.drawing.sprites,
                built,
                Sprites::is_empty,
                &mut replaced,
                &mut fresh,
            );
        }
        if kinds.contains(&RegistryKind::Bypasses) {
            let built = registry::load(&self.layout, &self.variables, &mut fresh);
            out.structures.bypasses = kept(
                RegistryKind::Bypasses,
                &self.structures.bypasses,
                built,
                Bypasses::is_empty,
                &mut replaced,
                &mut fresh,
            );
        }
        let derived_from = [
            RegistryKind::Scripts,
            RegistryKind::Graphics,
            RegistryKind::Bypasses,
        ];
        if derived_from.iter().any(|kind| replaced.contains(kind)) {
            out.derive(&mut Meter::silent());
        }
        if replaced.contains(&RegistryKind::Scripts) {
            out.leaders.paragons = Arc::default();
            out.empires.technology_givers = Arc::default();
        }
        if replaced.contains(&RegistryKind::Scripts)
            || replaced.contains(&RegistryKind::Initializers)
        {
            out.bodies.system_modifiers = Arc::default();
            out.structures.ruins = Arc::default();
            out.bodies.ambient_placed = Arc::default();
        }
        if kinds.contains(&RegistryKind::CountryTypes) {
            let built = registry::load(&self.layout, &self.variables, &mut fresh);
            out.empires.country_types = kept(
                RegistryKind::CountryTypes,
                &self.empires.country_types,
                built,
                CountryTypes::is_empty,
                &mut replaced,
                &mut fresh,
            );
        }
        if kinds.contains(&RegistryKind::Colors) {
            let built = colors::load(&self.layout, &mut fresh);
            out.empires.colors = kept(
                RegistryKind::Colors,
                &self.empires.colors,
                built,
                |colors: &Colors| colors.entries.is_empty(),
                &mut replaced,
                &mut fresh,
            );
        }
        if kinds.contains(&RegistryKind::Flags) {
            let built = flags::Flags::load(&self.layout);
            out.empires.flags = kept(
                RegistryKind::Flags,
                &self.empires.flags,
                built,
                |flags: &Flags| flags.emblems.is_empty() && flags.backgrounds.is_empty(),
                &mut replaced,
                &mut fresh,
            );
        }
        if kinds.contains(&RegistryKind::Localisation) {
            let built = Localisation::load(
                &self.layout,
                &self.loc.language,
                &mut fresh,
                &mut Meter::silent(),
            );
            out.loc = kept(
                RegistryKind::Localisation,
                &self.loc,
                built,
                Localisation::is_empty,
                &mut replaced,
                &mut fresh,
            );
        }

        if kinds.contains(&RegistryKind::FlagCatalogue) {
            let built = FlagCatalogue::load(
                &self.layout,
                &self.variables,
                &self.galaxy.precursors,
                &mut Meter::silent(),
            );
            out.flag_catalogue = kept(
                RegistryKind::FlagCatalogue,
                &self.flag_catalogue,
                built,
                FlagCatalogue::is_empty,
                &mut replaced,
                &mut fresh,
            );
        }

        if kinds.contains(&RegistryKind::GalaxyOptions) {
            out.galaxy.galaxy_shapes = Arc::new(GalaxyShapes::load(&self.layout, &mut fresh));
            out.galaxy.galaxy_sizes = Arc::new(GalaxySizes::load(&self.layout, &mut fresh));
            replaced.insert(RegistryKind::GalaxyOptions);
        }

        if replaced
            .iter()
            .any(|k| !matches!(k, RegistryKind::GalaxyOptions | RegistryKind::FlagCatalogue))
        {
            out.eligibility = Arc::default();
        }
        out.diagnostics
            .retain(|d| !superseded(d, &self.layout, &kinds));
        out.diagnostics.extend(fresh);
        (out, replaced)
    }
}

impl GameData {
    /// Everything read again through the same layout, as a full load would read it.
    fn reread(&self) -> GameData {
        GameData::read(
            self.layout.clone(),
            self.version.clone(),
            self.mods.clone(),
            &self.loc.language,
            self.discovery.clone(),
            &mut Meter::silent(),
        )
    }
}

fn kept<T>(
    kind: RegistryKind,
    old: &Arc<T>,
    built: T,
    is_empty: impl Fn(&T) -> bool,
    replaced: &mut BTreeSet<RegistryKind>,
    diagnostics: &mut Vec<Diagnostic>,
) -> Arc<T> {
    if is_empty(&built) && !is_empty(old) {
        diagnostics.push(Diagnostic::RebuildFailed {
            kind: kind.as_str().to_owned(),
            reason: Message::new("core.diagnostic.reread_empty"),
        });
        return Arc::clone(old);
    }
    replaced.insert(kind);
    Arc::new(built)
}

/// Whether a diagnostic from the previous load speaks for a registry this
/// rebuild has just read again, whether or not it kept the reread.
fn superseded(d: &Diagnostic, layout: &Layout, kinds: &BTreeSet<RegistryKind>) -> bool {
    let of_file = |file| RegistryKind::classify(layout, file).is_some_and(|k| kinds.contains(&k));
    match d {
        Diagnostic::Override { to, .. } => of_file(to),
        Diagnostic::ParseError { file, .. } | Diagnostic::Unreadable { file, .. } => of_file(file),
        Diagnostic::RebuildFailed { kind, .. } => kinds.iter().any(|k| k.as_str() == kind),
        Diagnostic::DefinesMissing { .. } => kinds.contains(&RegistryKind::Definitions),
        Diagnostic::ModMissing { .. }
        | Diagnostic::NoPlayset { .. }
        | Diagnostic::GameDataPathIgnored { .. } => false,
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::RegistryKind;
    use crate::LoadOptions;
    use crate::flag_catalogue;
    use crate::install::layers::Layout;

    #[test]
    fn every_directory_a_load_reads_names_its_registry() {
        let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
        let opts = LoadOptions {
            install: Some(fixtures.join("install")),
            user_dir: Some(fixtures.join("userdata")),
            language: "english".to_owned(),
            mods: true,
        };
        let ((), walked) = Layout::record_walks(|| {
            let gd = crate::load(&opts, crate::Meter::silent()).expect("the fixture loads");
            gd.worlds();
            gd.flat_art("");
            gd.shattered("");
            gd.eligibility();
            gd.recruits();
        });
        assert!(!walked.is_empty());
        let catalogue: Vec<String> = flag_catalogue::ROOTS
            .iter()
            .map(|root| format!("{root}/probe.txt"))
            .collect();
        let unread: Vec<&String> = walked
            .iter()
            .filter(|probe| !catalogue.contains(probe))
            .filter(|probe| RegistryKind::of_relative(&probe.to_ascii_lowercase()).is_none())
            .collect();
        assert!(unread.is_empty(), "no registry for {unread:?}");
    }

    #[test]
    fn a_script_no_registry_reads_rebuilds_nothing() {
        for rel in ["common/menu_background/x.txt", "common/x.txt", "map/x.txt"] {
            assert_eq!(RegistryKind::of_relative(rel), None, "{rel}");
        }
    }
}
