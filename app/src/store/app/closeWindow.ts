import { enqueue } from "../editor/editQueue";
import { useFileSessionStore } from "../fileSessionStore";
import { useBugReportStore } from "./bugReportStore";

/**
 * Closes the window with `destroy`, unless a bug report being sent or unsaved work keeps it open.
 * An edit asked for once it is closing waits, and is made if it could not close.
 */
export async function closeWindow(destroy: () => Promise<void>): Promise<void> {
  if (!(await useBugReportStore.getState().confirmLeave())) return;
  await useFileSessionStore.getState().leave(() => enqueue(destroy));
}
