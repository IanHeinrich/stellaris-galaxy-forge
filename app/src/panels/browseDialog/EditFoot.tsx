import { useEffect, useRef, useState } from "react";
import type { MessageRef } from "../../generated/MessageRef";
import { nextUndo, useEditorStore } from "../../store/editorStore";
import { undoStep } from "../../store/editor/editorEdits";
import { useT } from "../../store/app/languageStore";

const lastSeq = () => nextUndo(useEditorStore.getState())?.seq ?? 0;

/**
 * The foot of a window whose edits are made at once: what the last edit made in it did, or what Undo took back,
 * with the way to undo it. It takes back only what was done since the window opened.
 */
export function EditFoot({ onDone }: { onDone: () => void }) {
  const t = useT();
  const last = useEditorStore(nextUndo);
  const [opened] = useState(lastSeq);
  const [undone, setUndone] = useState<{ edit: MessageRef; left: number } | null>(null);
  const edit = last !== undefined && last.seq > opened ? last : null;
  // Undo takes no focus once nothing is left to undo, so Done takes it and Escape goes on working.
  const pressed = useRef(false);
  const done = useRef<HTMLButtonElement>(null);
  useEffect(() => {
    if (edit !== null || !pressed.current) return;
    pressed.current = false;
    done.current?.focus();
  }, [edit]);
  const undo = async () => {
    if (edit === null) return;
    pressed.current = true;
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
      <button ref={done} type="button" className="primary" onClick={onDone}>
        {t("technologies.edit.done")}
      </button>
    </>
  );
}
