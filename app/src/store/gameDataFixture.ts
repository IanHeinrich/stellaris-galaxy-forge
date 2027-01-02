import { vi } from "vitest";
import { stubPrefs } from "../test/prefs";
import type { GameDataChanged } from "../generated/GameDataChanged";
import type { GameDataSummary } from "../generated/GameDataSummary";
import type { PrecursorView } from "../generated/PrecursorView";
import type { Progress } from "../generated/Progress";
import type { SpecialSystems } from "../generated/SpecialSystems";

import { bindStores } from "./bindStores";
import { useFileSessionStore } from "./fileSessionStore";
import { gameDataSummary, OPEN_RESULT } from "./fixture";
import { useGameDataStore } from "./gameDataStore";
import { resetStores } from "./storeFixture";
import {
  megastructureTypeView,
  planetClassView,
  shipSizeView,
  starbaseLevelView,
} from "../test/builders";
import { mockedIpc } from "../test/ipc";

export const SUMMARY: GameDataSummary = gameDataSummary();

export const SPECIAL: SpecialSystems = {
  systems: [
    {
      id: 4,
      primary: "landmark",
      kinds: ["landmark"],
      initializer: "special_init_01",
      initializer_known: true,
      source_file: null,
      flags: [],
      countries: [],
      label: "Landmark",
      label_is_generated_name: false,
    },
  ],
  counts: [{ kind: "landmark", count: 1, primary_count: 1 }],
  with_game_data: true,
};

/** The install's precursor definitions, in definition order. */
export const PRECURSORS: PrecursorView[] = [
  { key: "precursor_1", name: "Vultaum" },
  { key: "precursor_2", name: "Yuht" },
];

/** The galaxy fixture's system and nebula name keys, and the one starbase level's ship size; it has no countries. */
export const GALAXY_KEYS = [
  ...OPEN_RESULT.galaxy.systems.map((s) => s.name.key),
  ...OPEN_RESULT.galaxy.nebulae.map((n) => n.name.key),
  "starbase_outpost",
];

/** A country whose name the save writes as a template. */
export const RIHINAR = {
  id: 1,
  name: {
    key: "%ADJECTIVE%",
    literal: false,
    variables: [
      { name: "adjective", value: { key: "SPEC_RihiNar", literal: false, variables: [] } },
      { name: "1", value: { key: "Sovereignty", literal: true, variables: [] } },
    ],
  },
  name_key: "SPEC_RihiNar Sovereignty",
  country_type: "default",
  capital_system: null,
  colony_count: 0,
  system_count: 0,
  colors: [],
  border_color: null,
  fill_color: null,
  use_map_color: false,
  flag_icon: null,
  flag_background: null,
  flags: [],
};

/** What the armed commands hand back, refreshed by `armGameData` before every test. */
export const listeners = {
  progress: null as ((p: Progress) => void) | null,
  changed: null as ((c: GameDataChanged) => void) | null,
  unlisten: vi.fn<() => void>(),
  unlistenChanges: vi.fn<() => void>(),
  storage: new Map<string, string>(),
};

bindStores();

/** The state every game data test starts from: cleared stores and every command armed. */
export function armGameData(): void {
  resetStores();
  listeners.storage = stubPrefs();
  listeners.unlisten = vi.fn<() => void>();
  listeners.unlistenChanges = vi.fn<() => void>();
  listeners.progress = null;
  listeners.changed = null;
  armGameDataCommands();
}

/** Game data loaded the way the app loads it, over the commands `armGameData` arms. */
export async function loadGameData(summary: GameDataSummary = SUMMARY): Promise<void> {
  armGameDataCommands();
  mockedIpc.loadGameData.mockResolvedValue(summary);
  await useGameDataStore.getState().load();
}

function armGameDataCommands(): void {
  mockedIpc.onProgress.mockImplementation(async (h) => {
    listeners.progress = h;
    return listeners.unlisten;
  });
  mockedIpc.onGameDataChanged.mockImplementation(async (h) => {
    listeners.changed = h;
    return listeners.unlistenChanges;
  });
  mockedIpc.loadGameData.mockResolvedValue(SUMMARY);
  mockedIpc.unloadGameData.mockResolvedValue();
  mockedIpc.getSpecialSystems.mockResolvedValue(SPECIAL);
  mockedIpc.getScenarioOwners.mockResolvedValue(null);
  mockedIpc.getScenarioBypasses.mockResolvedValue(null);
  mockedIpc.getNames.mockImplementation(async (keys) =>
    Object.fromEntries(keys.map((k) => [k, k.replace(/^NAME_/, "")])),
  );
  mockedIpc.getGameTexts.mockResolvedValue({});
  mockedIpc.resolveNames.mockImplementation(async (names) =>
    names.map((name) => name.variables.map((v) => v.value.key).join(" ") || name.key),
  );
  mockedIpc.getStarClasses.mockResolvedValue([
    {
      key: "sc_g",
      texture_key: "star_class:g",
      icon_scale: 1,
      planet_keys: ["pc_g_star"],
      crisis_star_class: null,
      spawn_odds: 1,
      localised: true,
    },
  ]);
  mockedIpc.getMapColors.mockResolvedValue([
    { name: "red", map: "#ff0000", flag: "#ff0000", ship: "#ff0000" },
  ]);
  mockedIpc.getMapColorSource.mockResolvedValue(null);
  mockedIpc.getFlagParts.mockResolvedValue({
    emblems: [
      {
        name: "pointy",
        files: [{ file: "flag_pointy_2.dds", source: null }],
      },
    ],
    backgrounds: [{ file: "flag_bg_plain.dds", source: null }],
  });
  mockedIpc.getPlanetClasses.mockResolvedValue([planetClassView("pc_continental", false)]);
  mockedIpc.getPrecursors.mockResolvedValue(PRECURSORS);
  mockedIpc.getPreFtlAges.mockResolvedValue([]);
  mockedIpc.getTerraformCandidates.mockResolvedValue([]);
  mockedIpc.getDeposits.mockResolvedValue([
    {
      key: "d_minerals_5",
      icon: "GFX_deposit_minerals",
      category: "deposit_cat_minerals",
      produces: [["minerals", 5]],
      is_for_colonizable: true,
      station: null,
    },
  ]);
  mockedIpc.getBypasses.mockResolvedValue([
    { key: "gateway", icon_frame: 25, always_active: false, scripted_connection: false },
    { key: "relay_bypass", icon_frame: null, always_active: true, scripted_connection: false },
  ]);
  mockedIpc.getStarbaseLevels.mockResolvedValue([
    starbaseLevelView("starbase_outpost", {
      ship_size: "starbase_outpost",
      icon_frame: 1,
      map_icon: false,
      owner_built: true,
    }),
  ]);
  mockedIpc.getMegastructureTypes.mockResolvedValue([
    megastructureTypeView("think_tank_3", {
      entity: "thinktank_phase_03_entity",
      entity_offset: [0, -20],
    }),
  ]);
  mockedIpc.getShipSizes.mockResolvedValue([
    shipSizeView("corvette", { icon: "ship_size_military_1", role: "military" }),
  ]);
  mockedIpc.getResourceIcons.mockResolvedValue([
    { resource: "energy", sprite: "GFX_resource_energy" },
  ]);
  mockedIpc.getCountryTypes.mockResolvedValue([
    {
      name: "amoeba",
      is_space_critter: true,
      space_creatures: true,
      generate_borders: false,
      is_enclave: false,
      fallen_empire: false,
      awakened: false,
      playable: false,
      leviathan: false,
    },
  ]);
  mockedIpc.getStrategicResources.mockResolvedValue([]);
  mockedIpc.getRelicDefs.mockResolvedValue([]);
  mockedIpc.getLeaderClasses.mockResolvedValue([]);
  mockedIpc.getLeaderTraits.mockResolvedValue([]);
  mockedIpc.getSpeciesTraits.mockResolvedValue([]);
  mockedIpc.getLeaderTiers.mockResolvedValue([]);
  mockedIpc.getCouncilPositions.mockResolvedValue([]);
  mockedIpc.getEthics.mockResolvedValue([]);
  mockedIpc.getAuthorities.mockResolvedValue([]);
  mockedIpc.getCivics.mockResolvedValue([]);
  mockedIpc.getLgateOutcomeMods.mockResolvedValue([]);
}

/** Puts back the real `localStorage` and the document the save hooks watch. */
export function releaseGameData(): void {
  vi.unstubAllGlobals();
  useFileSessionStore.setState({ kind: null });
}
