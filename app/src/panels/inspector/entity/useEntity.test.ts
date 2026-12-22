import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../../../api/ipc");
vi.mock("react", async () => (await import("../../../test/hookHost")).hostedReact());
vi.mock("zustand", () => import("../../../test/zustandSnapshot"));

import { useEntityStore } from "../../../store/entityStore";
import { editResult } from "../../../store/fixture";
import { hookHost } from "../../../test/hookHost";
import { mockedIpc } from "../../../test/ipc";
import { until } from "../../../test/wait";
import { useStoredResources } from "./useEntity";

const EMPIRE = 7;
const energy = (amount: number) => [{ resource: "energy", amount }];

beforeEach(() => {
  vi.clearAllMocks();
  useEntityStore.getState().clear();
});

describe("an empire's stored resources on its page", () => {
  it("are read when it opens and again after an edit, undo or redo to that empire alone", async () => {
    const host = hookHost(() => useStoredResources(EMPIRE));
    const touch = (id: number) =>
      useEntityStore
        .getState()
        .noteEdit(editResult({ touched_entities: [{ kind: "country", id }] }));
    mockedIpc.getStoredResources.mockResolvedValueOnce(energy(100));
    expect(host.render()).toBeUndefined();
    await until(() => expect(host.render()).toEqual(energy(100)));

    touch(EMPIRE + 1);
    host.render();
    expect(mockedIpc.getStoredResources).toHaveBeenCalledTimes(1);

    for (const amount of [5, 100, 5]) {
      const before = host.render();
      mockedIpc.getStoredResources.mockResolvedValueOnce(energy(amount));
      touch(EMPIRE);
      expect(host.render()).toBe(before);
      await until(() => expect(host.render()).toEqual(energy(amount)));
    }
    expect(mockedIpc.getStoredResources).toHaveBeenCalledTimes(4);
  });
});
