import { groupCount, problemGroups } from "../../lib/knownProblems";
import { useFileSessionStore } from "../../store/fileSessionStore";
import {
  listShown,
  uncheckedShown,
  useKnownProblemsStore,
} from "../../store/file/knownProblemsStore";
import { useT } from "../../store/app/languageStore";
import { NoticeBar } from "./NoticeBar";

/**
 * How many edits are known to be broken for the open document, and a Stellaris version no edit
 * has been checked with, until the player dismisses it.
 */
export function KnownProblemsNotice() {
  const t = useT();
  const ready = useFileSessionStore((s) => s.status === "ready");
  const problems = useKnownProblemsStore((s) => s.problems);
  const lists = useKnownProblemsStore(listShown);
  const version = useKnownProblemsStore(uncheckedShown);
  const openList = useKnownProblemsStore((s) => s.openList);
  const dismiss = useKnownProblemsStore((s) => s.dismiss);
  if (!ready || (!lists && version === null)) return null;

  const text = [
    ...(version === null ? [] : [t("chrome.known_problems.unchecked_game", { version })]),
    ...(lists ? problemGroups(problems).map(groupCount) : []),
  ].join(" ");
  return (
    <NoticeBar role="status" text={text}>
      {lists && (
        <button type="button" onClick={openList}>
          {t("chrome.known_problems.see_which")}
        </button>
      )}
      <button type="button" className="link" onClick={dismiss}>
        {t("chrome.known_problems.dismiss")}
      </button>
    </NoticeBar>
  );
}
