import { shown } from "./elements";

/** What the list of the window in `html` says, its headings and rows. */
export function windowList(html: string): string {
  return shown(
    html.split(/<div class="browse-list"[^>]*>/)[1].split('<div class="browse-detail')[0],
  );
}

/** The groups the window in `html` lists beside its rows. */
export function windowGroups(html: string): string[] {
  return [...html.matchAll(/<span class="browse-group-label">([^<]*)</g)].map(([, label]) => label);
}

/** The names of the rows in `html` that can be added. */
export function offeredRows(html: string): string[] {
  const buttons = html.matchAll(/<button[^>]*aria-label="Add ([^"]+)"([^>]*)>/g);
  return [...buttons].filter(([, , rest]) => !rest.includes("disabled")).map(([, name]) => name);
}
