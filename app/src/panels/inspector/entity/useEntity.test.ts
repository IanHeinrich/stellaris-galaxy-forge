import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../../../api/ipc");
vi.mock("react", async () => (await import("../../../test/hookHost")).hostedReact());
vi.mock("zustand", () => import("../../../test/zustandSnapshot"));

import { useEntityStore } from "../../../store/entityStore";
import { editResult } from "../../../store/fixture";
import type { EntityAddr } from "../../../generated/EntityAddr";
import { governmentView, leaderView, name } from "../../../test/builders";
import { hookHost } from "../../../test/hookHost";
import { mockedIpc } from "../../../test/ipc";
import { until } from "../../../test/wait";
import { useGovernment, useLeaders, useStoredResources } from "./useEntity";

const EMPIRE = 7;
const energy = (amount: number) => [{ resource: "energy", amount }];
const scientist = (level: number) => [
  leaderView({ level, posting: { kind: "planet", id: 3, name: name("NAME_Earth") } }),
];

const touch = (...touched_entities: EntityAddr[]) =>
  useEntityStore.getState().noteEdit(editResult({ touched_entities }));

beforeEach(() => {
  vi.clearAllMocks();
  useEntityStore.getState().clear();
});

describe.each([
  ["stored resources", mockedIpc.getStoredResources, () => useStoredResources(EMPIRE), energy],
  [
    "government",
    mockedIpc.getGovernment,
    () => useGovernment(EMPIRE),
    (n: number) => governmentView({ civics: [`civic_${n}`] }),
  ],
  ["leaders", mockedIpc.getLeaders, () => useLeaders(EMPIRE).value, scientist],
] as const)("an empire's %s on its page", (_, spy, hook, answer) => {
  const command = spy as unknown as typeof mockedIpc.getLeaders;
  const reads = (n: number) => answer(n) as ReturnType<typeof scientist>;

  it("are read when it opens and again after an edit, undo or redo to that empire alone", async () => {
    const host = hookHost<unknown>(hook);
    command.mockResolvedValueOnce(reads(100));
    expect(host.render()).toBeUndefined();
    await until(() => expect(host.render()).toEqual(reads(100)));

    touch({ kind: "country", id: EMPIRE + 1 });
    host.render();
    expect(command).toHaveBeenCalledTimes(1);

    for (const n of [5, 100, 5]) {
      const before = host.render();
      command.mockResolvedValueOnce(reads(n));
      touch({ kind: "country", id: EMPIRE });
      expect(host.render()).toBe(before);
      await until(() => expect(host.render()).toEqual(reads(n)));
    }
    expect(command).toHaveBeenCalledTimes(4);
  });
});

describe("an empire's government", () => {
  it("is read again when the game data changes, which says what fits it", async () => {
    const host = hookHost(() => useGovernment(EMPIRE));
    mockedIpc.getGovernment.mockResolvedValue(governmentView());
    host.render();
    await until(() => expect(host.render()).toEqual(governmentView()));

    useEntityStore.getState().staleAllGovernments();
    expect(host.render()).toEqual(governmentView());
    expect(mockedIpc.getGovernment).toHaveBeenCalledTimes(2);
  });
});

describe("an empire's leaders", () => {
  it("are read again after an edit to a planet one is posted to, whose name their row shows", async () => {
    const host = hookHost(() => useLeaders(EMPIRE).value);
    mockedIpc.getLeaders.mockResolvedValue(scientist(1));
    host.render();
    await until(() => expect(host.render()).toEqual(scientist(1)));

    touch({ kind: "planet", id: 4 });
    host.render();
    expect(mockedIpc.getLeaders).toHaveBeenCalledTimes(1);
    touch({ kind: "planet", id: 3 });
    host.render();
    expect(mockedIpc.getLeaders).toHaveBeenCalledTimes(2);
  });
});
