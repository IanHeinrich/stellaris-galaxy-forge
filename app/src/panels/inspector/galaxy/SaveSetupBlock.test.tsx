import { renderToStaticMarkup } from "react-dom/server";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { GalaxySetting } from "../../../generated/GalaxySetting";
import type { GalaxySettings } from "../../../generated/GalaxySettings";
import type { SaveMeta } from "../../../generated/SaveMeta";

vi.mock("../../../api/ipc");
vi.mock("../../../api/events");
vi.mock("zustand", () => import("../../../test/zustandSnapshot"));

import { SETTING_WORDS } from "../../../generated/constants";
import { t } from "../../../lib/i18n";
import { bindStores } from "../../../store/bindStores";
import { useFileSessionStore } from "../../../store/fileSessionStore";
import { editResult, OPEN_RESULT, SCENARIO_RESULT } from "../../../store/fixture";
import { useGalaxyStore } from "../../../store/galaxyStore";
import { useGameDataStore } from "../../../store/gameDataStore";
import { useInspectorStore } from "../../../store/inspectorStore";
import { armSession, resetStores } from "../../../store/storeFixture";
import { galaxySettings, gameDataSummary, saveMeta } from "../../../test/builders";
import { drawnBy, drawnField } from "../../../test/drawn";
import { flush } from "../../../test/flush";
import { mockedIpc } from "../../../test/ipc";
import { openWith } from "../../../test/session";
import { until } from "../../../test/wait";
import { PickerField, TextField } from "../../EditField";
import { GalaxyView } from "./GalaxyView";
import {
  COST_ROWS,
  SETUP_ROWS,
  STORM_ROWS,
  TIMED_VICTORY_OFF,
  VICTORY_YEAR_REACHED,
} from "./saveSetup";

bindStores();
beforeEach(() => {
  resetStores();
  armSession();
  mockedIpc.openAsScenario.mockResolvedValue(SCENARIO_RESULT);
  mockedIpc.applyOp.mockResolvedValue(editResult());
});

const galaxy = () => renderToStaticMarkup(<GalaxyView />);

describe("the Game setup block", () => {
  /** What the 3.4 sample's `galaxy` block holds of the settings the page edits. */
  const OLD = galaxySettings({
    difficulty: "ensign",
    difficulty_adjusted_ai_modifiers: null,
    scaling: "no",
    aggressiveness: "normal",
    crisis_type: "any",
    crises: 1,
    logistic_ceiling: 1.5,
    logistic_ceiling_v2: null,
    traditions: null,
    technology_difficulty_scale: null,
    naval_capacity_mult: null,
    command_limit_galaxy_mult: null,
    logistics_fleet_upkeep_costs: null,
    logistics_planet_deficit_costs: null,
    ideology_reach_scaling: null,
    cosmic_storm_early_game_spawn_chance_scale: null,
    cosmic_storm_mid_game_spawn_chance_scale: null,
    cosmic_storm_late_game_spawn_chance_scale: null,
    cosmic_storm_early_game_spawn_max_cap: null,
    cosmic_storm_mid_game_spawn_max_cap: null,
    cosmic_storm_late_game_spawn_max_cap: null,
    cosmic_storm_spawn_cooldown_scale: null,
    cosmic_storm_devastation: null,
    voidworms_scaling: null,
    cutholoids_scaling: null,
    fallen_empire_strength_scale: null,
  });

  /** Opens a save with `settings` and `meta`, with its closed sections open. */
  async function openSettings(
    settings: GalaxySettings,
    meta: Partial<SaveMeta> = {},
  ): Promise<void> {
    const written = saveMeta({ date: "2200.01.01", version: "Corona Borealis v4.6.2", ...meta });
    await openWith({ ...OPEN_RESULT, meta: written }, { galaxy: { settings } });
    useInspectorStore.setState({ sections: { "galaxy.settings": false, "galaxy.storms": false } });
  }

  const block = () => {
    const html = drawnBy(galaxy);
    return html.slice(html.indexOf('aria-label="Game setup"'), html.indexOf(">Counts<"));
  };
  const labels = (html: string) =>
    [...html.matchAll(/<span class="edit-label">([^<]*)<\/span>/g)].map(([, label]) => label);
  const sent = (key: string, value: string | number | boolean) =>
    until(() =>
      expect(mockedIpc.applyOp).toHaveBeenLastCalledWith({
        type: "SetGalaxySetting",
        setting: { key, value },
      }),
    );
  const numbered = (label: string) =>
    drawnField(TextField, label) as { value: number; title?: string; onCommit(n: number): void };

  const SHARED = [
    "Scaling difficulty",
    "AI aggressiveness",
    "Crisis",
    "Crisis strength",
    "Mid-game year",
    "End-game year",
    "Victory year",
  ];

  it("has a row for each setting a 4.6 save holds, and only those a 3.4 save holds", async () => {
    await openSettings(galaxySettings());
    expect(labels(block())).toEqual([
      "Difficulty",
      "AI modifiers",
      ...SHARED,
      "Voidworm scaling",
      "Cutholoid scaling",
      "Fallen empire strength",
      "Chance (early · mid · late)",
      "Cap (early · mid · late)",
      "Cooldown",
      "Devastation",
      "Technology cost",
      "Difficulty-adjusted technology cost",
      "Tradition cost",
      "Naval capacity",
      "Command limit",
      "Logistic growth ceiling",
      "Growth required scaling",
      "Fleet upkeep logistics cost",
      "Planetary deficit logistics cost",
      "Ideology reach scaling",
    ]);

    await openSettings(OLD);
    expect(labels(block())).toEqual([
      "Difficulty",
      ...SHARED,
      "Technology cost",
      "Logistic growth ceiling",
      "Growth required scaling",
    ]);
  });

  it("offers the words of the save's own version, named as the install names them", async () => {
    await openSettings(galaxySettings());
    useGameDataStore.setState({ names: new Map([["DIFFICULTY_CADET", "候补军官"]]) });
    block();
    const words = (label: string) => drawnField(PickerField, label).items.map((item) => item.label);
    expect(words("Difficulty")).toEqual([
      "Civilian",
      "候补军官",
      "Ensign",
      "Captain",
      "Commodore",
      "Admiral",
      "Grand admiral",
    ]);
    expect(words("Scaling difficulty")).toEqual(["Off", "Mid", "Late"]);
    drawnField(PickerField, "Difficulty").onPick("cadet");
    await sent("difficulty", "cadet");

    await openSettings(OLD, { version: "Cepheus v3.4.5" });
    block();
    expect(words("Scaling difficulty")).toEqual(["No"]);
    expect(words("Difficulty")).not.toContain("Civilian");
    expect(words("Crisis")).toEqual(["Any", "Prethoryn", "Unbidden", "Contingency"]);
  });

  it("offers a crisis from the version that has it, and one the save holds whatever its version", async () => {
    const crises = () => drawnField(PickerField, "Crisis").items.map((item) => item.key);
    const newest = ["any", "all", "prethoryn", "unbidden", "contingency", "synth_queen"];
    for (const [version, offered] of [
      ["Eridanus v3.11.3", newest.slice(0, -1)],
      ["Andromeda v3.12.5", newest],
      ["a version nobody can read", newest],
    ] as const) {
      await openSettings(galaxySettings(), { version });
      block();
      expect(crises(), version).toEqual(offered);
    }

    await openSettings(galaxySettings({ crisis_type: "synth_queen" }), {
      version: "Eridanus v3.11.3",
    });
    block();
    expect(drawnField(PickerField, "Crisis").current.key).toBe("synth_queen");
    expect(crises()).toContain("synth_queen");
  });

  it("turns the AI modifiers on, with the install's own name on hover, and only where the save has them", async () => {
    await openSettings(galaxySettings());
    useGameDataStore.setState({
      names: new Map([["DIFFICULTY_ADJUSTED_AI_MODIFIERS", "Difficulty Adjusted AI Modifiers"]]),
    });
    const html = block();
    const at = html.indexOf(">AI modifiers<");
    expect(at).toBeGreaterThan(html.indexOf(">Difficulty<"));
    expect(at).toBeLessThan(html.indexOf(">Scaling difficulty<"));
    const { current, title, onPick } = drawnField(PickerField, "AI modifiers");
    expect(current.label).toBe("Off");
    expect(title).toBe("Difficulty Adjusted AI Modifiers");
    onPick("on");
    await sent("difficulty_adjusted_ai_modifiers", true);

    await openSettings(OLD);
    expect(block()).not.toContain("AI modifiers");
  });

  it("keeps a word it does not know as the current row, as the save writes it", async () => {
    await openSettings(galaxySettings({ crisis_type: "sgf_modded_crisis" }));
    block();
    const { current, items } = drawnField(PickerField, "Crisis");
    expect(current.label).toBe("sgf_modded_crisis");
    expect(items.map((item) => item.key)).toEqual([
      "sgf_modded_crisis",
      ...SETTING_WORDS.crisis_type,
    ]);
  });

  it("shows and takes years as calendar years, with the install's range as a hint", async () => {
    await openSettings(galaxySettings());
    useGameDataStore.setState({
      summary: gameDataSummary({ setting_ranges: { mid_game_start: { min: 25, max: 400 } } }),
    });
    block();
    expect(numbered("Mid-game year").value).toBe(2300);
    expect(numbered("Mid-game year").title).toBe("The game's setup screen offers 2225 to 2600.");
    expect(numbered("Crisis strength").title).toBeUndefined();

    numbered("Mid-game year").onCommit(3400);
    await sent("mid_game_start", 1200);
    numbered("Crisis strength").onCommit(0.25);
    await sent("crises", 0.25);
    numbered("Mid-game cosmic storm cap").onCommit(400);
    await sent("cosmic_storm_mid_game_spawn_max_cap", 400);

    mockedIpc.applyOp.mockClear();
    numbered("Crisis strength").onCommit(4);
    await flush();
    expect(mockedIpc.applyOp).not.toHaveBeenCalled();
  });

  it("says why it takes no year before 2200, no count below zero and none the save can't hold", async () => {
    await openSettings(galaxySettings());
    block();
    const { setError } = useFileSessionStore.getState();
    for (const [label, typed, why] of [
      ["Victory year", 2100, "The year can't be before 2200."],
      ["Mid-game cosmic storm cap", -1, "This number can't be below zero."],
      ["Victory year", 5_000_000_000, "This number is too large for a save."],
      ["Mid-game cosmic storm cap", 5_000_000_000, "This number is too large for a save."],
    ] as const) {
      setError(null);
      numbered(label).onCommit(typed);
      expect(useFileSessionStore.getState().error, `${label} ${typed}`).toBe(why);
    }
    await flush();
    expect(mockedIpc.applyOp).not.toHaveBeenCalled();
  });

  it("says timed victory is off at the setup screen's highest year, and how to turn it off", async () => {
    const summary = gameDataSummary({ setting_ranges: { victory_year: { min: 100, max: 1050 } } });
    const off = t(TIMED_VICTORY_OFF);
    await openSettings(galaxySettings({ victory_year: 1050 }), { date: "3300.01.01" });
    expect(block()).not.toContain(off);

    useGameDataStore.setState({ summary });
    expect(block()).toContain(`<div class="edit-note">${off}</div>`);
    expect(block()).not.toContain(t(VICTORY_YEAR_REACHED));
    expect(numbered("Victory year").title).toBe(
      "The game's setup screen offers 2300 to 3250. 3250 turns timed victory off.",
    );

    for (const victory_year of [1000, 1100]) {
      await openSettings(galaxySettings({ victory_year }));
      useGameDataStore.setState({ summary });
      expect(block(), String(victory_year)).not.toContain(off);
    }
  });

  it("shows the edited setting once the edit comes back", async () => {
    await openSettings(galaxySettings());
    block();
    mockedIpc.applyOp.mockResolvedValueOnce(
      editResult({ delta: { systems: [], settings: galaxySettings({ crises: 0.25 }) } }),
    );
    numbered("Crisis strength").onCommit(0.25);
    await until(() => expect(useGalaxyStore.getState().settings?.crises).toBe(0.25));
    block();
    expect(numbered("Crisis strength").value).toBe(0.25);
  });

  it("warns under a victory year the save has reached, and only then", async () => {
    await openSettings(galaxySettings({ victory_year: 1 }), { date: "2200.12.30" });
    expect(block()).not.toContain(t(VICTORY_YEAR_REACHED));

    await openSettings(galaxySettings({ victory_year: 1 }), { date: "2201.01.01" });
    const html = block();
    const warning = html.indexOf(`<div class="edit-note warn">${t(VICTORY_YEAR_REACHED)}</div>`);
    expect(warning).toBeGreaterThan(html.indexOf(">Victory year<"));
    expect(warning).toBeLessThan(html.indexOf(">Voidworm scaling"));
  });

  it("has a row for every setting the op takes", () => {
    const EVERY_SETTING: Record<GalaxySetting["key"], true> = {
      difficulty: true,
      difficulty_adjusted_ai_modifiers: true,
      scaling: true,
      aggressiveness: true,
      crisis_type: true,
      crises: true,
      mid_game_start: true,
      end_game_start: true,
      victory_year: true,
      cosmic_storm_early_game_spawn_chance_scale: true,
      cosmic_storm_mid_game_spawn_chance_scale: true,
      cosmic_storm_late_game_spawn_chance_scale: true,
      cosmic_storm_early_game_spawn_max_cap: true,
      cosmic_storm_mid_game_spawn_max_cap: true,
      cosmic_storm_late_game_spawn_max_cap: true,
      cosmic_storm_spawn_cooldown_scale: true,
      cosmic_storm_devastation: true,
      voidworms_scaling: true,
      cutholoids_scaling: true,
      fallen_empire_strength_scale: true,
      technology: true,
      technology_difficulty_scale: true,
      traditions: true,
      naval_capacity_mult: true,
      command_limit_galaxy_mult: true,
      logistic_ceiling: true,
      logistic_ceiling_v2: true,
      growth_scale: true,
      logistics_fleet_upkeep_costs: true,
      logistics_planet_deficit_costs: true,
      ideology_reach_scaling: true,
    };
    const keys = [...SETUP_ROWS, ...STORM_ROWS, ...COST_ROWS].flatMap((row) =>
      row.kind === "numbers" ? row.numbers.map(({ key }) => key) : [row.key],
    );
    expect([...keys].sort()).toEqual(Object.keys(EVERY_SETTING).sort());
  });

  it("is not on a scenario's page", async () => {
    await useFileSessionStore.getState().openScenarioFrom(SCENARIO_RESULT.path);
    expect(galaxy()).not.toContain("Victory year");
  });
});
