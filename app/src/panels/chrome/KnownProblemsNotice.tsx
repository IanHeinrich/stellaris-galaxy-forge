import * as ipc from "../../api/ipc";
import { turnedOff, type TurnedOff } from "../../lib/knownProblems";
import { reportFailure, useFileSessionStore } from "../../store/fileSessionStore";
import { offShown, uncheckedShown, useKnownProblemsStore } from "../../store/knownProblemsStore";
import { useT } from "../../store/languageStore";
import "./chrome.css";

/** How many edits are off for one version, then each by its title with a link to its problem. */
function TurnedOffLine({ version, edits }: TurnedOff) {
  const t = useT();
  const n = edits.length;
  return (
    <div>
      <span>
        {version === null
          ? t("chrome.known_problems.off_app", { n })
          : t("chrome.known_problems.off_game", { n, version })}
      </span>
      <ul>
        {edits.map(({ title, issue }) => (
          <li key={`${title}/${issue}`}>
            {title}
            {issue !== null && (
              <button
                type="button"
                className="link"
                aria-label={t("chrome.known_problems.see_label", { title })}
                onClick={() => reportFailure(ipc.openUrl(`${ipc.ISSUES_URL}${issue}`))}
              >
                {t("chrome.known_problems.see")}
              </button>
            )}
          </li>
        ))}
      </ul>
    </div>
  );
}

/**
 * One row under the top bar with the edits turned off for the open document, and a Stellaris
 * version no edit has been checked with, until the player dismisses it.
 */
export function KnownProblemsNotice() {
  const t = useT();
  const ready = useFileSessionStore((s) => s.status === "ready");
  const problems = useKnownProblemsStore((s) => s.problems);
  const showsOff = useKnownProblemsStore(offShown);
  const version = useKnownProblemsStore(uncheckedShown);
  const dismiss = useKnownProblemsStore((s) => s.dismiss);
  if (!ready || (!showsOff && version === null)) return null;

  return (
    <div className="paint-notice known-problems-notice" role="status">
      <div>
        {version !== null && <div>{t("chrome.known_problems.unchecked_game", { version })}</div>}
        {showsOff &&
          turnedOff(problems).map((group) => <TurnedOffLine key={group.version} {...group} />)}
      </div>
      <span className="spacer" />
      <button type="button" className="link" onClick={dismiss}>
        {t("chrome.known_problems.dismiss")}
      </button>
    </div>
  );
}
