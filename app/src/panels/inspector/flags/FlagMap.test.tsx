import { renderToStaticMarkup } from "react-dom/server";
import { afterEach, beforeEach, expect, it, vi } from "vitest";

vi.mock("react", async () => (await import("../../../test/hookHost")).hostedReact("place"));
vi.mock("zustand", () => import("../../../test/zustandSnapshot"));
vi.mock("../../../map/still/StillCanvas", () => ({ StillCanvas: vi.fn(() => null) }));

import type { FlagLevel } from "../../../generated/FlagLevel";
import type { FlagRow } from "../../../generated/FlagRow";
import type { FlaggedGalaxy } from "../../../map/still/flaggedGalaxy";
import { StillCanvas } from "../../../map/still/StillCanvas";
import { bindStores } from "../../../store/bindStores";
import { OPEN_RESULT } from "../../../store/fixture";
import { useGameDataStore } from "../../../store/gameDataStore";
import { useFlagPickerStore } from "../../../store/pickers/flagPickerStore";
import { armSession, resetStores } from "../../../store/storeFixture";
import { dayOneFlags, placedNode } from "../../../test/builders";
import { lastDrawn } from "../../../test/drawn";
import { hookHost } from "../../../test/hookHost";
import { mockedIpc } from "../../../test/ipc";
import { PickerWindows } from "../../../test/pickerWindows";
import { openWith } from "../../../test/session";
import { BrowseDialog } from "../../browseDialog/BrowseDialog";

bindStores();

const SYSTEMS = [
  { ...placedNode(1, 0, 0), flags: dayOneFlags("guardian") },
  { ...placedNode(2, 90, 0), flags: dayOneFlags("guardian", "nest") },
  { ...placedNode(3, 0, 70), flags: dayOneFlags("guardian") },
];
const [FIRST, SECOND, THIRD] = SYSTEMS.map(({ x, y }) => ({ x, y }));

const flag = (level: FlagLevel, name: string): FlagRow => ({
  level,
  name,
  label: name,
  set: true,
  template: null,
  sources: ["vanilla"],
});

/** The flag window open for a flag of `level`, its first row lit. */
async function opened(level: FlagLevel) {
  mockedIpc.searchFlags.mockResolvedValue(
    ["guardian", "nest", "unused"].map((name) => flag(level, name)),
  );
  void useFlagPickerStore.getState().open({ key: "brush", level, choose: () => undefined });
  await vi.advanceTimersByTimeAsync(0);
  const host = hookHost(() => renderToStaticMarkup(<PickerWindows />));
  /** Draws the window; what its small map is given, `null` for a window without one. */
  const map = () => {
    vi.mocked(StillCanvas).mockClear();
    host.render();
    const html = host.render();
    const given = vi.mocked(StillCanvas).mock.lastCall?.[0];
    if (given === undefined) return { html, given };
    return { html, given: { subject: given.subject as FlaggedGalaxy | null, label: given.label } };
  };
  const light = (name: string) =>
    (
      lastDrawn(({ type }) => type === BrowseDialog, "the window") as {
        onHighlight(key: string): void;
      }
    ).onHighlight(name);
  return { map, light };
}

const marked = (points: readonly object[]) => ({ systems: SYSTEMS, marked: points });

beforeEach(async () => {
  resetStores();
  armSession();
  await openWith(OPEN_RESULT, { galaxy: { systems: SYSTEMS } });
  useGameDataStore.setState({ status: "ready" });
  mockedIpc.getFlagGroups.mockResolvedValue([]);
  mockedIpc.getFlag.mockResolvedValue(null);
  vi.useFakeTimers();
  vi.stubGlobal("document", { activeElement: null, addEventListener: () => undefined });
  vi.stubGlobal("HTMLElement", class {});
});

afterEach(() => {
  vi.useRealTimers();
});

it("marks every system that has the flag, once the player rests on it", async () => {
  const { map, light } = await opened("system");
  expect(map().given).toEqual({ subject: null, label: "Galaxy map with 3 systems marked" });
  vi.advanceTimersByTime(150);
  const first = map().given!;
  expect(first.subject).toEqual(marked([FIRST, SECOND, THIRD]));

  light("nest");
  expect(map().given!.label).toBe("Galaxy map with 1 system marked");
  vi.advanceTimersByTime(149);
  expect(map().given!.subject, "nothing is drawn on the way past").toBe(first.subject);
  vi.advanceTimersByTime(1);
  expect(map().given!.subject).toEqual(marked([SECOND]));
});

it("says in words that no system has the flag, and hides the map until one has", async () => {
  const { map, light } = await opened("system");
  expect(map().html).toContain("On: 3 systems");
  light("unused");
  const { html, given } = map();
  expect(html).toContain("On: no system in this galaxy");
  expect(html).toContain('<div class="flag-map-none">');
  expect(given, "the same map, so the next is there at once").toBeDefined();
  vi.advanceTimersByTime(150);
  expect(map().given!.subject).toEqual(marked([]));

  light("nest");
  const next = map();
  expect(next.html).not.toContain("flag-map-none");
  expect(next.given!.subject, "an unmarked galaxy, not an empty box").toEqual(marked([]));
});

it("draws no map for a flag that goes on empires", async () => {
  const { map } = await opened("country");
  const { html, given } = map();
  expect(html).toContain("guardian");
  expect(given).toBeUndefined();
  expect(html).not.toContain("in this galaxy");
});
