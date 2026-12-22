import { vi } from "vitest";

import type { Issue } from "../generated/Issue";
import type { PaintModView } from "../generated/PaintModView";
import type { Progress } from "../generated/Progress";
import { t } from "../lib/i18n";
import type { AppIssue, NoteCode } from "../lib/issues";
import { stubPrefs } from "../test/prefs";
import { bindStores } from "./bindStores";
import { useEditorStore } from "./editorStore";
import {
  useFileSessionStore,
  type SaveAnywayPrompt,
  type SaveIssuesAnswer,
} from "./fileSessionStore";
import { useIssuesStore } from "./issuesStore";
import { usePaintModStore } from "./paintModStore";
import { editResult } from "./fixture";
import { armSession, resetStores } from "./storeFixture";
import { mockedIpc } from "../test/ipc";

export const session = () => useFileSessionStore.getState();

/** The progress listener an open or a write registered, and what it hands back to stop it. */
export const listen = {
  progress: null as ((p: Progress) => void) | null,
  unlisten: vi.fn<() => void>(),
};

/**
 * What the save-time dialogs are told, for every test but the ones that answer them
 * themselves; those set the dialog's answer to null.
 */
export const answers = {
  saveIssues: "save" as SaveIssuesAnswer | null,
  saveAnyway: true as boolean | null,
};

/** Every question a save or a restore asked, in order, answered or not. */
export const asked: SaveAnywayPrompt[] = [];

/** `prompt` as its dialog words it. */
export const wording = ({ title, question, more = [], args, ok }: SaveAnywayPrompt) => ({
  title: t(title, args),
  question: [question, ...more].map((key) => t(key, args)).join("\n\n"),
  ok: t(ok),
});

export const stored = new Map<string, string>();

useFileSessionStore.subscribe((state) => {
  if (answers.saveIssues !== null && state.saveIssuesPrompt !== null) {
    session().answerSaveIssues(answers.saveIssues);
  }
});

useFileSessionStore.subscribe((state, previous) => {
  const prompt = state.saveAnywayPrompt;
  if (prompt === null || prompt === previous.saveAnywayPrompt) return;
  asked.push(prompt);
  if (answers.saveAnyway !== null) session().answerSaveAnyway(answers.saveAnyway);
});

/** Every scenario file these tests open is taken as its bytes say, whatever the prompt asks. */
useFileSessionStore.subscribe((state) => {
  if (state.scenarioPrompt !== null) session().answerScenarioPrompt("plain");
});

bindStores();

/** One applied edit, so the session is dirty. */
export async function edit(): Promise<void> {
  mockedIpc.applyOp.mockResolvedValueOnce(editResult());
  await useEditorStore.getState().applyOp({ type: "MoveSystem", system: 0, x: 1, y: 1 });
}

/** What the launcher says of the Paint a Galaxy mod, taken the way the store asks the shell. */
export async function withPaintMod(view: PaintModView | null): Promise<void> {
  mockedIpc.paintMod.mockResolvedValue(view);
  await usePaintModStore.getState().refresh();
}

/** Exactly `issues` standing: the findings as an edit hands them over, the notes as the app raises them. */
export function withIssues(issues: AppIssue[]): void {
  const store = useIssuesStore.getState();
  store.setFindings(issues.filter((issue) => !issue.note) as Issue[]);
  const notes = issues.filter((issue) => issue.note);
  const codes = new Set([...store.notes, ...notes].map((note) => note.code as NoteCode));
  for (const code of codes) {
    useIssuesStore.getState().setNotes(
      code,
      notes.filter((note) => note.code === code),
    );
  }
}

/** The state every session test starts from: cleared stores, armed commands, nothing open. */
export function resetSession(): void {
  resetStores();
  answers.saveIssues = "save";
  answers.saveAnyway = true;
  asked.length = 0;
  listen.progress = null;
  stubPrefs(stored);
  armSession();
  listen.unlisten = vi.fn<() => void>();
  mockedIpc.onProgress.mockImplementation(async (h) => {
    listen.progress = h;
    return listen.unlisten;
  });
  mockedIpc.isCloudSave.mockResolvedValue(false);
  mockedIpc.stellarisPid.mockResolvedValue(null);
  mockedIpc.paintMod.mockReset();
}
