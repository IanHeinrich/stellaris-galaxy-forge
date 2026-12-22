import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../../../../api/ipc");
vi.mock("../../../../api/events");
vi.mock("../../../useTextureUrl", () => ({ useTextureUrl: () => undefined }));
vi.mock("zustand", () => import("../../../../test/zustandSnapshot"));

import type { FleetSummary } from "../../../../generated/FleetSummary";
import { bindStores } from "../../../../store/bindStores";
import { useMapChromeStore } from "../../../../store/mapChromeStore";
import { drawnBy, lastDrawn } from "../../../../test/drawn";
import { details, fleet, land, open, overview, resetStores, SYSTEM } from "../../inspectorFixture";
import { DrillRow } from "../../parts";

bindStores();

afterEach(() => {
  vi.useRealTimers();
  vi.unstubAllGlobals();
});

beforeEach(async () => {
  vi.useFakeTimers();
  vi.clearAllMocks();
  resetStores();
  await open("save");
});

/** The row of the system's one fleet, drawn with `over`. */
async function fleetRow(over: Partial<FleetSummary> = {}) {
  await land(details({ fleets_present: [fleet(20, "Patrol", { military: true, ...over })] }));
  drawnBy(overview);
  return lastDrawn(
    ({ type, props }) => type === DrillRow && props.requires === "details",
    "a fleet row",
  ) as { onContextMenu?: (e: object) => void };
}

describe("a fleet's row", () => {
  it("opens the fleet's menu at the pointer on a right-click", async () => {
    vi.stubGlobal("document", { querySelector: () => null });
    const row = await fleetRow();
    row.onContextMenu?.({ preventDefault: vi.fn(), clientX: 40, clientY: 30 });
    expect(useMapChromeStore.getState().contextMenu).toEqual({
      target: { kind: "fleetRow", system: SYSTEM, id: 20 },
      x: 40,
      y: 30,
    });
  });

  it("has none for a station", async () => {
    expect((await fleetRow({ station: true })).onContextMenu).toBeUndefined();
  });
});
