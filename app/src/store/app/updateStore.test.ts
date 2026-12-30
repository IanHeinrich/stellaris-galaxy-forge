import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { stubPrefs } from "../../test/prefs";
import type { UpdateCheck } from "../../generated/UpdateCheck";
import type { UpdateProgress } from "../../generated/UpdateProgress";
import type { UpdateView } from "../../generated/UpdateView";

import { onKnownProblemsChanged, onUpdateProgress } from "../../api/events";
import * as ipc from "../../api/ipc";
import { applyOp } from "../editor/editorEdits";
import { useFileSessionStore } from "../fileSessionStore";
import { opCheckKey, useOpCheckStore } from "./opCheckStore";
import { PREF_KEYS } from "./prefKeys";
import { readPref } from "./prefs";
import { updateReady, useUpdateStore } from "./updateStore";
import { later, until } from "../../test/wait";
import { detail } from "../../test/builders";
import { goOn, questions } from "../../test/questions";

const mocked = {
  checkForUpdate: vi.mocked(ipc.checkForUpdate),
  downloadUpdate: vi.mocked(ipc.downloadUpdate),
  installUpdate: vi.mocked(ipc.installUpdate),
  appVersion: vi.mocked(ipc.appVersion),
  openUrl: vi.mocked(ipc.openUrl),
  allowKnownProblems: vi.mocked(ipc.allowKnownProblems),
  checkOp: vi.mocked(ipc.checkOp),
  onKnownProblemsChanged: vi.mocked(onKnownProblemsChanged),
  onUpdateProgress: vi.mocked(onUpdateProgress),
};

const RELEASES = "https://github.com/IanHeinrich/stellaris-galaxy-forge/releases/latest";
const ANSWERED = "https://github.com/IanHeinrich/stellaris-galaxy-forge/releases/tag/v0.6.0";

const UPDATE: UpdateView = {
  version: "0.6.0",
  notes: "Lanes keep their length\nNebulae move with their systems",
  date: "2026-09-19T09:30:00Z",
  install: "app",
};

const OFFERED: UpdateCheck = { current: "0.5.1", update: UPDATE, releases_url: ANSWERED };
const NONE: UpdateCheck = { current: "0.5.1", update: null, releases_url: RELEASES };

const update = () => useUpdateStore.getState();
const badge = () => updateReady(useUpdateStore.getState());

const stored = new Map<string, string>();

let progressHandler: ((p: UpdateProgress) => void) | null = null;
let unlisten: ReturnType<typeof vi.fn<() => void>>;

beforeEach(() => {
  vi.clearAllMocks();
  stubPrefs(stored);
  progressHandler = null;
  unlisten = vi.fn<() => void>();
  mocked.onUpdateProgress.mockImplementation(async (h) => {
    progressHandler = h;
    return unlisten;
  });
  questions.mockImplementation(goOn);
  useUpdateStore.setState({ ...useUpdateStore.getInitialState() });
  useFileSessionStore.setState({ ...useFileSessionStore.getInitialState() });
});

afterEach(() => {
  vi.unstubAllGlobals();
  vi.unstubAllEnvs();
});

describe("a check nobody asked for", () => {
  it("says the running copy is current, with no dialog and no badge", async () => {
    mocked.checkForUpdate.mockResolvedValue(NONE);

    await update().check(false);

    expect(update().status).toBe("current");
    expect(update().version).toBe("0.5.1");
    expect(update().dialog).toBe(false);
    expect(badge()).toBe(false);
  });

  it("lights the badge for an update it finds, and opens the dialog the first time", async () => {
    mocked.checkForUpdate.mockResolvedValue(OFFERED);

    await update().check(false);

    expect(update().status).toBe("available");
    expect(update().update).toEqual(UPDATE);
    expect(update().releasesUrl).toBe(ANSWERED);
    expect(update().dialog).toBe(true);
    expect(badge()).toBe(true);
    expect(update().noticed).toBe("0.6.0");
    expect(stored.get(PREF_KEYS.noticedUpdate)).toBe('"0.6.0"');
  });

  it("leaves the same version to the badge on a later launch", async () => {
    mocked.checkForUpdate.mockResolvedValue(OFFERED);
    useUpdateStore.setState({ noticed: "0.6.0" });

    await update().check(false);

    expect(update().dialog).toBe(false);
    expect(badge()).toBe(true);
  });

  it("opens itself again once a newer version comes along", async () => {
    mocked.checkForUpdate.mockResolvedValue({
      ...OFFERED,
      update: { ...UPDATE, version: "0.6.1" },
    });
    useUpdateStore.setState({ noticed: "0.6.0" });

    await update().check(false);

    expect(update().dialog).toBe(true);
    expect(update().noticed).toBe("0.6.1");
  });

  it("fails silently: offline is normal, so nothing opens", async () => {
    mocked.checkForUpdate.mockRejectedValueOnce({
      kind: "io",
      message: detail("no route to host"),
    });

    await update().check(false);

    expect(update().status).toBe("failed");
    expect(update().error).toBe("no route to host");
    expect(update().dialog).toBe(false);
    expect(badge()).toBe(false);
  });
});

describe("a version the user skipped", () => {
  it("keeps the badge dark and the dialog shut, and a later version lights it again", async () => {
    mocked.checkForUpdate.mockResolvedValue(OFFERED);
    useUpdateStore.setState({ skipped: "0.6.0" });

    await update().check(false);
    expect(badge()).toBe(false);
    expect(update().dialog).toBe(false);

    mocked.checkForUpdate.mockResolvedValue({
      ...OFFERED,
      update: { ...UPDATE, version: "0.6.1" },
    });
    await update().check(false);
    expect(badge()).toBe(true);
  });

  it("is remembered across launches, and closes the dialog as it goes", async () => {
    mocked.checkForUpdate.mockResolvedValue(OFFERED);
    await update().check(true);

    update().skip();

    expect(
      readPref<string>(PREF_KEYS.skippedUpdate, "", (v): v is string => typeof v === "string"),
    ).toBe("0.6.0");
    expect(update().dialog).toBe(false);
    expect(badge()).toBe(false);
  });
});

describe("a check the user asked for", () => {
  it("opens the dialog even when there is nothing to report", async () => {
    mocked.checkForUpdate.mockResolvedValue(NONE);

    await update().check(true);

    expect(update().status).toBe("current");
    expect(update().dialog).toBe(true);
  });

  it("opens the dialog on a failure, carrying the message the backend gave", async () => {
    mocked.checkForUpdate.mockRejectedValueOnce({ kind: "io", message: detail("endpoint 403") });

    await update().check(true);

    expect(update().status).toBe("failed");
    expect(update().error).toBe("endpoint 403");
    expect(update().dialog).toBe(true);
  });
});

describe("installing", () => {
  const session = useFileSessionStore;

  /** Starts an install whose download runs until the answer it returns is called. */
  async function downloading() {
    let land: () => void = () => undefined;
    mocked.downloadUpdate.mockReturnValueOnce(new Promise<void>((resolve) => (land = resolve)));
    const installing = update().install();
    await until(() => expect(mocked.downloadUpdate).toHaveBeenCalled());
    return { installing, land: () => land() };
  }

  /** Holds the next question open until the answer it returns is called. */
  function asked() {
    const { promise, land } = later<string | null>();
    questions.mockReturnValueOnce(promise);
    return land;
  }

  beforeEach(async () => {
    mocked.checkForUpdate.mockResolvedValue(OFFERED);
    mocked.downloadUpdate.mockResolvedValue();
    mocked.installUpdate.mockResolvedValue();
    await update().check(false);
  });

  it("asks about edits made while the update downloaded, and a no keeps them", async () => {
    const { installing, land } = await downloading();
    expect(questions).not.toHaveBeenCalled();
    session.setState({ dirty: true });
    questions.mockReturnValueOnce(null);

    land();
    await installing;

    expect(questions).toHaveBeenCalledTimes(1);
    expect(mocked.installUpdate).not.toHaveBeenCalled();
    expect(session.getState().dirty).toBe(true);
    expect(update()).toMatchObject({ status: "available", dialog: true, error: null });

    await update().install();
    expect(questions).toHaveBeenCalledTimes(2);
    expect(mocked.installUpdate).toHaveBeenCalledTimes(1);
  });

  it("installs a clean session without a question, once the download is done", async () => {
    const { installing, land } = await downloading();
    expect(update().status).toBe("downloading");
    expect(mocked.installUpdate).not.toHaveBeenCalled();

    progressHandler!({ downloaded: 512, total: 2048, done: false });
    expect(update().progress).toEqual({ downloaded: 512, total: 2048, done: false });

    land();
    await installing;

    expect(questions).not.toHaveBeenCalled();
    expect(mocked.installUpdate).toHaveBeenCalledTimes(1);
    expect(unlisten).toHaveBeenCalledTimes(1);
  });

  it("opens the closed dialog again for the question, and holds it open from there", async () => {
    const { installing, land } = await downloading();
    update().dismissDialog();
    expect(update().dialog).toBe(false);
    session.setState({ dirty: true });
    const answer = asked();

    land();
    await until(() => expect(questions).toHaveBeenCalled());
    expect(update()).toMatchObject({ status: "installing", dialog: true });
    update().dismissDialog();
    update().skip();
    expect(update()).toMatchObject({ dialog: true, skipped: "" });

    answer("discard");
    await installing;
    expect(mocked.installUpdate).toHaveBeenCalledTimes(1);
    update().dismissDialog();
    expect(update().dialog).toBe(true);
  });

  it("waits for a save in flight, and asks nothing once it has landed", async () => {
    session.setState({ dirty: true, saving: true });

    const installing = update().install();
    await until(() => expect(update().status).toBe("installing"));
    await new Promise((resolve) => setTimeout(resolve));
    expect(questions).not.toHaveBeenCalled();
    expect(mocked.installUpdate).not.toHaveBeenCalled();

    session.setState({ dirty: false, saving: false });
    await installing;
    expect(questions).not.toHaveBeenCalled();
    expect(mocked.installUpdate).toHaveBeenCalledTimes(1);
  });

  it("waits for a save that started while the question was up", async () => {
    session.setState({ dirty: true });
    const answer = asked();
    const installing = update().install();
    await until(() => expect(questions).toHaveBeenCalled());

    session.setState({ saving: true });
    answer("discard");
    await new Promise((resolve) => setTimeout(resolve));
    expect(mocked.installUpdate).not.toHaveBeenCalled();

    session.setState({ dirty: false, saving: false });
    await installing;
    expect(mocked.installUpdate).toHaveBeenCalledTimes(1);
  });

  it("asks about an edit that was still on its way when the download ended", async () => {
    let applied: () => void = () => undefined;
    void applyOp(async () => {
      await new Promise<void>((resolve) => (applied = resolve));
      session.setState({ dirty: true });
      return null;
    });
    questions.mockReturnValueOnce(null);

    const installing = update().install();
    await until(() => expect(update().status).toBe("installing"));
    applied();
    await installing;

    expect(questions).toHaveBeenCalledTimes(1);
    expect(mocked.installUpdate).not.toHaveBeenCalled();
  });

  it("leaves why a save failed to the window that said it, and comes back without it", async () => {
    session.setState({
      dirty: true,
      save: async () => session.setState({ saveError: "disk full" }),
    });
    questions.mockReturnValueOnce("save").mockReturnValueOnce("ok");
    await update().install();
    expect(questions).toHaveBeenCalledTimes(2);
    expect(questions).toHaveBeenLastCalledWith(expect.objectContaining({ text: ["disk full"] }));
    expect(update()).toMatchObject({ status: "available", dialog: true, error: null });
  });

  it("asks about a field's text that lands as the dialog takes the focus", async () => {
    // The dialog mounts in a microtask of its own, and the field it takes the focus from commits.
    const unsubscribe = useUpdateStore.subscribe((s) => {
      if (s.status !== "installing") return;
      unsubscribe();
      queueMicrotask(
        () =>
          void applyOp(async () => {
            await new Promise((resolve) => setTimeout(resolve));
            session.setState({ dirty: true });
            return null;
          }),
      );
    });
    questions.mockReturnValueOnce(null);

    await update().install();

    expect(questions).toHaveBeenCalledTimes(1);
    expect(mocked.installUpdate).not.toHaveBeenCalled();
  });

  describe("a save waiting on its issues, which the dialog would cover", () => {
    const paused = () => ({ count: 1, keys: [], resume: async () => undefined });
    beforeEach(() => session.setState({ dirty: true, pausedSave: paused() }));

    it.each([null, "save"])(
      "keeps the dialog over one from before, answering %s",
      async (answer) => {
        questions.mockReturnValueOnce(answer);
        await update().install();
        expect(update()).toMatchObject({ status: "available", dialog: true });
      },
    );

    it("closes the dialog for one the save chosen here leaves", async () => {
      questions.mockReturnValueOnce("save");
      const save = async () => session.setState({ pausedSave: paused() });
      session.setState({ save });
      await update().install();
      expect(update()).toMatchObject({ status: "available", dialog: false });
      expect(mocked.installUpdate).not.toHaveBeenCalled();
    });
  });

  it.each(["downloadUpdate", "installUpdate"] as const)(
    "keeps the update when %s fails, with the reason over the buttons that retry it",
    async (step) => {
      mocked[step].mockRejectedValueOnce({ kind: "io", message: detail("it broke") });

      await update().install();

      expect(update()).toMatchObject({
        status: "available",
        update: UPDATE,
        error: "it broke",
        dialog: true,
      });
      expect(unlisten).toHaveBeenCalledTimes(1);

      mocked.installUpdate.mockClear();
      await update().install();
      expect(mocked.installUpdate).toHaveBeenCalledTimes(1);
      expect(update().error).toBeNull();
    },
  );

  it("ignores a second click, and a check brings the dialog back instead of asking", async () => {
    const { installing, land } = await downloading();
    update().dismissDialog();
    await update().install();
    await update().check(true);

    expect(mocked.downloadUpdate).toHaveBeenCalledTimes(1);
    expect(mocked.checkForUpdate).toHaveBeenCalledTimes(1);
    expect(update()).toMatchObject({ status: "downloading", dialog: true });

    land();
    await installing;
    expect(mocked.installUpdate).toHaveBeenCalledTimes(1);
  });
});

describe("the releases page", () => {
  it("opens the URL the app ships with before any check has run", async () => {
    mocked.openUrl.mockResolvedValueOnce();

    await update().openReleases();

    expect(mocked.openUrl).toHaveBeenCalledWith(RELEASES);
  });

  it("opens the URL the check answered with", async () => {
    mocked.checkForUpdate.mockResolvedValue(OFFERED);
    mocked.openUrl.mockResolvedValueOnce();
    await update().check(false);

    await update().openReleases();

    expect(mocked.openUrl).toHaveBeenCalledWith(ANSWERED);
  });
});

describe("the check at start", () => {
  it("checks for no update in a dev build, which has no bundle to replace", async () => {
    vi.stubEnv("DEV", true);

    await update().start();

    expect(mocked.appVersion).not.toHaveBeenCalled();
    expect(mocked.checkForUpdate).not.toHaveBeenCalled();
  });

  it("reads the running version but asks nothing when the preference is off", async () => {
    vi.stubEnv("DEV", false);
    mocked.appVersion.mockResolvedValueOnce("0.5.1");
    useUpdateStore.setState({ checkAtStart: false });

    await update().start();

    expect(update().version).toBe("0.5.1");
    expect(mocked.checkForUpdate).not.toHaveBeenCalled();
  });

  it("checks once when the preference is on", async () => {
    vi.stubEnv("DEV", false);
    mocked.appVersion.mockResolvedValueOnce("0.5.1");
    mocked.checkForUpdate.mockResolvedValue(OFFERED);

    await update().start();

    expect(mocked.checkForUpdate).toHaveBeenCalledTimes(1);
    expect(badge()).toBe(true);
  });

  it("carries on with an unknown version when the package will not say", async () => {
    vi.stubEnv("DEV", false);
    mocked.appVersion.mockRejectedValueOnce(new Error("no package info"));
    mocked.checkForUpdate.mockResolvedValue(NONE);

    await update().start();

    expect(update().version).toBe("0.5.1");
    expect(mocked.checkForUpdate).toHaveBeenCalledTimes(1);
  });

  it.each([true, false])("tells the shell the setting is %s, dev build or not", async (on) => {
    for (const dev of [true, false]) {
      vi.stubEnv("DEV", dev);
      mocked.allowKnownProblems.mockClear();
      mocked.allowKnownProblems.mockResolvedValueOnce();
      useUpdateStore.setState({ checkAtStart: on });

      await update().start();

      await until(() => expect(mocked.allowKnownProblems.mock.calls).toEqual([[on]]));
    }
  });

  it("tells the shell each change of the setting", () => {
    update().setCheckAtStart(false);
    update().setCheckAtStart(true);

    expect(mocked.allowKnownProblems.mock.calls).toEqual([[false], [true]]);
  });

  it("clears what the core said of an op when the known problems change", async () => {
    vi.stubEnv("DEV", true);
    mocked.checkOp.mockResolvedValue(null);
    const op = { type: "DeleteBody", body: 99 } as const;
    await update().start();
    await until(() => expect(mocked.onKnownProblemsChanged).toHaveBeenCalled());
    useOpCheckStore.getState().ask(op, 140, 0);
    const held = () => useOpCheckStore.getState().answers.has(opCheckKey(op, 140));
    await until(() => expect(held()).toBe(true));

    mocked.onKnownProblemsChanged.mock.calls[0][0]();

    expect(held()).toBe(false);
  });

  it("reads the known problems again on a change, only while a document is open", async () => {
    vi.stubEnv("DEV", true);
    const read = vi.mocked(ipc.knownProblems);
    read.mockResolvedValue({ problems: [], unchecked_game: null });
    await update().start();
    await until(() => expect(mocked.onKnownProblemsChanged).toHaveBeenCalled());
    const changed = mocked.onKnownProblemsChanged.mock.calls[0][0];

    changed();
    expect(read).not.toHaveBeenCalled();

    useFileSessionStore.setState({ status: "ready" });
    changed();
    expect(read).toHaveBeenCalledTimes(1);
  });

  it("remembers the preference the menu sets", () => {
    update().setCheckAtStart(false);

    expect(update().checkAtStart).toBe(false);
    expect(stored.get(PREF_KEYS.checkAtStart)).toBe("false");
  });
});
