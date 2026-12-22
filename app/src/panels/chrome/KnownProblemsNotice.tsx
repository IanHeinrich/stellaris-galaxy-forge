import type { KnownProblem } from "../../generated/KnownProblem";
import type { MessageKey } from "../../lib/i18n";
import { problemGroups, type ProblemGroup } from "../../lib/knownProblems";
import { useFileSessionStore } from "../../store/fileSessionStore";
import { listShown, uncheckedShown, useKnownProblemsStore } from "../../store/knownProblemsStore";
import { useT } from "../../store/languageStore";
import { ProblemLink } from "../ProblemLink";
import "./chrome.css";

const COUNT: Record<KnownProblem["level"], { game: MessageKey; app: MessageKey }> = {
  off: { game: "chrome.known_problems.off_game", app: "chrome.known_problems.off_app" },
  warn: { game: "chrome.known_problems.warn_game", app: "chrome.known_problems.warn_app" },
};

/** How many edits have a problem of one level and version, then each with a link to it. */
function ProblemLine({ level, version, edits }: ProblemGroup) {
  const t = useT();
  const n = edits.length;
  return (
    <div>
      <span>
        {version === null ? t(COUNT[level].app, { n }) : t(COUNT[level].game, { n, version })}
      </span>
      <ul>
        {edits.map(({ title, issue }) => (
          <li key={`${title}/${issue}`}>
            {title}
            <ProblemLink title={title} issue={issue} />
          </li>
        ))}
      </ul>
    </div>
  );
}

/**
 * One row under the top bar with the edits known to be broken for the open document, and a
 * Stellaris version no edit has been checked with, until the player dismisses it.
 */
export function KnownProblemsNotice() {
  const t = useT();
  const ready = useFileSessionStore((s) => s.status === "ready");
  const problems = useKnownProblemsStore((s) => s.problems);
  const lists = useKnownProblemsStore(listShown);
  const version = useKnownProblemsStore(uncheckedShown);
  const dismiss = useKnownProblemsStore((s) => s.dismiss);
  if (!ready || (!lists && version === null)) return null;

  return (
    <div className="paint-notice known-problems-notice" role="status">
      <div>
        {version !== null && <div>{t("chrome.known_problems.unchecked_game", { version })}</div>}
        {lists &&
          problemGroups(problems).map((group) => (
            <ProblemLine key={`${group.level}/${group.version}`} {...group} />
          ))}
      </div>
      <span className="spacer" />
      <button type="button" className="link" onClick={dismiss}>
        {t("chrome.known_problems.dismiss")}
      </button>
    </div>
  );
}
