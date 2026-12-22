import { useEffect, useRef, useState, type ReactNode } from "react";
import type { Sends } from "../../lib/knownProblems";
import { EditButton } from "../EditControls";
import { ESCAPE } from "../keys";
import { menuItems, menuKeyDown } from "../menuKeys";
import { useOutsidePress } from "../useOutsidePress";
import "./chrome.css";
import type { Pressed } from "./layerState";
import "../panels.css";

/**
 * A drop-down: the label opens a panel that closes on Esc, on a click outside, or on `close`.
 * A `compact` menu shows only its chevron, and an `up` menu opens above its label.
 */
export function Menu({
  label,
  title,
  disabled,
  align = "left",
  compact = false,
  up = false,
  children,
}: {
  label: string;
  title?: string;
  disabled?: boolean;
  align?: "left" | "right";
  compact?: boolean;
  up?: boolean;
  children: (close: () => void) => ReactNode;
}) {
  const [open, setOpen] = useState(false);
  const caret = up ? "▴" : "▾";
  const ref = useRef<HTMLDivElement>(null);
  const pop = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (!open) return;
    menuItems(pop.current)[0]?.focus();
    const onKey = (e: KeyboardEvent) => {
      if (e.key !== ESCAPE) return;
      e.stopPropagation();
      // A flyout inside the menu registers its listener later, so it claims the press by
      // preventing it; the menu decides once every listener has run.
      queueMicrotask(() => {
        if (!e.defaultPrevented) setOpen(false);
      });
    };
    window.addEventListener("keydown", onKey, { capture: true });
    return () => window.removeEventListener("keydown", onKey, { capture: true });
  }, [open]);
  useOutsidePress(open, () => setOpen(false), ref);

  const onKeyDown = (e: React.KeyboardEvent) => {
    menuKeyDown(pop.current, e);
  };

  return (
    <div className="menu" ref={ref}>
      <button
        type="button"
        className={compact ? "menu-label compact" : "menu-label"}
        aria-haspopup="menu"
        aria-expanded={open}
        aria-label={compact ? label : undefined}
        disabled={disabled}
        title={title ?? (compact ? label : undefined)}
        onClick={() => setOpen(!open)}
      >
        {compact ? caret : `${label} ${caret}`}
      </button>
      {open && (
        <div
          className={`menu-pop pop-surface ${align}${up ? " up" : ""}`}
          role="menu"
          aria-label={label}
          ref={pop}
          onKeyDown={onKeyDown}
        >
          {children(() => setOpen(false))}
        </div>
      )}
    </div>
  );
}

/** One command in a `Menu`, with its shortcut on the right; `dismiss` closes the menu before it runs. */
export function MenuItem({
  label,
  shortcut,
  disabled,
  title,
  sends = null,
  dismiss,
  onClick,
}: {
  label: string;
  shortcut?: string;
  disabled?: boolean;
  title?: string;
  sends?: Sends | null;
  dismiss?: () => void;
  onClick: () => unknown;
}) {
  return (
    <EditButton
      sends={sends}
      role="menuitem"
      className="menu-item"
      disabled={disabled}
      title={title}
      onClick={() => {
        dismiss?.();
        void onClick();
      }}
    >
      <span>{label}</span>
      {shortcut && <kbd>{shortcut}</kbd>}
    </EditButton>
  );
}

/** What the eye shows of what its row names: all of it, some of it, or none. */
const EYE: Record<Pressed, string> = { true: "◉", mixed: "◐", false: "○" };

/** The eye a row shows: all of what it names on, some of it, or none. */
export function Eye({ pressed }: { pressed: Pressed }) {
  return <span className="eye">{EYE[pressed]}</span>;
}

/** A menu row that switches what it names, with the eye saying how much of it is on. */
export function EyeRow({
  pressed,
  className = "menu-item",
  disabled,
  title,
  onClick,
  children,
}: {
  pressed: Pressed | boolean;
  className?: string;
  disabled?: boolean;
  title?: string;
  onClick: () => void;
  children: ReactNode;
}) {
  const state: Pressed = pressed === true ? "true" : pressed === false ? "false" : pressed;
  return (
    <button
      type="button"
      role="menuitem"
      className={className}
      aria-pressed={state}
      disabled={disabled}
      title={title}
      onClick={onClick}
    >
      <Eye pressed={state} />
      {children}
    </button>
  );
}
