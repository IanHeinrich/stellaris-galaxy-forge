import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../../../api/ipc");
vi.mock("react", async () => (await import("../../../test/hookHost")).hostedReact());
vi.mock("zustand", () => import("../../../test/zustandSnapshot"));

import { useEntityStore } from "../../../store/entityStore";
import { editResult } from "../../../store/fixture";
import type { EntityAddr } from "../../../generated/EntityAddr";
import { governmentView, leaderView, name, planetPage, speciesView } from "../../../test/builders";
import { hookHost } from "../../../test/hookHost";
import { mockedIpc } from "../../../test/ipc";
import { until } from "../../../test/wait";
import {
  useEmpireSpecies,
  useGovernment,
  useLeaders,
  useMapKnowledge,
  usePlanetPage,
  useSpecies,
  useStoredResources,
} from "./useEntity";

const EMPIRE = 7;
const energy = (amount: number) => [{ resource: "energy", amount }];
const scientist = (level: number) => [
  leaderView({ level, posting: { kind: "planet", id: 3, name: name("NAME_Earth") } }),
];

const known = (bodies_surveyed: number) => ({
  systems_visited: 3,
  systems: 20,
  bodies_surveyed,
  bodies: 200,
  anomalies_waiting: 0,
});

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
  ["map knowledge", mockedIpc.getMapKnowledge, () => useMapKnowledge(EMPIRE).value, known],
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

describe("a species' pops", () => {
  it.each([
    [
      "on its own page",
      mockedIpc.getSpecies as unknown as typeof mockedIpc.getEmpireSpecies,
      () => useSpecies(5).value?.pops,
      (pops: number) => speciesView({ pops }) as never,
    ],
    [
      "on an empire's",
      mockedIpc.getEmpireSpecies,
      () => useEmpireSpecies(EMPIRE)?.[0].pops,
      (pops: number) => [{ id: 5, name: name("SPEC_Korinth"), pops, founder: true }],
    ],
  ])("%s are read when it opens and again after an edit", async (_, command, hook, answer) => {
    mockedIpc.getSpeciesFace.mockResolvedValue(null);
    const host = hookHost(hook);
    command.mockResolvedValueOnce(answer(100));
    expect(host.render()).toBeUndefined();
    await until(() => expect(host.render()).toBe(100));

    command.mockResolvedValueOnce(answer(5));
    touch({ kind: "species", id: 5 });
    expect(host.render()).toBe(100);
    await until(() => expect(host.render()).toBe(5));
    expect(command).toHaveBeenCalledTimes(2);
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

describe("an empire's map knowledge", () => {
  it("is read again after an edit to any system, whose bodies it counts", async () => {
    const host = hookHost(() => useMapKnowledge(EMPIRE).value);
    mockedIpc.getMapKnowledge.mockResolvedValue(known(1));
    host.render();
    await until(() => expect(host.render()).toEqual(known(1)));

    touch({ kind: "planet", id: 4 });
    host.render();
    expect(mockedIpc.getMapKnowledge).toHaveBeenCalledTimes(1);
    touch({ kind: "system", id: 4 });
    expect(host.render()).toEqual(known(1));
    expect(mockedIpc.getMapKnowledge).toHaveBeenCalledTimes(2);
  });

  it("of some systems never shows what was counted for others or another empire", async () => {
    let asked: [number, number[]] = [EMPIRE, [1, 2]];
    const host = hookHost(() => useMapKnowledge(...asked).value);
    mockedIpc.getMapKnowledge.mockResolvedValueOnce(known(1));
    host.render();
    await until(() => expect(host.render()).toEqual(known(1)));
    expect(mockedIpc.getMapKnowledge).toHaveBeenLastCalledWith(EMPIRE, [1, 2]);

    let n = 1;
    for (const next of [
      [EMPIRE, [3]],
      [EMPIRE + 1, [3]],
      [EMPIRE, [1, 2]],
    ] as [number, number[]][]) {
      asked = next;
      n += 1;
      mockedIpc.getMapKnowledge.mockResolvedValueOnce(known(n));
      expect(host.render()).toBeUndefined();
      await until(() => expect(host.render()).toEqual(known(n)));
      expect(mockedIpc.getMapKnowledge).toHaveBeenLastCalledWith(...next);
    }
  });

  it("of some systems goes with an edit that gives their ids to others", async () => {
    const asked = [6];
    const host = hookHost(() => useMapKnowledge(EMPIRE, asked).value);
    mockedIpc.getMapKnowledge.mockResolvedValueOnce(known(1));
    host.render();
    await until(() => expect(host.render()).toEqual(known(1)));

    mockedIpc.getMapKnowledge.mockResolvedValueOnce(known(2));
    const renumbered: [number, number | null][] = [
      [6, null],
      [7, 6],
    ];
    const delta = { systems: [], removed: [7], renumbered };
    useEntityStore.getState().noteEdit(editResult({ delta }));
    expect(host.render()).toBeUndefined();
    await until(() => expect(host.render()).toEqual(known(2)));
  });

  it("of some systems drops the answer for a selection already left", async () => {
    let asked = [1];
    const host = hookHost(() => useMapKnowledge(EMPIRE, asked).value);
    let answer: (read: ReturnType<typeof known>) => void = () => undefined;
    mockedIpc.getMapKnowledge.mockReturnValueOnce(new Promise((resolve) => (answer = resolve)));
    host.render();
    asked = [2];
    mockedIpc.getMapKnowledge.mockResolvedValueOnce(known(2));
    host.render();
    await until(() => expect(host.render()).toEqual(known(2)));
    answer(known(1));
    await Promise.resolve();
    expect(host.render()).toEqual(known(2));
    expect(useEntityStore.getState().knowledge.size).toBe(1);
  });
});

describe("a planet's page", () => {
  it("is read again after a survey that names only the empire, its undo and its redo", async () => {
    const page = (surveyors: number[]) => planetPage({ id: 3, surveyors });
    const host = hookHost(() => usePlanetPage(3).value?.surveyors);
    mockedIpc.getPlanetPage.mockResolvedValueOnce(page([1]));
    host.render();
    await until(() => expect(host.render()).toEqual([1]));

    for (const surveyors of [[1, EMPIRE], [1], [1, EMPIRE]]) {
      mockedIpc.getPlanetPage.mockResolvedValueOnce(page(surveyors));
      touch({ kind: "country", id: EMPIRE });
      host.render();
      await until(() => expect(host.render()).toEqual(surveyors));
    }
    expect(mockedIpc.getPlanetPage).toHaveBeenCalledTimes(4);
  });
});
