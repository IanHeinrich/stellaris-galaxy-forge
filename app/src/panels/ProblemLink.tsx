import * as ipc from "../api/ipc";
import type { KnownProblem } from "../generated/KnownProblem";
import { reportFailure } from "../store/fileSessionStore";
import { useT } from "../store/app/languageStore";

/** A link to the issue of the edit titled `title`; nothing for one without. */
export function ProblemLink({ title, issue }: Pick<KnownProblem, "title" | "issue">) {
  const t = useT();
  if (issue === null) return null;
  return (
    <button
      type="button"
      className="link"
      aria-label={t("chrome.known_problems.see_label", { title })}
      onClick={() => reportFailure(ipc.openUrl(`${ipc.ISSUES_URL}${issue}`))}
    >
      {t("chrome.known_problems.see")}
    </button>
  );
}
