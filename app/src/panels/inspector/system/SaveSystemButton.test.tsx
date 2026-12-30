import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { detailOf } from "../../../store/fixture";

// The row icons come from the map's texture cache, which no test renderer can fill.
vi.mock("../../useTextureUrl", () => ({ useTextureUrl: () => undefined }));
vi.mock("zustand", () => import("../../../test/zustandSnapshot"));

import { SAVE_CAPABILITIES } from "../../../lib/capabilities";
import { bindStores } from "../../../store/bindStores";
import { useFileSessionStore } from "../../../store/fileSessionStore";
import { useSaveSystemStore } from "../../../store/pickers/saveSystemStore";
import { drawnBy, drawnButton } from "../../../test/drawn";
import { buttons } from "../../../test/elements";
import { mockedIpc } from "../../../test/ipc";
import { open, overview, resetStores, SYSTEM } from "../inspectorFixture";

bindStores();

afterEach(() => {
  vi.useRealTimers();
});

beforeEach(() => {
  vi.useFakeTimers();
  vi.clearAllMocks();
  resetStores();
});

/** Opens the save as one whose own systems can be deleted. */
function deletesSystems(): void {
  const capabilities = { ...SAVE_CAPABILITIES, delete_systems: true };
  useFileSessionStore.setState({ capabilities });
}

describe("Save to My systems… on a system's page", () => {
  const save = "Save to My systems…";

  it("stands before Delete system, on a held system and an added one, and opens the dialog", async () => {
    await open("save");
    deletesSystems();
    const held = buttons(drawnBy(overview));
    expect(held.indexOf(save)).toBeGreaterThan(-1);
    expect(held.indexOf(save)).toBeLessThan(held.indexOf("Delete system"));
    drawnButton(save).onClick();
    expect(useSaveSystemStore.getState().system).toBe(SYSTEM);

    mockedIpc.getSystem.mockImplementation(async (id) => {
      const detail = detailOf(id);
      return { ...detail, system: { ...detail.system, added: true } };
    });
    await open("save");
    deletesSystems();
    const added = buttons(overview());
    expect(added.filter((label) => label === save)).toHaveLength(1);
    expect(added.indexOf(save)).toBe(added.indexOf("Delete system") - 1);
  });

  it("isn't there where the document takes no added systems", async () => {
    await open("save");
    expect(buttons(overview())).toContain(save);
    useFileSessionStore.setState({ capabilities: { ...SAVE_CAPABILITIES, added_systems: false } });
    expect(buttons(overview())).not.toContain(save);

    await open("scenario");
    expect(buttons(overview())).not.toContain(save);
  });
});
