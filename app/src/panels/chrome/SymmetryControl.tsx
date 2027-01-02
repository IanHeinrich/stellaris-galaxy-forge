import type { FocusEvent, KeyboardEvent, ReactNode } from "react";
import type { Pt } from "../../lib/geometry/pt";
import { guideLines, images, type Symmetry } from "../../lib/geometry/symmetry";
import { messageText } from "../../lib/i18n";
import { shortcutLabel } from "../../lib/keys";
import { useT } from "../../store/app/languageStore";
import { useToolStore } from "../../store/toolStore";
import { Glyph } from "../Glyph";
import { HelpLink } from "../HelpLink";
import { ESCAPE } from "../keys";
import { outsidePressRef } from "../useOutsidePress";
import { choiceOf, MIRRORS, ROTATIONS, SYMMETRY_OFF, type SymmetryChoice } from "./symmetryChoices";
import { radioStep } from "./tools/radioStep";
import "./chrome.css";
import "./tools/tools.css";

function focusButton(from: HTMLElement): void {
  from.closest(".symmetry-control")?.querySelector<HTMLElement>(".symmetry-toggle")?.focus();
}

/** Arrow keys walk the flyout's choices in reading order, Home and End jump to its ends. */
function onMenuKey(e: KeyboardEvent<HTMLDivElement>, close: () => void): void {
  if (e.key === ESCAPE) {
    e.preventDefault();
    e.stopPropagation();
    focusButton(e.currentTarget);
    close();
    return;
  }
  const items = [...e.currentTarget.querySelectorAll<HTMLElement>('[role="menuitemradio"]')];
  const to = radioStep(e, items.indexOf(document.activeElement as HTMLElement), items.length);
  if (to === null) return;
  e.preventDefault();
  e.stopPropagation();
  items[to].focus();
}

/** The mark a choice's picture copies, off the lines it is copied across. */
const MARK: Pt = { x: 5, y: 2.6 };

/** What a choice does to one system: its copies about the centre, and the lines between them. */
function Copies({ symmetry }: { symmetry: Symmetry }) {
  return (
    <g transform="translate(8 8)">
      {guideLines(symmetry, 7.5).map(([a, b], i) => (
        <path key={i} opacity="0.6" strokeWidth="1" d={`M${a.x} ${a.y}L${b.x} ${b.y}`} />
      ))}
      {images(MARK, symmetry).map((p, i) => (
        <circle key={i} cx={p.x} cy={p.y} r="1.7" fill="currentColor" stroke="none" />
      ))}
    </g>
  );
}

/** A ring struck through: no symmetry. */
function OffMark() {
  return (
    <>
      <circle cx="8" cy="8" r="5.4" />
      <path d="M4.2 11.8l7.6-7.6" />
    </>
  );
}

function SymmetryPicture({ symmetry }: { symmetry: Symmetry }) {
  return (
    <Glyph className="symmetry-picture" size={20}>
      {symmetry.kind === "off" ? <OffMark /> : <Copies symmetry={symmetry} />}
    </Glyph>
  );
}

function Choice({ choice, current }: { choice: SymmetryChoice; current: Symmetry }) {
  useT();
  const setSymmetry = useToolStore((s) => s.setSymmetry);
  const setMenu = useToolStore((s) => s.setSymmetryMenu);
  const checked = choiceOf(current).value === choice.value;
  return (
    <button
      type="button"
      role="menuitemradio"
      aria-checked={checked}
      aria-label={messageText(choice.label)}
      title={messageText(choice.label)}
      autoFocus={checked}
      onClick={(e) => {
        setSymmetry(choice.symmetry);
        focusButton(e.currentTarget);
        setMenu(false);
      }}
    >
      <SymmetryPicture symmetry={choice.symmetry} />
      {messageText(choice.short)}
    </button>
  );
}

function Row({ label, children }: { label?: string; children: ReactNode }) {
  return (
    <div className="symmetry-row segmented">
      {label && <span className="symmetry-row-label">{label}</span>}
      {children}
    </div>
  );
}

/** The global symmetry: the button opens the flyout that picks it, and Shift+M turns it off and back on. */
export function SymmetryControl() {
  const t = useT();
  const symmetry = useToolStore((s) => s.symmetry);
  const last = useToolStore((s) => s.lastSymmetry);
  const open = useToolStore((s) => s.symmetryMenu);
  const setMenu = useToolStore((s) => s.setSymmetryMenu);
  const on = symmetry.kind !== "off";
  const choice = choiceOf(on ? symmetry : last);
  const close = () => setMenu(false);
  const pressOutside = outsidePressRef(close, (menu) => menu.closest(".symmetry-control"));
  const key = shortcutLabel("toggleSymmetry");
  const onBlur = (e: FocusEvent<HTMLDivElement>) => {
    if (!e.currentTarget.contains(e.relatedTarget as Node | null)) close();
  };
  return (
    <div className="symmetry-control" onBlur={onBlur}>
      <button
        type="button"
        className="icon symmetry-toggle"
        aria-pressed={on}
        aria-label={t("chrome.symmetry.title")}
        aria-haspopup="menu"
        aria-expanded={open}
        title={
          on
            ? t("chrome.symmetry.on_titled", { choice: messageText(choice.label), key })
            : t("chrome.symmetry.off_titled", { choice: messageText(choice.inline), key })
        }
        onClick={() => setMenu(!open)}
        onKeyDown={(e) => {
          if (e.key === "ArrowRight" || e.key === "ArrowDown") {
            e.preventDefault();
            setMenu(true);
          }
        }}
      >
        <Glyph className="rail-icon" size={14}>
          <path d="M8 1.5v13M1.5 8h13M3.4 3.4l9.2 9.2M12.6 3.4l-9.2 9.2" />
        </Glyph>
        {on && <span className="symmetry-badge">{messageText(choice.short)}</span>}
      </button>
      {open && (
        <div
          className="symmetry-menu"
          role="menu"
          aria-label={t("chrome.symmetry.title")}
          ref={pressOutside}
          onKeyDown={(e) => onMenuKey(e, close)}
        >
          <Row>
            <Choice choice={SYMMETRY_OFF} current={symmetry} />
          </Row>
          <Row label={t("chrome.symmetry.mirror")}>
            {MIRRORS.map((c) => (
              <Choice key={c.value} choice={c} current={symmetry} />
            ))}
          </Row>
          <Row label={t("chrome.symmetry.rotate")}>
            {ROTATIONS.map((c) => (
              <Choice key={c.value} choice={c} current={symmetry} />
            ))}
          </Row>
          <HelpLink place="symmetry" topic={t("chrome.symmetry.title")} />
        </div>
      )}
    </div>
  );
}
