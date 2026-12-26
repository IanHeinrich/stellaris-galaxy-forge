import type { AppIssueCode } from "../lib/issues";
import { useIssuesStore, type IssueFilter } from "./issuesStore";
import { useLayoutStore } from "./layoutStore";

/** Opens the Issues tab on the list `filter` shows, of one `code` or every code, and flashes it. */
export function showIssues(filter: IssueFilter, code: AppIssueCode | null = null): void {
  const layout = useLayoutStore.getState();
  layout.setTab("issues");
  layout.expandDock();
  const issues = useIssuesStore.getState();
  issues.setFilter(filter);
  issues.setCode(code);
  issues.flash();
}
