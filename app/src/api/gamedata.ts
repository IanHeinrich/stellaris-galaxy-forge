/**
 * The game's own data, read from the user's install at runtime: definitions, localisation and
 * textures, and the Paint a Galaxy mod. Command and argument names match
 * `app/src-tauri/src/commands/gamedata.rs`, except the editor, open and link commands, which are
 * in `commands/editors.rs`.
 */
import { invoke } from "./invoke";
import type { AnomalyChoice } from "../generated/AnomalyChoice";
import type { AuthorityView } from "../generated/AuthorityView";
import type { BypassView } from "../generated/BypassView";
import type { CivicView } from "../generated/CivicView";
import type { ColonyTypeView } from "../generated/ColonyTypeView";
import type { CouncilPositionView } from "../generated/CouncilPositionView";
import type { CountryTypeView } from "../generated/CountryTypeView";
import type { DepositChoice } from "../generated/DepositChoice";
import type { DepositTypeView } from "../generated/DepositTypeView";
import type { DepositView } from "../generated/DepositView";
import type { DigSiteChoice } from "../generated/DigSiteChoice";
import type { EditorChoices } from "../generated/EditorChoices";
import type { EditorPick } from "../generated/EditorPick";
import type { EthicView } from "../generated/EthicView";
import type { FlagGroup } from "../generated/FlagGroup";
import type { FlagGroupCount } from "../generated/FlagGroupCount";
import type { FlagLevel } from "../generated/FlagLevel";
import type { FlagParts } from "../generated/FlagParts";
import type { FlagRow } from "../generated/FlagRow";
import type { FlagView } from "../generated/FlagView";
import type { GalaxyShapeView } from "../generated/GalaxyShapeView";
import type { GameDataSummary } from "../generated/GameDataSummary";
import type { InitializerDefinition } from "../generated/InitializerDefinition";
import type { InitializerView } from "../generated/InitializerView";
import type { LGateModTouch } from "../generated/LGateModTouch";
import type { LeaderClassView } from "../generated/LeaderClassView";
import type { LeaderTierView } from "../generated/LeaderTierView";
import type { LeaderTraitView } from "../generated/LeaderTraitView";
import type { MapColor } from "../generated/MapColor";
import type { AmbientObjectView } from "../generated/AmbientObjectView";
import type { MegastructureView } from "../generated/MegastructureView";
import type { ModifierChoice } from "../generated/ModifierChoice";
import type { ModifierView } from "../generated/ModifierView";
import type { NameTemplate } from "../generated/NameTemplate";
import type { OpenedFile } from "../generated/OpenedFile";
import type { PaintModView } from "../generated/PaintModView";
import type { PlanetClassView } from "../generated/PlanetClassView";
import type { PlanetLandscapeChoice } from "../generated/PlanetLandscapeChoice";
import type { PlanetModelChoice } from "../generated/PlanetModelChoice";
import type { PrecursorView } from "../generated/PrecursorView";
import type { ResourceIcon } from "../generated/ResourceIcon";
import type { ShipSizeView } from "../generated/ShipSizeView";
import type { SpeciesTraitView } from "../generated/SpeciesTraitView";
import type { StarClassView } from "../generated/StarClassView";
import type { StarbaseLevelView } from "../generated/StarbaseLevelView";
import type { StrategicResourceView } from "../generated/StrategicResourceView";
import type { TerraformCandidateView } from "../generated/TerraformCandidateView";
import type { TextureView } from "../generated/TextureView";
import type { WorkshopLinks } from "../generated/WorkshopLinks";
import { folderArgs, type ChosenFolders } from "./folders";

/**
 * Load the game's definitions, localisation and mods from `installPath` (or the discovered install),
 * with the playset of the user folder `userDir` (or the one the command finds); emits
 * `sgf://progress` (`discover`, `definitions`, `localisation`, `done`). Rejects with `SgfError`
 * kind `no_install` when no install is found.
 */
export function loadGameData(
  installPath?: string,
  userDir?: string,
  language?: string,
): Promise<GameDataSummary> {
  return invoke<GameDataSummary>("load_game_data", {
    installPath: installPath ?? null,
    userDir: userDir ?? null,
    language: language ?? null,
  });
}

/** The language Stellaris is set to, as a localisation folder name, or null; see `stellaris_language`. */
export function stellarisLanguage(installPath?: string, userDir?: string): Promise<string | null> {
  return invoke<string | null>("stellaris_language", {
    installPath: installPath ?? null,
    userDir: userDir ?? null,
  });
}

/** The loaded game data, or null when none is loaded. */
export function gameDataSummary(): Promise<GameDataSummary | null> {
  return invoke<GameDataSummary | null>("game_data_summary");
}

export function unloadGameData(): Promise<void> {
  return invoke<void>("unload_game_data");
}

/** Start the auto-reload watcher again after the breaker paused it; a no-op without game data. */
export function resumeAutoReload(): Promise<void> {
  return invoke<void>("resume_auto_reload");
}

/**
 * The Paint a Galaxy mod in the chosen user folder, or in the one the command finds: where its
 * scenarios go and whether the playset loads it; null when it is not installed.
 */
export function paintMod(folders: ChosenFolders = {}): Promise<PaintModView | null> {
  return invoke<PaintModView | null>("paint_mod", folderArgs(folders));
}

/** Calls `open_script`: open a file with the system default, or show it in its folder. The command's doc says which files it opens. */
export function openScript(path: string, reveal: boolean): Promise<void> {
  return invoke<void>("open_script", { path, reveal });
}

/** Calls `editor_choices`: the editors on this machine, the program picked for Other…, and whether Steam replaces `path`. */
export function editorChoices(path: string): Promise<EditorChoices> {
  return invoke<EditorChoices>("editor_choices", { path });
}

/**
 * Calls `choose_editor_program`: ask for the program Other… opens files with, in a dialog titled
 * `title` whose list of programs is called `programs`; its name, or null when cancelled.
 */
export function chooseEditorProgram(title: string, programs: string): Promise<string | null> {
  return invoke<string | null>("choose_editor_program", { title, programs });
}

/** Calls `answer_editor_chooser`: the chooser's answer, `editor` or null when cancelled. */
export function answerEditorChooser(editor: EditorPick | null): Promise<void> {
  return invoke<void>("answer_editor_chooser", { editor });
}

/** Calls `open_in_editor`: open a file `openScript` would open in `editor`, at `line` or its top when null. */
export function openInEditor(
  path: string,
  line: number | null,
  editor: EditorPick,
): Promise<OpenedFile> {
  return invoke<OpenedFile>("open_in_editor", { path, line, editor });
}

/** Calls `workshop_links`: the Steam Workshop pages the app links to. */
export function workshopLinks(): Promise<WorkshopLinks> {
  return invoke<WorkshopLinks>("workshop_links");
}

/** Calls `open_url`: open one of the app's own links in the user's browser. The command's doc says which it opens. */
export function openUrl(url: string): Promise<void> {
  return invoke<void>("open_url", { url });
}

/** Localised names for `keys`; only the keys that resolved are present. */
export function getNames(keys: string[]): Promise<Record<string, string>> {
  return invoke<Record<string, string>>("get_names", { keys });
}

/** Texts for `keys` with the game's `£icon£` and `§X…§!` markup kept; only the keys that resolved are present. */
export function getGameTexts(keys: string[]): Promise<Record<string, string>> {
  return invoke<Record<string, string>>("get_game_texts", { keys });
}

/** Each templated name as the game shows it; without game data, the save's stand-in. */
export function resolveNames(names: NameTemplate[]): Promise<string[]> {
  return invoke<string[]>("resolve_names", { names });
}

/** Every star class of the loaded game data; empty without it. */
export function getStarClasses(): Promise<StarClassView[]> {
  return invoke<StarClassView[]>("get_star_classes");
}

/** Every deposit definition of the loaded game data; empty without it. */
export function getDeposits(): Promise<DepositView[]> {
  return invoke<DepositView[]>("get_deposits");
}

/**
 * Every deposit type but the null one, with its family, its category and whether the game's roll
 * could place it on a body of `planetClass` and `size`, a moon when `moon`, that holds the deposit
 * types `deposits`; empty without game data. None is usual without a class; without a size a type
 * is usual when it fits at any size the class draws.
 */
export function getDepositChoices(
  planetClass: string | null,
  size: number | null,
  moon: boolean,
  deposits: string[],
): Promise<DepositChoice[]> {
  return invoke<DepositChoice[]>("get_deposit_choices", {
    class: planetClass,
    size,
    moon,
    deposits,
  });
}

/** The planet page's view of each deposit type in `keys` the game data defines; empty without it. */
export function getDepositTypes(keys: string[]): Promise<DepositTypeView[]> {
  return invoke<DepositTypeView[]>("get_deposit_types", { keys });
}

/** Every modifier a planet's page offers to add, planet features first; empty without game data. */
export function getModifierChoices(): Promise<ModifierChoice[]> {
  return invoke<ModifierChoice[]>("get_modifier_choices");
}

/**
 * Every modifier a scenario system's page offers to add, with each of `present`, the modifiers its
 * file already holds; empty without game data.
 */
export function getSystemModifierChoices(present: readonly string[]): Promise<ModifierChoice[]> {
  return invoke<ModifierChoice[]>("get_system_modifier_choices", { present });
}

/**
 * Every anomaly category a planet's page offers to add, each usual when it could turn up on a
 * body of `planetClass` and `size`, a moon when `moon`; empty without game data.
 */
export function getAnomalyChoices(
  planetClass: string | null,
  size: number | null,
  moon: boolean,
): Promise<AnomalyChoice[]> {
  return invoke<AnomalyChoice[]>("get_anomaly_choices", { class: planetClass, size, moon });
}

/** Every archaeological dig site type a planet's page offers to add; empty without game data. */
export function getDigSiteChoices(): Promise<DigSiteChoice[]> {
  return invoke<DigSiteChoice[]>("get_dig_site_choices");
}

/** Every model a planet's page offers, with the classes each is used on; empty without game data. */
export function getPlanetModels(): Promise<PlanetModelChoice[]> {
  return invoke<PlanetModelChoice[]>("get_planet_models");
}

/** Every landscape a body's page offers, with the classes that show each on their own; empty without game data. */
export function getPlanetLandscapes(): Promise<PlanetLandscapeChoice[]> {
  return invoke<PlanetLandscapeChoice[]>("get_planet_landscapes");
}

/** Each planet (`pm_*`) or timed modifier in `keys` the game data defines; empty without it. */
export function getModifiers(keys: string[]): Promise<ModifierView[]> {
  return invoke<ModifierView[]>("get_modifiers", { keys });
}

/** Each colony designation in `keys` the game data defines; empty without it. */
export function getColonyTypes(keys: string[]): Promise<ColonyTypeView[]> {
  return invoke<ColonyTypeView[]>("get_colony_types", { keys });
}

/** Every bypass kind of the loaded game data with its map icon frame; empty without it. */
export function getBypasses(): Promise<BypassView[]> {
  return invoke<BypassView[]>("get_bypasses");
}

/** Every solar system initializer of the loaded game data; empty without it. */
export function getInitializers(): Promise<InitializerView[]> {
  return invoke<InitializerView[]>("get_initializers");
}

/** Initializer `name`'s definition as the file that won it writes it, with its file and line; refused without game data and for a name it lacks. */
export function getInitializerDefinition(name: string): Promise<InitializerDefinition> {
  return invoke<InitializerDefinition>("get_initializer_definition", { name });
}

/** Every galaxy shape a scenario can list itself under, in the loaded game data's order; empty without it. */
export function getGalaxyShapes(): Promise<GalaxyShapeView[]> {
  return invoke<GalaxyShapeView[]>("get_galaxy_shapes");
}

/** The keys of the ages a pre-FTL civilisation goes through, first to last; empty without game data. */
export function getPreFtlAges(): Promise<string[]> {
  return invoke<string[]>("get_pre_ftl_ages");
}

/** Every precursor definition of the loaded game data, in definition order; empty without it. */
export function getPrecursors(): Promise<PrecursorView[]> {
  return invoke<PrecursorView[]>("get_precursors");
}

/** Calls `get_flag_groups`: the flag picker's groups for `level` that hold a flag; empty without game data. */
export function getFlagGroups(level: FlagLevel): Promise<FlagGroupCount[]> {
  return invoke<FlagGroupCount[]>("get_flag_groups", { level });
}

/** Calls `get_flags_in`: the flags of `level` in `group`, in name order; empty without game data. */
export function getFlagsIn(level: FlagLevel, group: FlagGroup): Promise<FlagRow[]> {
  return invoke<FlagRow[]>("get_flags_in", { level, group });
}

/** Calls `search_flags`: the flags of `level` whose name or label holds `text`; empty without game data. */
export function searchFlags(level: FlagLevel, text: string): Promise<FlagRow[]> {
  return invoke<FlagRow[]>("search_flags", { level, text });
}

/** Calls `get_flag`: flag `name` of `level` with every script that uses it; null without game data or for a name none uses. */
export function getFlag(level: FlagLevel, name: string): Promise<FlagView | null> {
  return invoke<FlagView | null>("get_flag", { level, name });
}

/**
 * The font file the game writes empire names on the map in, as base64; null without game data
 * or when the install names no TrueType file for it.
 */
export function getMapFont(): Promise<string | null> {
  return invoke<string | null>("get_map_font");
}

/** Every named map colour of the loaded game data; empty without it. */
export function getMapColors(): Promise<MapColor[]> {
  return invoke<MapColor[]>("get_map_colors");
}

/** The mod whose palette the map colours come from; null for vanilla's, or without game data. */
export function getMapColorSource(): Promise<string | null> {
  return invoke<string | null>("get_map_color_source");
}

/** Every emblem category and background of the loaded game data's flags; empty without it. */
export function getFlagParts(): Promise<FlagParts> {
  return invoke<FlagParts>("get_flag_parts");
}

/** Every planet class of the loaded game data; empty without it. */
export function getPlanetClasses(): Promise<PlanetClassView[]> {
  return invoke<PlanetClassView[]>("get_planet_classes");
}

/** Every terraforming candidate modifier of the loaded game data; empty without it. */
export function getTerraformCandidates(): Promise<TerraformCandidateView[]> {
  return invoke<TerraformCandidateView[]>("get_terraform_candidates");
}

/** Every starbase level of the loaded game data; empty without it. */
export function getStarbaseLevels(): Promise<StarbaseLevelView[]> {
  return invoke<StarbaseLevelView[]>("get_starbase_levels");
}

/** Every megastructure type of the loaded game data, with its models; empty without it. */
export function getMegastructureTypes(): Promise<MegastructureView[]> {
  return invoke<MegastructureView[]>("get_megastructure_types");
}

/**
 * Every ambient object of the loaded game data, with its portrait and the initializers that place
 * it; empty without it.
 */
export function getAmbientObjectTypes(): Promise<AmbientObjectView[]> {
  return invoke<AmbientObjectView[]>("get_ambient_object_types");
}

/** Every ship size of the loaded game data with its map icon key; empty without it. */
export function getShipSizes(): Promise<ShipSizeView[]> {
  return invoke<ShipSizeView[]>("get_ship_sizes");
}

/** Every country type of the loaded game data, sorted by name; empty without it. */
export function getCountryTypes(): Promise<CountryTypeView[]> {
  return invoke<CountryTypeView[]>("get_country_types");
}

/** Every resource an empire can store, in definition order; empty without game data. */
export function getStrategicResources(): Promise<StrategicResourceView[]> {
  return invoke<StrategicResourceView[]>("get_strategic_resources");
}

/** Every leader class, in definition order; empty without game data. */
export function getLeaderClasses(): Promise<LeaderClassView[]> {
  return invoke<LeaderClassView[]>("get_leader_classes");
}

/** Every trait a leader can have, in definition order; empty without game data. */
export function getLeaderTraits(): Promise<LeaderTraitView[]> {
  return invoke<LeaderTraitView[]>("get_leader_traits");
}

/** Every trait a species can have, in definition order; empty without game data. */
export function getSpeciesTraits(): Promise<SpeciesTraitView[]> {
  return invoke<SpeciesTraitView[]>("get_species_traits");
}

/** Every leader tier, in definition order, whose first is a new leader's; empty without game data. */
export function getLeaderTiers(): Promise<LeaderTierView[]> {
  return invoke<LeaderTierView[]>("get_leader_tiers");
}

/** Every council seat, in definition order; empty without game data. */
export function getCouncilPositions(): Promise<CouncilPositionView[]> {
  return invoke<CouncilPositionView[]>("get_council_positions");
}

/** Every ethic of the loaded game data, in definition order; empty without it. */
export function getEthics(): Promise<EthicView[]> {
  return invoke<EthicView[]>("get_ethics");
}

/** Every authority of the loaded game data, in definition order; empty without it. */
export function getAuthorities(): Promise<AuthorityView[]> {
  return invoke<AuthorityView[]>("get_authorities");
}

/** Every civic and origin of the loaded game data, in definition order; empty without it. */
export function getCivics(): Promise<CivicView[]> {
  return invoke<CivicView[]>("get_civics");
}

export function getResourceIcons(): Promise<ResourceIcon[]> {
  return invoke<ResourceIcon[]>("get_resource_icons");
}

/** Every loaded mod file that could change the L-Cluster outcome; empty without game data. */
export function getLgateOutcomeMods(): Promise<LGateModTouch[]> {
  return invoke<LGateModTouch[]>("get_lgate_outcome_mods");
}

/** One texture per key, in order, as PNG; a key that cannot be rendered carries its `error` inline. */
export function getTextures(keys: string[]): Promise<TextureView[]> {
  return invoke<TextureView[]>("get_textures", { keys });
}
