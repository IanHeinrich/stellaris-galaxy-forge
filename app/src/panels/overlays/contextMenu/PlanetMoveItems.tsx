import { useEffect, type ReactNode } from "react";
import type { OrbitPlacement } from "../../../generated/OrbitPlacement";
import { documentCapabilities } from "../../../lib/capabilities";
import { shortcutLabel } from "../../../lib/keys";
import {
  alreadyThere,
  copyLabel,
  cutLabel,
  movingBodies,
  pasteLabel,
  warningLine,
  warningLines,
} from "../../../lib/planetMove";
import { valueOf } from "../../../lib/read";
import { useDetailsStore } from "../../../store/detailsStore";
import { useFileSessionStore } from "../../../store/fileSessionStore";
import { useT } from "../../../store/app/languageStore";
import {
  cutAvailability,
  cutBlocked,
  cutPlanets,
  usePasteCheck,
  usePlanetMoveStore,
} from "../../../store/bodies/planetMoveStore";
import { useSceneStore } from "../../../store/sceneStore";
import { useClipboard, useMovedPlanets, useWarningNames } from "../../useCut";
import { MenuItem } from "./MenuItem";
import { messageText } from "../../../lib/i18n";

const CUT_KEY = shortcutLabel("cutPlanets");
const COPY_KEY = shortcutLabel("copyPlanets");
const PASTE_KEY = shortcutLabel("pastePlanets");

/** A paste as its item or button shows it. */
interface PasteControl {
  label: string;
  disabled: boolean;
  /** Why it can't be made, or all it warns of. */
  title: string | undefined;
  /** The planets are cut from this very system. */
  here: boolean;
  /** The first thing it warns of. */
  warning: string | null;
  run: () => unknown;
}

/**
 * Draws the paste into `system` while planets are cut or copied: a copy, or a lone cut planet, at
 * `at` where given, and a cut group into the next free orbits. A refused paste of a cut stays,
 * disabled, with the refusal on hover. The cut planets' own system is refused without asking the
 * core. A copy pastes into any system, its own included.
 */
export function PasteOffer({
  system,
  at,
  children,
}: {
  system: number;
  at?: OrbitPlacement | null;
  children: (paste: PasteControl) => ReactNode;
}) {
  const clipboard = useClipboard();
  const paste = usePlanetMoveStore((s) => s.paste);
  if (clipboard === null) return null;
  const place = clipboard.kind === "copy" || clipboard.count === 1 ? (at ?? null) : null;
  const label = pasteLabel(clipboard.planets, place);
  const run = () => paste(system, place);
  if (clipboard.kind === "copy") {
    return children({ label, disabled: false, title: undefined, here: false, warning: null, run });
  }
  if (clipboard.fromId === system) {
    const title = alreadyThere(clipboard.planets, clipboard.from);
    return children({ label, disabled: true, title, here: true, warning: null, run });
  }
  return (
    <CheckedPaste system={system} place={place} label={label} run={run}>
      {children}
    </CheckedPaste>
  );
}

/**
 * Paste into another system, with what the core says a paste there meets. A check that couldn't be
 * made leaves Paste to the core, which checks again as it moves the planets.
 */
function CheckedPaste({
  system,
  place,
  label,
  run,
  children,
}: {
  system: number;
  place: OrbitPlacement | null;
  children: (paste: PasteControl) => ReactNode;
} & Pick<PasteControl, "label" | "run">) {
  const read = usePasteCheck(system, place);
  const check = valueOf(read);
  const names = useWarningNames();
  const refusal = check?.refusal ? messageText(check.refusal) : null;
  const warnings = refusal === null ? (check?.warnings ?? []) : [];
  return children({
    label,
    disabled: read.kind === "waiting" || refusal !== null,
    title:
      read.kind === "failed"
        ? read.message
        : (refusal ?? (warnings.length > 0 ? warningLines(warnings, names).join("\n") : undefined)),
    here: false,
    warning: warningLine(warnings, names),
    run,
  });
}

/** The menus' Paste. One that warns says the first warning under its label. */
export function PasteItem({
  system,
  at,
  className,
}: {
  system: number;
  at?: OrbitPlacement | null;
  className?: string;
}) {
  const t = useT();
  return (
    <PasteOffer system={system} at={at}>
      {({ label, disabled, title, warning, run }) => (
        <MenuItem
          className={[className, warning !== null && "hinted"].filter(Boolean).join(" ")}
          disabled={disabled}
          title={title}
          shortcut={PASTE_KEY}
          run={run}
        >
          {label}
          {warning !== null && (
            <span className="warn">{t("overlays.menu.warning_line", { line: warning })}</span>
          )}
        </MenuItem>
      )}
    </PasteOffer>
  );
}

/**
 * Cut, on a body of the selection. It stays disabled while the core is asked where the selection
 * may go, and says why when the core refuses it. Where that couldn't be read, opening the menu
 * asks again.
 */
export function CutItem({ system }: { system: number }) {
  const selection = useSceneStore((s) => s.bodySelection);
  const selectionTargets = usePlanetMoveStore((s) => s.selectionTargets);
  const cutSelection = usePlanetMoveStore((s) => s.cutSelection);
  const read = useDetailsStore((s) => s.details.get(system));
  const availability = cutAvailability(selection, selectionTargets);
  const planets = useMovedPlanets(cutPlanets(selection, selectionTargets, read));
  useEffect(() => {
    const moves = usePlanetMoveStore.getState();
    if (moves.selectionTargets.kind === "failed") moves.followSelection();
  }, []);
  if (availability.kind === "none" || selection === null) return null;
  return (
    <MenuItem
      disabled={availability.kind !== "ready"}
      title={cutBlocked(availability)}
      shortcut={CUT_KEY}
      run={cutSelection}
    >
      {cutLabel(planets)}
    </MenuItem>
  );
}

/** Copy, on a body of the selection, on a document that takes new bodies. */
export function CopyItem({ system }: { system: number }) {
  const selection = useSceneStore((s) => s.bodySelection);
  const copySelection = usePlanetMoveStore((s) => s.copySelection);
  const read = useDetailsStore((s) => s.details.get(system));
  const copies = useFileSessionStore((s) => documentCapabilities(s).add_bodies);
  const parentOf = (id: number) => read?.planets.find((p) => p.id === id)?.parent ?? null;
  const planets = useMovedPlanets(movingBodies(selection?.ids ?? [], parentOf));
  if (!copies || selection === null) return null;
  return (
    <MenuItem shortcut={COPY_KEY} run={copySelection}>
      {copyLabel(planets)}
    </MenuItem>
  );
}
