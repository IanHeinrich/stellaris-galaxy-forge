import { useState, type FormEvent } from "react";
import type { EditorChoices } from "../../generated/EditorChoices";
import type { EditorPick } from "../../generated/EditorPick";
import {
  ARGS_HINT,
  NO_PROGRAM,
  CHOOSER_TITLE,
  OTHER_EDITOR,
  REMEMBER_CHOICE,
  STEAM_REPLACES,
  SYSTEM_DEFAULT,
} from "../../lib/editorCopy";
import type { MessageKey } from "../../lib/i18n";
import { fileName } from "../../lib/paths";
import { useT } from "../../store/app/languageStore";
import {
  useScriptEditorStore,
  type EditorChoice,
  type OpenTarget,
} from "../../store/scriptEditorStore";
import { Dialog, DialogFrame } from "../Dialog";
import "./overlays.css";
import { RadioChoice, type RadioOption } from "./RadioChoice";

const SYSTEM = "system_default";
const OTHER = "other";

/** The radio a pick selects: a found editor's id, or one of the two that are always offered. */
function keyOf(pick: EditorPick): string {
  return pick.kind === "found" ? `found:${pick.id}` : pick.kind;
}

/** The radio selected when the chooser opens: the last pick while it is still offered, else the first editor found. */
function firstKey(choices: EditorChoices, last: EditorChoice | null): string {
  const keys = [...choices.editors.map((e) => `found:${e.id}`), SYSTEM, OTHER];
  const lastKey = last === null ? null : keyOf(last.pick);
  return lastKey !== null && keys.includes(lastKey) ? lastKey : keys[0];
}

/** The chooser, while the store has it open. */
export function EditorChooser() {
  const t = useT();
  const chooser = useScriptEditorStore((s) => s.chooser);
  const choices = useScriptEditorStore((s) => s.choices);
  const last = useScriptEditorStore((s) => s.choice);
  const choose = useScriptEditorStore((s) => s.choose);
  const cancel = useScriptEditorStore((s) => s.cancel);
  const pickProgram = useScriptEditorStore((s) => s.pickProgram);
  if (chooser === null) return null;
  const title = t(titleOf(chooser.target));
  return (
    <Dialog
      className="dialog question-dialog"
      scrim="launch over-window"
      label={title}
      onClose={cancel}
      onDismiss={cancel}
    >
      {choices === null ? (
        <DialogFrame
          title={title}
          bodyClassName="question-body"
          actions={
            <button type="button" onClick={cancel}>
              {t("overlays.editor_chooser.cancel")}
            </button>
          }
        >
          <p className="muted">{t("overlays.editor_chooser.looking")}</p>
        </DialogFrame>
      ) : (
        <ChooserBody
          target={chooser.target}
          choices={choices}
          last={last}
          onChoose={(pick, name, remember) => void choose(pick, name, remember)}
          onBrowse={() => void pickProgram()}
          onCancel={cancel}
        />
      )}
    </Dialog>
  );
}

/** The window's title: what to open `target` with, or, for null, the Help menu's Change editor. */
function titleOf(target: OpenTarget | null): MessageKey {
  return target === null ? "overlays.editor_chooser.change" : CHOOSER_TITLE;
}

export interface ChooserBodyProps {
  /** The file it opens; null when it changes the setting from the Help menu. */
  target: OpenTarget | null;
  choices: EditorChoices;
  last: EditorChoice | null;
  onChoose(pick: EditorPick, name: string | null, remember: boolean): void;
  /** Has the shell ask for the program Other… opens files with. */
  onBrowse(): void;
  onCancel(): void;
}

/**
 * The editors found, most used by modders first, then the system default and the program the
 * user picked in the shell's file dialog, with the checkbox that keeps the pick: ticked unless the
 * last pick was not kept.
 */
export function ChooserBody({
  target,
  choices,
  last,
  onChoose,
  onBrowse,
  onCancel,
}: ChooserBodyProps) {
  const t = useT();
  const [selected, setSelected] = useState(() => firstKey(choices, last));
  const [args, setArgs] = useState(last?.pick.kind === "other" ? last.pick.args : "{file}");
  const [remember, setRemember] = useState(last?.remember ?? true);
  const other = selected === OTHER;
  const program = choices.other;

  const submit = (e: FormEvent) => {
    e.preventDefault();
    if (other) {
      if (program !== null) onChoose({ kind: "other", args }, program, remember);
      return;
    }
    if (selected === SYSTEM) {
      onChoose({ kind: "system_default" }, null, remember);
      return;
    }
    const editor = choices.editors.find((e) => `found:${e.id}` === selected);
    if (editor) onChoose({ kind: "found", id: editor.id }, editor.name, remember);
  };

  const radio = (key: string, label: string): RadioOption => ({
    key,
    label,
    checked: selected === key,
    onPick: () => setSelected(key),
  });

  return (
    <DialogFrame
      title={t(titleOf(target))}
      bodyClassName="question-body"
      onSubmit={submit}
      actions={
        <>
          <button type="button" onClick={onCancel}>
            {t("overlays.editor_chooser.cancel")}
          </button>
          <button type="submit" className="primary" autoFocus disabled={other && program === null}>
            {t(target === null ? "overlays.editor_chooser.change" : "overlays.editor_chooser.open")}
          </button>
        </>
      }
    >
      {target !== null && (
        <p className="muted">
          {target.line == null
            ? fileName(target.file)
            : t("overlays.editor_chooser.file_at_line", {
                file: fileName(target.file),
                line: String(target.line),
              })}
        </p>
      )}
      {choices.steam_replaces && <p className="warn">{t(STEAM_REPLACES)}</p>}
      <RadioChoice
        stacked
        label={t("overlays.editor_chooser.editors")}
        name="editor"
        options={[
          ...choices.editors.map((e) => radio(`found:${e.id}`, e.name)),
          radio(SYSTEM, t(SYSTEM_DEFAULT)),
          radio(OTHER, t(OTHER_EDITOR)),
        ]}
      />
      {other && (
        <div className="editor-chooser-other">
          <span className="editor-chooser-program">
            <span className={program === null ? "muted" : undefined}>
              {program ?? t(NO_PROGRAM)}
            </span>
            <button type="button" onClick={onBrowse}>
              {t("overlays.editor_chooser.browse")}
            </button>
          </span>
          <label>
            <span>{t("overlays.editor_chooser.arguments")}</span>
            <input
              type="text"
              value={args}
              spellCheck={false}
              onChange={(e) => setArgs(e.currentTarget.value)}
            />
          </label>
          <span className="muted">{t(ARGS_HINT)}</span>
        </div>
      )}
      <label className="editor-chooser-row">
        <input
          type="checkbox"
          checked={remember}
          onChange={(e) => setRemember(e.currentTarget.checked)}
        />
        <span>{t(REMEMBER_CHOICE)}</span>
      </label>
    </DialogFrame>
  );
}
