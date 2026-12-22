import type { ReactNode } from "react";
import type { Op } from "../../../generated/Op";
import type { Sends } from "../../../lib/knownProblems";
import { useT } from "../../../store/languageStore";
import { useMapChromeStore } from "../../../store/mapChromeStore";
import { useKnownProblem } from "../../useKnownProblem";

/**
 * One entry of a menu: closes the menu, then runs `run`, as the menu bar's items do. A `shortcut`
 * shows on the right of its first line. A `refusal` disables the item, and shows its reason below
 * the label and as the tooltip, and so does an edit it `sends` that is turned off; a warning about
 * one shows there and leaves it enabled. It is the menu's active row while it has the pointer or the
 * focus, showing the pick card `card` names.
 */
export function MenuItem({
  card,
  run,
  className,
  disabled,
  title,
  shortcut,
  refusal: refused,
  sends = null,
  op,
  children,
}: {
  card?: string;
  run: () => unknown;
  className?: string;
  disabled?: boolean;
  title?: string;
  shortcut?: string;
  refusal?: string | null;
  /** The ops it sends, or opens the way to sending. */
  sends?: Sends | null;
  /** The op itself, where the item knows it. */
  op?: Op;
  children: ReactNode;
}) {
  const t = useT();
  const { off, warning } = useKnownProblem(sends, op);
  const refusal = off ?? refused;
  const closeContextMenu = useMapChromeStore((s) => s.closeContextMenu);
  const enterMenuRow = useMapChromeStore((s) => s.enterMenuRow);
  const leaveMenuRow = useMapChromeStore((s) => s.leaveMenuRow);
  const enter = (el: HTMLElement) => enterMenuRow({ el, card: card ?? null });
  const classes = [className, shortcut && "keyed", (refusal || warning) && "hinted"]
    .filter(Boolean)
    .join(" ");
  return (
    <button
      type="button"
      role="menuitem"
      className={classes === "" ? undefined : classes}
      disabled={disabled || Boolean(refusal)}
      title={refusal || warning || title}
      onPointerEnter={(e) => enter(e.currentTarget)}
      onFocus={(e) => enter(e.currentTarget)}
      onPointerLeave={(e) => leaveMenuRow(e.currentTarget)}
      onBlur={(e) => leaveMenuRow(e.currentTarget)}
      onClick={() => {
        closeContextMenu();
        void run();
      }}
    >
      {children}
      {refusal && <span className="muted">{refusal}</span>}
      {!refusal && warning !== undefined && (
        <span className="warn">{t("overlays.menu.warning_line", { line: warning })}</span>
      )}
      {shortcut && <kbd>{shortcut}</kbd>}
    </button>
  );
}

/**
 * An entry the core or the game data may refuse: disabled until `refusal` is null, which the core
 * answers after a wait, and showing the reason once it is a sentence.
 */
export function RefusableMenuItem({
  refusal,
  ...item
}: {
  refusal: string | null | undefined;
  run: () => unknown;
  className?: string;
  shortcut?: string;
  sends?: Sends | null;
  op?: Op;
  children: ReactNode;
}) {
  return <MenuItem {...item} refusal={refusal} disabled={refusal !== null} />;
}
