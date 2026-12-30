import type { MessageRef } from "../../generated/MessageRef";
import { messageText } from "../../lib/i18n";
import { valueOf } from "../../lib/read";
import { useT } from "../../store/app/languageStore";
import { useSavedSystemsStore } from "../../store/pickers/savedSystemsStore";
import "./savedSystems.css";

function Lines({ of }: { of: readonly MessageRef[] }) {
  return of.map((problem, i) => (
    <div key={i} className="pick-note warn">
      {messageText(problem)}
    </div>
  ));
}

/** Why a file wasn't imported, or a system not exported or deleted, a line each, until dismissed. */
export function SavedProblems() {
  const t = useT();
  const problems = useSavedSystemsStore((s) => s.problems);
  const setProblems = useSavedSystemsStore((s) => s.setProblems);
  return (
    <div className="saved-problems" role="alert">
      <div>
        <Lines of={problems} />
      </div>
      <button type="button" onClick={() => setProblems([])}>
        {t("fields.saved_system.dismiss")}
      </button>
    </div>
  );
}

/** Why each file in the folder of My systems that isn't listed can't be read, a line each. */
export function UnreadSystems() {
  useT();
  const unread = valueOf(useSavedSystemsStore((s) => s.list))?.unread ?? [];
  if (unread.length === 0) return null;
  return (
    <div className="saved-unread">
      <Lines of={unread} />
    </div>
  );
}
