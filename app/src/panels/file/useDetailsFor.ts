import { useEffect } from "react";
import { backedUpFile, detailsSave, type OpenLists, type Row } from "../../lib/openRows";
import { useOpenScreenStore } from "../../store/file/openScreenStore";

/** How long the selection rests on a save before its galaxy settings are read. */
const DETAILS_DELAY_MS = 150;

/**
 * Reads the galaxy settings of the save the selection rests on, and lists the backups of its
 * file, once it has rested a moment.
 */
export function useDetailsFor(row: Row | undefined, lists: OpenLists): void {
  const save = detailsSave(row, lists);
  const path = save?.meta ? save.path : null;
  const modified = save?.modified ?? 0;
  const file = backedUpFile(row);
  useEffect(() => {
    if (path === null) return;
    const timer = setTimeout(() => {
      void useOpenScreenStore.getState().loadDetails(path, modified);
    }, DETAILS_DELAY_MS);
    return () => clearTimeout(timer);
  }, [path, modified]);
  useEffect(() => {
    const timer = setTimeout(() => {
      void useOpenScreenStore.getState().showBackups(file);
    }, DETAILS_DELAY_MS);
    return () => clearTimeout(timer);
  }, [file]);
}
