let returning = false;

/** Whether the focus a control gets now is given back, not asked for by the player. */
export function focusReturning(): boolean {
  return returning;
}

/** Gives `el` the focus back, so a field that opens a list on the focus keeps it closed. */
export function returnFocus(el: HTMLElement, options?: FocusOptions): void {
  returning = true;
  try {
    el.focus(options);
  } finally {
    returning = false;
  }
}
