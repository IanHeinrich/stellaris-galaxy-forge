import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../api/ipc");
vi.mock("../api/events");

import type { Issue } from "../generated/Issue";
import type { SaveReply } from "../generated/SaveReply";
import { detail } from "../test/builders";
import { mockedIpc } from "../test/ipc";
import { until } from "../test/wait";
import { useFileSessionStore } from "./fileSessionStore";
import { confirmGameRunning } from "./fileSessionStore.saveGate";
import { OPEN_RESULT, saveResult } from "./fixture";
import { answers, asked, edit, resetSession, session, withIssues } from "./sessionFixture";

const CLOUD_PATH = "C:/Steam/userdata/1/281990/remote/save games/test/cloud.sav";
const COPY = "C:/saves/copy.sav";

function links(outcome: "links_broken" | "links_disagree"): SaveReply {
  const broken = outcome === "links_broken";
  const finding: Issue = {
    severity: broken ? "error" : "warning",
    code: broken ? "reference_broken" : "reference_mismatch",
    message: detail("starbase 35"),
    systems: [],
    note: false,
  };
  return { outcome, findings: [finding] };
}

/** What has to stand for a save to ask each question. */
const QUESTIONS: Record<string, () => void> = {
  "Steam Cloud": () => useFileSessionStore.setState({ path: CLOUD_PATH, cloud: true }),
  "Stellaris running": () => mockedIpc.stellarisPid.mockResolvedValue(4242),
  "links that disagree": () => mockedIpc.save.mockResolvedValueOnce(links("links_disagree")),
  "a broken link": () => mockedIpc.save.mockResolvedValueOnce(links("links_broken")),
};

beforeEach(async () => {
  resetSession();
  answers.saveAnyway = null;
  await session().openSave(OPEN_RESULT.path);
  await edit();
  withIssues([]);
});

/** Starts a save that stops on `question`; the save itself settles once the question is answered. */
async function stoppedOn(question: string): Promise<{ done: Promise<void>; writes: number }> {
  QUESTIONS[question]();
  const done = session().save();
  await until(() => expect(session().saveAnywayPrompt).not.toBeNull());
  return { done, writes: mockedIpc.save.mock.calls.length };
}

describe("the button Enter presses on a save's question", () => {
  it.each([
    ["Steam Cloud", "cancel"],
    ["Stellaris running", "cancel"],
    ["links that disagree", "cancel"],
    ["a broken link", "ok"],
  ])("%s: %s", async (question, focus) => {
    const { done } = await stoppedOn(question);
    expect(session().saveAnywayPrompt!.focus).toBe(focus);
    session().answerSaveAnyway(false);
    await done;
  });
});

describe("a document replaced while a save's question is up", () => {
  const REPLACED: Record<string, (path: string) => Promise<unknown>> = {
    opened: (path) => session().openSave(path),
    closed: () => session().close(),
    "read again from disk": async (path) => {
      mockedIpc.reloadDocument.mockResolvedValueOnce({ ...OPEN_RESULT, path });
      await session().noteDiskChange({ path, change: "changed", dirty: false });
      await session().answerDiskChange("reload");
    },
  };

  it.each(
    Object.keys(QUESTIONS).flatMap((question) =>
      Object.keys(REPLACED).map((how) => [question, how] as const),
    ),
  )("%s, %s: the save ends and writes nothing", async (question, how) => {
    const { done, writes } = await stoppedOn(question);
    await REPLACED[how](session().path!);

    await done;
    expect(session().saveAnywayPrompt).toBeNull();
    expect(session().checkingSave).toBe(false);
    session().answerSaveAnyway(true);
    expect(mockedIpc.save).toHaveBeenCalledTimes(writes);
    expect(mockedIpc.saveDialog).not.toHaveBeenCalled();
    expect(session().cloudAcknowledged).toBeNull();
    expect(session().gameAcknowledged).toBeNull();
  });

  it("the next save of the new document asks and writes as usual", async () => {
    const { done } = await stoppedOn("Stellaris running");
    await session().openSave(OPEN_RESULT.path);
    await done;
    withIssues([]);
    mockedIpc.save.mockResolvedValueOnce(saveResult());
    answers.saveAnyway = true;
    await session().save();
    expect(asked).toHaveLength(2);
    expect(mockedIpc.save).toHaveBeenCalledTimes(1);
  });

  it("an answer given for the old document writes nothing once a later check lands", async () => {
    let lookup!: (pid: number | null) => void;
    mockedIpc.stellarisPid.mockReturnValueOnce(new Promise((r) => (lookup = r)));
    const { done } = await stoppedOn("Steam Cloud");
    session().answerSaveAnyway(true);
    await until(() => expect(mockedIpc.stellarisPid).toHaveBeenCalledTimes(1));
    await session().openSave(OPEN_RESULT.path);
    lookup(null);
    await done;
    expect(mockedIpc.save).not.toHaveBeenCalled();
  });
});

describe("a second question while one is up", () => {
  it("is answered no, and the first still stands", async () => {
    const { done } = await stoppedOn("Stellaris running");
    const first = session().saveAnywayPrompt;
    expect(await confirmGameRunning(useFileSessionStore)).toBe(false);
    expect(session().saveAnywayPrompt).toBe(first);

    mockedIpc.save.mockResolvedValueOnce(saveResult());
    session().answerSaveAnyway(true);
    await done;
    expect(mockedIpc.save).toHaveBeenCalledTimes(1);
  });

  it("a paused Save as picked up meanwhile writes nothing", async () => {
    answers.saveIssues = null;
    withIssues([OPEN_RESULT.issues[0]]);
    const paused = session().saveAs();
    await until(() => expect(session().saveIssuesPrompt).not.toBeNull());
    session().answerSaveIssues("review");
    await paused;

    withIssues([]);
    const { done } = await stoppedOn("Stellaris running");
    mockedIpc.saveDialog.mockResolvedValue(COPY);
    await session().resumePausedSave();
    expect(mockedIpc.saveDialog).not.toHaveBeenCalled();
    expect(session().checkingSave).toBe(true);
    session().answerSaveAnyway(false);
    await done;
    expect(mockedIpc.saveAs).not.toHaveBeenCalled();
  });
});
