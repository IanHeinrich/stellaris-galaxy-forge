import type { ReactNode } from "react";
import { useT } from "../../store/app/languageStore";
import { Dialog, DialogFrame } from "../Dialog";
import { dropRepeat } from "../keys";

/** One way on from a question: what its button reads and does. */
export interface QuestionButton {
  label: string;
  onPick: () => void;
}

/**
 * A question over the whole window: a title that asks, a sentence or two, and buttons that say what
 * they do. Cancel comes first and has the focus unless `focus` is "last"; the last of `answers` is
 * the yellow one. `cancel` words the first button, and null leaves it out where there is nothing to
 * cancel, so a notice has its one button. `aside` goes beside the title and `extra` at the start of
 * the buttons' row.
 */
export function QuestionDialog({
  title,
  aside,
  children,
  extra,
  cancel,
  onCancel,
  answers,
  focus = "cancel",
}: {
  title: string;
  aside?: ReactNode;
  children?: ReactNode;
  extra?: ReactNode;
  cancel?: string | null;
  onCancel: () => void;
  answers: readonly QuestionButton[];
  focus?: "cancel" | "last";
}) {
  const t = useT();
  const last = answers.length - 1;
  return (
    <Dialog
      className="dialog question-dialog"
      scrim="launch over-window question-scrim"
      label={title}
      onClose={onCancel}
      onDismiss={onCancel}
    >
      <DialogFrame
        title={title}
        aside={aside}
        bodyClassName="question-body"
        actions={
          <div className="question-answers" onKeyDown={dropRepeat}>
            {extra !== undefined && <span className="hint">{extra}</span>}
            {cancel !== null && (
              <button type="button" autoFocus={focus === "cancel"} onClick={onCancel}>
                {cancel ?? t("status.deletion.cancel")}
              </button>
            )}
            {answers.map(({ label, onPick }, i) => (
              <button
                key={label}
                type="button"
                className={i === last ? "primary" : undefined}
                autoFocus={focus === "last" && i === last}
                onClick={onPick}
              >
                {label}
              </button>
            ))}
          </div>
        }
      >
        {children}
      </DialogFrame>
    </Dialog>
  );
}

/** What a question says, a paragraph each; a paragraph keeps its own lines. */
export function QuestionText({ text }: { text: readonly string[] }) {
  return text.map((paragraph) => (
    <p key={paragraph} className="question-lines">
      {paragraph}
    </p>
  ));
}
