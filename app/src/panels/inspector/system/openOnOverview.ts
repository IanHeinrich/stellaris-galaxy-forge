import { useInspectorStore } from "../../../store/inspectorStore";

/**
 * Opens a page from a list on a system's page with `open`, on its Overview, which has what the row
 * offers to edit. The page's tab would otherwise be the one the list was read on, as Contents.
 */
export function openOnOverview(open: () => void): void {
  open();
  useInspectorStore.getState().setTab("overview");
}
