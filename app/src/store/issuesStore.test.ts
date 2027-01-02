import { beforeEach, describe, expect, it, vi } from "vitest";
import type { Issue } from "../generated/Issue";
import { applyOp } from "./editor/editorEdits";
import { OPEN_RESULT, appIssue, editResult } from "./fixture";

import { mockedIpc } from "../test/ipc";
import { bindStores } from "./bindStores";
import { useFileSessionStore } from "./fileSessionStore";
import { filteredIssues, newIssues, useIssuesStore } from "./issuesStore";
import { armSession, resetStores } from "./storeFixture";
import { damagedPart, detail } from "../test/builders";
import { until } from "../test/wait";

const AT_LOAD = OPEN_RESULT.issues[0];
const NOTES: Issue[] = [
  appIssue({
    severity: "warning",
    code: "export_dropped",
    message: detail("6 wormhole pairs were not carried into the scenario"),
    systems: [],
    note: true,
  }),
  appIssue({
    severity: "warning",
    code: "home_initializer",
    message: detail(
      "system 2 is an empire seat on shattered_ring_start, not a generic home initializer",
    ),
    systems: [2],
    note: true,
  }),
];
const SPLIT: Issue = appIssue({
  severity: "error",
  code: "disconnected",
  message: detail("galaxy has 3 components, 2 at load; newly separated: 2"),
  systems: [2],
});

const OVERLAP: Issue = appIssue({
  severity: "warning",
  code: "bodies_overlap",
  message: detail(
    "Planets #587 and #588 of system #1 stand in the same place, orbit 96.78 at 289.8°",
  ),
  systems: [1],
});

async function open(path = OPEN_RESULT.path): Promise<void> {
  await useFileSessionStore.getState().openSave(path);
}

bindStores();

beforeEach(() => {
  resetStores();
  armSession();
  mockedIpc.getScenarioBypasses.mockResolvedValue(null);
  mockedIpc.getNames.mockResolvedValue({});
  mockedIpc.resolveNames.mockResolvedValue([]);
});

describe("issuesStore", () => {
  it("takes the issues an open reports as the baseline and counts nothing as new", async () => {
    await open();
    const { baseline } = useIssuesStore.getState();
    expect(baseline.size).toBe(1);
    expect(newIssues(useIssuesStore.getState().issues, baseline)).toEqual([]);
  });

  it("counts only the issues an edit adds, keeping the baseline out of the badge", async () => {
    await open();
    mockedIpc.applyOp.mockResolvedValue(editResult({ issues: [AT_LOAD, SPLIT] }));
    await applyOp({ type: "RemoveLane", a: 1, b: 2 });

    const { baseline } = useIssuesStore.getState();
    const issues = useIssuesStore.getState().issues;
    expect(newIssues(issues, baseline)).toEqual([SPLIT]);
    expect(filteredIssues(issues, baseline, "baseline", null)).toEqual([AT_LOAD]);
    expect(filteredIssues(issues, baseline, "all", null)).toEqual([AT_LOAD, SPLIT]);
    expect(filteredIssues(issues, baseline, "all", "disconnected")).toEqual([SPLIT]);
  });

  it("keeps a baseline issue out of the count when it goes away and comes back", async () => {
    await open();
    mockedIpc.applyOp.mockResolvedValue(editResult({ issues: [] }));
    await applyOp({ type: "RemoveLane", a: 1, b: 2 });
    expect(useIssuesStore.getState().baseline.size).toBe(1);

    mockedIpc.applyOp.mockResolvedValue(editResult({ issues: [AT_LOAD] }));
    await applyOp({ type: "RemoveLane", a: 0, b: 1 });
    const { baseline } = useIssuesStore.getState();
    expect(newIssues(useIssuesStore.getState().issues, baseline)).toEqual([]);
  });

  it("takes what the details show at open into the baseline, and an edit's later overlap as new", async () => {
    mockedIpc.warmDetails.mockResolvedValueOnce([AT_LOAD, OVERLAP]);
    await open();
    await until(() => expect(useIssuesStore.getState().issues).toContainEqual(OVERLAP));
    expect(newIssues(useIssuesStore.getState().issues, useIssuesStore.getState().baseline)).toEqual(
      [],
    );

    const moved = { ...OVERLAP, systems: [2] };
    mockedIpc.applyOp.mockResolvedValue(
      editResult({ issues: [AT_LOAD, OVERLAP, moved], details_stale: [2] }),
    );
    await applyOp({ type: "RemoveLane", a: 1, b: 2 });
    await until(() => expect(useIssuesStore.getState().issues).toContainEqual(moved));
    const { issues, baseline } = useIssuesStore.getState();
    expect(newIssues(issues, baseline)).toEqual([moved]);
  });

  it("lists each part that can't be read, though none names a system", async () => {
    const unread = [
      damagedPart("country 3", "Empire #3"),
      damagedPart("bypasses 10", "Wormhole or gateway #10"),
    ];
    mockedIpc.warmDetails.mockResolvedValue(unread);
    await open();
    await until(() => expect(useIssuesStore.getState().issues).toEqual([...unread, AT_LOAD]));
    const { issues, baseline } = useIssuesStore.getState();
    expect(baseline.size).toBe(3);
    expect(newIssues(issues, baseline)).toEqual([]);
  });

  it("takes damage an edit comes upon as what the save arrived with", async () => {
    const army = damagedPart("army 0", "Army #0");
    await open();
    mockedIpc.applyOp.mockResolvedValue(editResult({ issues: [army, AT_LOAD, SPLIT] }));
    await applyOp({ type: "RemoveLane", a: 1, b: 2 });

    const { issues, baseline } = useIssuesStore.getState();
    expect(newIssues(issues, baseline)).toEqual([SPLIT]);
    expect(filteredIssues(issues, baseline, "baseline", null)).toEqual([army, AT_LOAD]);
  });

  it("clears the baseline and the filters when the save closes", async () => {
    await open();
    useIssuesStore.getState().setFilter("all");
    useIssuesStore.getState().setCode("system_isolated");
    await useFileSessionStore.getState().close();

    const state = useIssuesStore.getState();
    expect(state.baseline.size).toBe(0);
    expect(state.filter).toBe("new");
    expect(state.code).toBeNull();
  });

  it("keeps the notes a document opened with out of the baseline and in the count", async () => {
    mockedIpc.openDocument.mockResolvedValue({ ...OPEN_RESULT, issues: [AT_LOAD, ...NOTES] });
    await open();

    const { baseline, notes } = useIssuesStore.getState();
    expect(baseline.size).toBe(1);
    expect(notes).toEqual(NOTES);
    expect(newIssues(useIssuesStore.getState().issues, baseline)).toEqual(NOTES);
  });

  it("carries the notes through an edit's fresh issue list", async () => {
    mockedIpc.openDocument.mockResolvedValue({ ...OPEN_RESULT, issues: [AT_LOAD, ...NOTES] });
    await open();
    mockedIpc.applyOp.mockResolvedValue(editResult({ issues: [AT_LOAD, SPLIT] }));
    await applyOp({ type: "RemoveLane", a: 1, b: 2 });

    const { baseline } = useIssuesStore.getState();
    const issues = useIssuesStore.getState().issues;
    expect(issues).toEqual([AT_LOAD, SPLIT, ...NOTES]);
    expect(newIssues(issues, baseline)).toEqual([SPLIT, ...NOTES]);
    expect(filteredIssues(issues, baseline, "baseline", null)).toEqual([AT_LOAD]);
  });

  it("drops the notes when the document closes", async () => {
    mockedIpc.openDocument.mockResolvedValue({ ...OPEN_RESULT, issues: [AT_LOAD, ...NOTES] });
    await open();
    await useFileSessionStore.getState().close();
    expect(useIssuesStore.getState().notes).toEqual([]);

    mockedIpc.openDocument.mockResolvedValue(OPEN_RESULT);
    await open();
    mockedIpc.applyOp.mockResolvedValue(editResult({ issues: [] }));
    await applyOp({ type: "RemoveLane", a: 1, b: 2 });
    expect(useIssuesStore.getState().issues).toEqual([]);
  });

  it("flashes the list for a save that stopped, and settles on its own", async () => {
    vi.useFakeTimers();
    try {
      await open();
      useIssuesStore.getState().flash();
      expect(useIssuesStore.getState().attention).toBe(true);
      vi.advanceTimersByTime(1200);
      expect(useIssuesStore.getState().attention).toBe(false);
    } finally {
      vi.useRealTimers();
    }
  });

  it("settles the flash when the list is touched, and when the document closes", async () => {
    vi.useFakeTimers();
    try {
      await open();
      useIssuesStore.getState().flash();
      useIssuesStore.getState().settle();
      expect(useIssuesStore.getState().attention).toBe(false);

      useIssuesStore.getState().flash();
      useIssuesStore.getState().clear();
      expect(useIssuesStore.getState().attention).toBe(false);
      vi.advanceTimersByTime(1200);
      expect(useIssuesStore.getState().attention).toBe(false);
    } finally {
      vi.useRealTimers();
    }
  });

  it("takes a fresh baseline when another save opens", async () => {
    await open();
    mockedIpc.openDocument.mockResolvedValue({ ...OPEN_RESULT, issues: [AT_LOAD, SPLIT] });
    await open("C:/saves/other.sav");

    const { baseline } = useIssuesStore.getState();
    expect(baseline.size).toBe(2);
    expect(newIssues(useIssuesStore.getState().issues, baseline)).toEqual([]);
  });
});
