/** What the "Add a system" window does to My systems besides placing one of them. */
import { open, save as saveDialog } from "@tauri-apps/plugin-dialog";
import * as ipc from "../../api/ipc";
import type { ImportedSystem } from "../../generated/ImportedSystem";
import { SAVED_GROUP, savedKey, type SavedEntry } from "../../lib/addSystemRows";
import { t } from "../../lib/i18n";
import { exportName } from "../../lib/savedSystems";
import { ask } from "../questionStore";
import { useAddSystemStore } from "./addSystemStore";
import { useSavedSystemsStore } from "./savedSystemsStore";

const filters = () => [{ name: t("status.saved_system.file_type"), extensions: ["json"] }];

/**
 * Runs `work`, and has the window say why where it fails; answers whether it was done. The list is
 * read again then, as the file of a system may be gone.
 */
async function tried(work: () => Promise<void>): Promise<boolean> {
  try {
    await work();
    return true;
  } catch (e) {
    const { problems, setProblems, read } = useSavedSystemsStore.getState();
    setProblems([...problems, ipc.errorRef(e)]);
    await read();
    return false;
  }
}

/** Lists `imported` in the open window: the first system added is highlighted, and each refused file says why. */
async function listImported(imported: readonly ImportedSystem[]): Promise<void> {
  const saved = useSavedSystemsStore.getState();
  saved.setProblems(imported.flatMap((file) => (file.kind === "refused" ? [file.reason] : [])));
  const added = imported.find((file) => file.kind === "added");
  if (added === undefined) return;
  await saved.read();
  const window = useAddSystemStore.getState();
  if (window.point === null) return;
  window.highlight(savedKey(added.id));
  window.setGroup(SAVED_GROUP);
  window.setQuery("");
}

/** Asks for files and adds the system in each to My systems. */
export async function importSystems(): Promise<void> {
  await tried(async () => {
    const picked = await open({ multiple: true, directory: false, filters: filters() });
    if (picked === null || picked.length === 0) return;
    await listImported(await ipc.importSavedSystems(picked));
  });
}

/** Asks where the file of `entry` goes, and writes it there. */
export async function exportSystem({ pick, name }: SavedEntry): Promise<void> {
  await tried(async () => {
    const path = await saveDialog({ defaultPath: exportName(name), filters: filters() });
    if (path !== null) await ipc.exportSavedSystem(pick.id, path);
  });
}

/**
 * Asks, then deletes `entry` from My systems. The row next to it among `keys`, the rows listed, is
 * highlighted in its place.
 */
export async function deleteSystem(
  { pick, name }: SavedEntry,
  keys: readonly string[],
): Promise<void> {
  const answer = await ask(
    {
      title: t("status.saved_system.delete_title", { name }),
      text: [t("status.saved_system.delete_text")],
      answers: [{ answer: "delete", label: t("status.saved_system.delete") }],
    },
    "app",
  );
  if (answer === null || !(await tried(() => ipc.deleteSavedSystem(pick.id)))) return;
  const key = savedKey(pick.id);
  const window = useAddSystemStore.getState();
  // A system saved later can get the same id.
  window.forget(key);
  if (window.highlighted === key) {
    const at = keys.indexOf(key);
    window.highlight(keys[at + 1] ?? keys[at - 1] ?? null);
  }
  await useSavedSystemsStore.getState().read();
}

let renaming = false;

/** Names the system the rename dialog asks for `name`, and closes the dialog once it has it. */
export async function renameSystem(name: string): Promise<void> {
  const saved = useSavedSystemsStore.getState();
  const asked = saved.renaming;
  if (asked === null || renaming) return;
  const text = name.trim();
  if (text === asked.name) {
    saved.cancelRename();
    return;
  }
  renaming = true;
  let done = false;
  try {
    await ipc.renameSavedSystem(asked.id, text);
    done = true;
  } catch (e) {
    saved.refuseRename(asked, ipc.errorMessage(e));
  } finally {
    renaming = false;
  }
  if (done) useAddSystemStore.getState().noteSaved(asked.id);
  await saved.read();
  if (done && useSavedSystemsStore.getState().renaming === asked) saved.cancelRename();
}
