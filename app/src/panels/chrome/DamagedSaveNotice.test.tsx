import { renderToStaticMarkup } from "react-dom/server";
import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("zustand", () => import("../../test/zustandSnapshot"));

import { DamagedSaveNotice } from "./DamagedSaveNotice";
import { UnfamiliarSaveNotice } from "./UnfamiliarSaveNotice";
import type { Issue } from "../../generated/Issue";
import { filteredIssues, useIssuesStore } from "../../store/issuesStore";
import { useLayoutStore } from "../../store/app/layoutStore";
import { useUnfamiliarSaveStore } from "../../store/file/unfamiliarSaveStore";
import { appIssue, damagedPart } from "../../test/builders";
import { buttonIn, shown } from "../../test/elements";
import { mockedIpc } from "../../test/ipc";
import { until } from "../../test/wait";
import { applyOp } from "../../store/editor/editorEdits";
import { OPEN_RESULT, editResult } from "../../store/fixture";
import { resetSession, session } from "../../store/sessionFixture";

const BARS = (
  <>
    <DamagedSaveNotice />
    <UnfamiliarSaveNotice />
  </>
);
const bars = () => shown(renderToStaticMarkup(BARS));

const DAMAGED = damagedPart("country 0", "Red Giant Empire #0");
const TEXT = "Part of this save is damaged and left out of the map and pages. View issues Dismiss";

/** What the shell's word that it found more damage runs, as `bindStores` subscribed it. */
const damageFound = () => heard?.();
const heard = mockedIpc.onDamageFound?.mock.calls[0]?.[0];

beforeEach(resetSession);

const opening = (issues = [appIssue({ systems: [2] }), DAMAGED]) => {
  mockedIpc.openDocument.mockResolvedValue({ ...OPEN_RESULT, issues });
  return session().openSave(OPEN_RESULT.path);
};

describe("the notice for a save with a damaged part", () => {
  it("shows until it is dismissed or another file opens, and View issues lists the part", async () => {
    await opening();
    expect(bars()).toBe(TEXT);

    buttonIn(BARS, "View issues")!.props.onClick();
    expect(useLayoutStore.getState().tab).toBe("issues");
    const { issues, baseline, filter, code } = useIssuesStore.getState();
    expect(filteredIssues(issues, baseline, filter, code)).toEqual([DAMAGED]);

    buttonIn(BARS, "Dismiss")!.props.onClick();
    expect(bars()).toBe("");
    await opening();
    expect(bars()).toBe(TEXT);
    await opening([]);
    expect(bars()).toBe("");
  });

  it("shows when only the details find the part", async () => {
    mockedIpc.warmDetails.mockResolvedValue([DAMAGED]);
    await opening([]);
    await until(() => expect(bars()).toBe(TEXT));
  });

  it("shows once a refused edit has found the part, which no edit caused", async () => {
    await opening([]);
    expect(bars()).toBe("");
    mockedIpc.getIssues.mockResolvedValue([DAMAGED]);
    damageFound();
    await until(() => expect(bars()).toBe(TEXT));
    const { issues, baseline } = useIssuesStore.getState();
    expect(filteredIssues(issues, baseline, "new", null)).toEqual([]);
  });

  it("comes back for a part that wasn't listed when it was dismissed, and for no other", async () => {
    await opening();
    buttonIn(BARS, "Dismiss")!.props.onClick();
    const reread = async (issues: Issue[]) => {
      mockedIpc.getIssues.mockResolvedValue(issues);
      damageFound();
      await until(() => expect(useIssuesStore.getState().issues).toEqual(issues));
    };
    // The same part under another name, as game data gives it.
    await reread([damagedPart("country 0", "Empire #0")]);
    expect(bars()).toBe("");

    const army = damagedPart("army 0", "Army #0");
    await reread([DAMAGED, army]);
    expect(bars()).toBe(TEXT);
    buttonIn(BARS, "Dismiss")!.props.onClick();
    expect(bars()).toBe("");
    await reread([army]);
    await reread([DAMAGED, army]);
    expect(bars()).toBe("");
  });

  it("stays away when a damaged nebula gets another place in the save", async () => {
    await opening([damagedPart("nebula 3", "Yothmore Shroud")]);
    buttonIn(BARS, "Dismiss")!.props.onClick();
    const nebulae = async (...issues: Issue[]) => {
      mockedIpc.applyOp.mockResolvedValueOnce(editResult({ issues }));
      await applyOp({ type: "RemoveNebula", index: 0 });
      expect(useIssuesStore.getState().issues).toEqual(issues);
    };
    await nebulae(damagedPart("nebula 2", "Yothmore Shroud"));
    expect(bars()).toBe("");
    await nebulae(damagedPart("nebula 1", "Yothmore Shroud"), damagedPart("army 0", "Army #0"));
    expect(bars()).toBe(TEXT);
  });

  it("stands before the notice for a save the editor doesn't recognise", async () => {
    mockedIpc.saveIsUnfamiliar.mockResolvedValue(true);
    await opening();
    await until(() => expect(useUnfamiliarSaveStore.getState().shown).toBe(true));
    expect(bars()).toBe(TEXT);
    buttonIn(BARS, "Dismiss")!.props.onClick();
    expect(bars()).toContain("Galaxy Forge doesn't recognise parts of this save.");
  });
});
