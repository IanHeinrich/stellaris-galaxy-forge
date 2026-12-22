import type { ComponentProps } from "react";
import type { Op } from "../generated/Op";
import type { Sends } from "../lib/knownProblems";
import { useSending } from "./useKnownProblem";

interface Shown {
  title?: string;
  disabled?: boolean;
}

interface Sending {
  /** The ops a press or a change sends; null for none. */
  sends: Sends | null;
  /** The op itself, where the control knows it. */
  op?: Op;
  /** Set when the control cannot be used: it is disabled, and says why on hover. */
  disabledReason?: string;
}

/** What the element shows: disabled with the reason, or its tooltip. */
function useControl({ disabled, ...sending }: Sending & Shown & { name?: string }): Shown {
  const shown = useSending(sending);
  return {
    disabled: shown.disabledReason === undefined ? disabled : true,
    title: shown.disabledReason ?? shown.title,
  };
}

/**
 * A button that sends an edit. While the edit is turned off it is disabled, and says why on
 * hover; a warning about the edit shows on hover and leaves it enabled. One that takes its name
 * from `aria-label` keeps it there, above the reason or the warning.
 */
export function EditButton({
  sends,
  op,
  disabledReason,
  title,
  disabled,
  ...button
}: Omit<ComponentProps<"button">, "type"> & Sending & { type?: "button" | "submit" }) {
  const name = button["aria-label"];
  const shown = useControl({ sends, op, disabledReason, title, disabled, name });
  return <button type="button" {...button} {...shown} />;
}

/** A checkbox, slider or cell that sends an edit as it changes, under the same rules. */
export function EditInput({
  sends,
  op,
  disabledReason,
  title,
  disabled,
  ...input
}: ComponentProps<"input"> & Sending) {
  const shown = useControl({ sends, op, disabledReason, title, disabled });
  return <input {...input} {...shown} />;
}

/** A drop-down that sends an edit as it changes, under the same rules. */
export function EditSelect({
  sends,
  op,
  disabledReason,
  title,
  disabled,
  ...select
}: ComponentProps<"select"> & Sending) {
  const shown = useControl({ sends, op, disabledReason, title, disabled });
  return <select {...select} {...shown} />;
}
