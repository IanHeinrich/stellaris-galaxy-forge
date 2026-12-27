import { renderToStaticMarkup } from "react-dom/server";
import { expect, vi } from "vitest";
import type { ClusterRoll } from "../../generated/ClusterRoll";
import type { PickSummary } from "../../generated/PickSummary";
import type { SpecialLayout } from "../../generated/SpecialLayout";
import type { SpecialPick } from "../../generated/SpecialPick";
import { SPECIAL_GROUP } from "../../lib/addSystemRows";
import { msg } from "../../lib/i18n";
import { ready } from "../../lib/read";
import { editResult, OPEN_RESULT } from "../../store/fixture";
import { specialLinksNow } from "../../store/galaxy/specialLinks";
import { useGameDataStore } from "../../store/gameDataStore";
import { useAddSystemStore } from "../../store/pickers/addSystemStore";
import { armSession, resetStores } from "../../store/storeFixture";
import { clusterMember, clusterPick, detail, pickSummary as summary } from "../../test/builders";
import { drawnBrowseKeys, drawnBy } from "../../test/drawn";
import { mockedIpc } from "../../test/ipc";
import { stubPrefs } from "../../test/prefs";
import { openWith } from "../../test/session";
import { until } from "../../test/wait";
import { AddSystemWindow } from "./AddSystemWindow";

/** The preferences each test writes. */
export const stored = new Map<string, string>();

export const layout = (
  key: string,
  label: string,
  extra: Partial<SpecialLayout> = {},
  card: Partial<PickSummary> = {},
  varies = false,
): SpecialPick => ({
  layout: {
    key,
    label: detail(label),
    unique: false,
    capped: false,
    in_galaxy: 0,
    dlc: null,
    group: null,
    ...extra,
  },
  summary: summary({
    ...(extra.capped ? { max_instances: 1, in_galaxy: extra.in_galaxy } : {}),
    ...card,
  }),
  varies,
});

export const SEDDOM = layout(
  "breachsealer_system",
  "Seddom",
  { unique: true },
  {
    comes_with: [{ kind: "anomaly", key: "BREACHSEALER_CAT", name: "Breachsealer" }],
    comes_without: ["ambient_objects"],
  },
);
/** The system that holds Sol's story, called something else. */
export const SOL_AT = 4;
export const SOL = layout(
  "sol_system",
  "Sol",
  { unique: true },
  { comes_without: ["pre_ftl_civilisation"], story_kept: { system: SOL_AT } },
);
export const ARBOREAL = layout("wooden", "Arboreal World", {
  dlc: { name: "Cosmic Storms", met: false },
});
export const METAL = layout(
  "metal",
  "Metal Planet",
  { dlc: { name: "Cosmic Storms", met: true } },
  { planets: { min: 4, max: 4 } },
);
export const RING = layout("ring", "Ring Cluster", { group: "Zeta Mod" });
export const STORY = layout("story", "Story System", { group: "Alpha Mod" });
export const PICKS = [RING, SOL, ARBOREAL, STORY, SEDDOM, METAL];
export const RATLINGS = clusterPick(
  { dlc: { name: "Distant Stars", met: true } },
  {
    star_classes: [
      { key: "sc_pulsar", name: "Pulsar" },
      { key: "sc_m", name: "Class M Star" },
    ],
  },
);
export const LEADER = clusterPick(
  {
    key: "legendary_leader",
    label: detail("Legendary Leader"),
    story_kept: msg("core.cluster.legendary_leader.story_kept"),
    layouts: ["paragon_1", "paragon_2", "paragon_3", "paragon_4"],
    lanes: 3,
    in_galaxy: 1,
  },
  {
    max_instances: 1,
    in_galaxy: 1,
    story_kept: { system: null },
    comes_with: [{ kind: "dig_site", key: "LEGEND_SITE", name: "A Legend's Trail" }],
  },
);
export const RATLINGS_KEY = "cluster:junk_ratlings";
export const LEADER_KEY = "cluster:legendary_leader";
export const ROLL: ClusterRoll = {
  members: [
    clusterMember("Ratling Home", { x: -50, y: -20, star_class: "sc_pulsar" }),
    clusterMember("Ruinous Core", { layout: "ratling_1_2", x: -10, y: 10 }),
    clusterMember("Silent Colony", { layout: "ratling_1_3", x: -90, y: 15 }),
  ],
  lanes: [
    [0, 1],
    [0, 2],
  ],
};
export const SAME_POINT = "Ostrava is already at this point";
export const REFUSED: ClusterRoll = {
  ...ROLL,
  members: ROLL.members.map((m, i) => (i === 2 ? { ...m, refused: detail(SAME_POINT) } : m)),
};

export const picker = () => useAddSystemStore.getState();
export const rolledWith = () => mockedIpc.rollSpecialCluster.mock.calls.map(([seed]) => seed);

/** The existing systems a layout placed at (x, y) is joined to, as the planner lays them now. */
export const linksAt = (x: number, y: number) =>
  specialLinksNow({ places: [{ x, y, star_class: null, refused: null }], lanes: [] }).map(
    ([, system]) => system,
  );

/** Opens the window at the world point `at`, once its rows are read. */
export async function openPicker(at: { x: number; y: number }, group = SPECIAL_GROUP) {
  picker().openAt(at, group);
  await until(() => expect(picker().special.kind).toBe("ready"));
}
export const render = () => drawnBy(() => renderToStaticMarkup(<AddSystemWindow />));
export const rowKeys = (html: string) =>
  [...html.matchAll(/id="as-row-([^"]+)"/g)].map((m) => m[1]);
export const groupLabels = (html: string) =>
  [...html.matchAll(/<span class="browse-group-label">([^<]+)<\/span>/g)].map((m) => m[1]);

/**
 * Presses `key` in the search field as the picker stands now; the static renderer attaches no
 * ref, so the field's own ref is null, as the target is. `repeat` is for a held key's repeats.
 */
export function press(key: string, repeat = false) {
  render();
  drawnBrowseKeys()({
    key,
    repeat,
    shiftKey: false,
    ctrlKey: false,
    metaKey: false,
    target: null,
    preventDefault: vi.fn(),
  });
}

/** A save open on the picks above, and every add answered. */
export async function openSave() {
  resetStores();
  stubPrefs(stored);
  armSession();
  await openWith(OPEN_RESULT);
  useGameDataStore.setState({ status: "ready", rolledStarClasses: ready([]) });
  mockedIpc.getSpecialLayouts.mockResolvedValue(PICKS);
  mockedIpc.getSpecialClusters.mockResolvedValue([RATLINGS, LEADER]);
  mockedIpc.addSpecialSystem.mockResolvedValue(editResult({ delta: { systems: [] } }));
  mockedIpc.addSpecialCluster.mockResolvedValue(editResult({ delta: { systems: [] } }));
  mockedIpc.rollSpecialCluster.mockResolvedValue(ROLL);
  mockedIpc.showNewSystems.mockResolvedValue([]);
}
