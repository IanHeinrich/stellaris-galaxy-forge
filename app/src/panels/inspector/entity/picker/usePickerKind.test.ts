import { expect, it, vi } from "vitest";

vi.mock("../../../useTextureUrl", () => ({ useTextureUrl: () => undefined }));
vi.mock("zustand", () => import("../../../../test/zustandSnapshot"));
vi.mock("react", async () => (await import("../../../../test/hookHost")).hostedReact());

import { wordingText } from "../../../../lib/i18n";
import { bindStores } from "../../../../store/bindStores";
import { useFlagPickerStore, type FlagPickTarget } from "../../../../store/pickers/flagPickerStore";
import { resetStores } from "../../../../store/storeFixture";
import { hookHost } from "../../../../test/hookHost";
import { mockedIpc } from "../../../../test/ipc";
import { until } from "../../../../test/wait";
import { FLAG_PICKER } from "../../flags/FlagPicker";
import { usePickerKind } from "./usePickerKind";

bindStores();

const TARGET: FlagPickTarget = {
  key: "system:3",
  holders: [{ holder: { kind: "system", system: 3 }, names: [] }],
  level: "system",
  system: 3,
  sends: null,
};

it("shows the flag groups once they are read, though the flags couldn't be", async () => {
  resetStores();
  mockedIpc.getFlagGroups.mockResolvedValue([{ group: { kind: "spawn_markers" }, count: 7 }]);
  mockedIpc.getFlagsIn.mockResolvedValue([]);
  mockedIpc.searchFlags.mockRejectedValue("no catalogue");
  const host = hookHost(() => usePickerKind(FLAG_PICKER, TARGET));
  const chips = () => host.render().chips.map(wordingText);
  expect(chips()).toEqual(["All"]);
  await until(() => expect(useFlagPickerStore.getState().grouped.kind).toBe("ready"));
  await until(() => expect(useFlagPickerStore.getState().choices.kind).toBe("failed"));
  expect(chips()).toEqual(["All", "Spawn markers"]);
  host.unmount();
});
