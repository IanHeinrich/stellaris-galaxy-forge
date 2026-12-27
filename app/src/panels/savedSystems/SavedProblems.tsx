import { messageText } from "../../lib/i18n";
import { useT } from "../../store/app/languageStore";
import { useSavedSystemsStore } from "../../store/pickers/savedSystemsStore";
import "./savedSystems.css";

/** Why a file wasn't imported, or a system not exported or deleted, a line each, until dismissed. */
export function SavedProblems() {
  const t = useT();
  const problems = useSavedSystemsStore((s) => s.problems);
  const setProblems = useSavedSystemsStore((s) => s.setProblems);
  return (
    <div className="saved-problems" role="alert">
      <div>
        {problems.map((problem, i) => (
          <div key={i} className="pick-note warn">
            {messageText(problem)}
          </div>
        ))}
      </div>
      <button type="button" onClick={() => setProblems([])}>
        {t("fields.saved_system.dismiss")}
      </button>
    </div>
  );
}
