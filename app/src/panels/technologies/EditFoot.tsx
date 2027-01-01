import { useState } from "react";
import type { MessageRef } from "../../generated/MessageRef";
import { nextUndo, useEditorStore } from "../../store/editorStore";
import { undoStep } from "../../store/editor/editorEdits";
import { useT } from "../../store/app/languageStore";

const lastSeq = () => nextUndo(useEditorStore.getState())?.seq ?? 0;

/**
 * The foot of the technologies window: what the last edit made in it did, or what Undo took back,
 * with the way to undo it. It takes back only what was done since the window opened.
 */
export function EditFoot({ onDone }: { onDone: () => void }) {
  const t = useT();
  const last = useEditorStore(nextUndo);
  const [opened] = useState(lastSeq);
  const [undone, setUndone] = useState<{ edit: MessageRef; left: number } | null>(null);
  const edit = last !== undefined && last.seq > opened ? last : null;
  const undo = async () => {
    if (edit === null) return;
    await undoStep();
    if (lastSeq() !== edit.seq) setUndone({ edit: edit.description, left: lastSeq() });
  };
  const said =
    undone !== null && undone.left === (last?.seq ?? 0)
      ? t("technologies.edit.undone", { edit: undone.edit })
      : edit && t("technologies.edit.did", { edit: edit.description });
  return (
    <>
      <span className="browse-note" role="status">
        {said}
      </span>
      <button type="button" disabled={edit === null} onClick={() => void undo()}>
        {t("technologies.edit.undo")}
      </button>
      <button type="button" className="primary" onClick={onDone}>
        {t("technologies.edit.done")}
      </button>
    </>
  );
}
