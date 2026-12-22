import { useRef, useState, type ChangeEvent, type KeyboardEvent } from "react";
import { ENTER, ESCAPE } from "./keys";

/**
 * The text typed into an input before it is committed. `inputProps` go on the input: Enter or
 * blur hands the draft to `onCommit` when it differs from both the text it started from, since
 * `shown` can change under an open draft, and `shown`; Escape abandons it. The input shows `draft`
 * while there is one. `onDone` runs when the input is done with either way.
 */
export function useDraft({
  shown,
  onCommit,
  onDone,
}: {
  shown: string;
  onCommit: (text: string) => void;
  onDone?: () => void;
}) {
  const [draft, setDraft] = useState<{ from: string; text: string } | null>(null);
  const cancelled = useRef(false);
  const settle = () => {
    onDone?.();
    setDraft(null);
    if (cancelled.current) {
      cancelled.current = false;
      return;
    }
    if (draft !== null && draft.text !== draft.from && draft.text !== shown) onCommit(draft.text);
  };
  return {
    draft: draft?.text ?? null,
    startDraft: () => setDraft({ from: shown, text: shown }),
    inputProps: {
      onChange: (e: ChangeEvent<HTMLInputElement>) =>
        setDraft({ from: draft?.from ?? shown, text: e.target.value }),
      onBlur: settle,
      onKeyDown: (e: KeyboardEvent<HTMLInputElement>) => {
        if (e.key === ENTER) e.currentTarget.blur();
        else if (e.key === ESCAPE) {
          cancelled.current = true;
          e.currentTarget.blur();
        }
      },
    },
  };
}
