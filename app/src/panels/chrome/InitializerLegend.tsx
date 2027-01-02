import { useEffect, useRef, useState, type RefObject } from "react";
import type { MessageKey } from "../../lib/i18n";
import { groupInitializers, modRefs } from "../../lib/initializer/initializerGroups";
import {
  INITIALIZER_SEARCH_MIN,
  initializerLabel,
  legendGroups,
  type InitializerCount,
} from "../../lib/initializer/initializerLabels";
import { valueOf } from "../../lib/read";
import { searchText } from "../../lib/text";
import { useGameDataStore } from "../../store/gameDataStore";
import { useT, useTextMemo } from "../../store/app/languageStore";
import { useMapChromeStore } from "../../store/mapChromeStore";
import { FilterField } from "../parts";
import { ESCAPE } from "../keys";
import { usePlacedBeside } from "../overlays/usePlacedBeside";
import { useOutsidePress } from "../useOutsidePress";
import "./chrome.css";
import type { Pressed } from "./layerState";
import { EyeRow } from "./Menu";
import { ReadLine } from "../ReadLine";
import { requestRegistry } from "../../store/gameData/registryReads";
import "../panels.css";

/** What the legend flyout and the chevron that opens it are called. */
export const LEGEND_LABEL: MessageKey = "chrome.legend.label";

/** The gap the flyout keeps from the menu it stands beside. */
const FLYOUT_GAP = 6;

/** The Layers menu, which the flyout never covers. */
const MENU = ".menu-pop";

function KeyRow({ count, hidden }: { count: InitializerCount; hidden: boolean }) {
  const toggleInitializer = useMapChromeStore((s) => s.toggleInitializer);
  return (
    <EyeRow
      className="menu-item sub"
      pressed={!hidden}
      onClick={() => toggleInitializer(count.key)}
    >
      <span className="muted">{initializerLabel(count.key)}</span>
      <span className="count">{count.count}</span>
    </EyeRow>
  );
}

/** One game-data group: its eye hides every key under it, or shows them all once they all are. */
function GroupRow({ label, keys }: { label: string; keys: string[] }) {
  const hidden = useMapChromeStore((s) => s.hiddenInitializers);
  const toggleInitializers = useMapChromeStore((s) => s.toggleInitializers);
  const shown = keys.filter((key) => !hidden.has(key)).length;
  const pressed: Pressed = shown === keys.length ? "true" : shown === 0 ? "false" : "mixed";
  return (
    <EyeRow pressed={pressed} onClick={() => toggleInitializers(keys)}>
      <span>{label}</span>
      <span className="count">{keys.length}</span>
    </EyeRow>
  );
}

/**
 * The initializers legend, beside the menu rather than in it: every key in the document with
 * its count, each hiding the label of the systems that carry it and dimming their stars.
 * Grouped as the loaded game data groups them, flat and most used first without it, and
 * searchable once it outgrows the flyout.
 */
export function InitializerLegend({
  counts,
  anchor,
  onClose,
}: {
  counts: InitializerCount[];
  anchor: RefObject<HTMLDivElement | null>;
  onClose: () => void;
}) {
  const t = useT();
  const hidden = useMapChromeStore((s) => s.hiddenInitializers);
  const showAllInitializers = useMapChromeStore((s) => s.showAllInitializers);
  const hideAllInitializers = useMapChromeStore((s) => s.hideAllInitializers);
  const read = useGameDataStore((s) => s.initializers);
  const initializers = valueOf(read);
  const summary = useGameDataStore((s) => s.summary);
  const [query, setQuery] = useState("");
  const self = useRef<HTMLDivElement>(null);
  const placed = usePlacedBeside(
    anchor,
    self,
    () => {
      const row = anchor.current;
      if (row === null) return null;
      const menu = row.closest(MENU) ?? row;
      return { rect: menu.getBoundingClientRect(), top: row.getBoundingClientRect().top };
    },
    { overlap: -FLYOUT_GAP, scroller: () => anchor.current?.closest(".menu-body") ?? null },
  );
  const style =
    placed === null
      ? { left: 0, top: 0, visibility: "hidden" as const }
      : { left: placed.left, top: placed.top };

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key !== ESCAPE) return;
      e.preventDefault();
      e.stopImmediatePropagation();
      onClose();
    };
    window.addEventListener("keydown", onKey, { capture: true });
    return () => window.removeEventListener("keydown", onKey, { capture: true });
  }, [onClose]);
  useOutsidePress(true, onClose, self, anchor);

  const groups = useTextMemo(
    () =>
      initializers === null
        ? []
        : legendGroups(counts, groupInitializers(initializers, modRefs(summary?.mods ?? []))),
    [counts, initializers, summary],
  );

  const needle = searchText(query.trim());
  const matches = (c: InitializerCount) => searchText(initializerLabel(c.key)).includes(needle);
  const random = counts.find((c) => c.key === "");
  const named = counts.filter((c) => c.key !== "");
  const flat = needle === "" ? named : named.filter(matches);
  const grouped = needle === "" && groups.length > 0;
  return (
    <div
      className="menu-flyout pop-surface"
      role="dialog"
      aria-label={t(LEGEND_LABEL)}
      style={style}
      ref={self}
    >
      {counts.length > INITIALIZER_SEARCH_MIN && (
        <FilterField
          label={t("chrome.legend.filter", { n: counts.length })}
          value={query}
          onChange={setQuery}
        />
      )}
      {read.kind === "failed" && (
        <ReadLine
          read={read}
          waiting=""
          className="menu-note muted"
          onRetry={() => requestRegistry("initializers")}
        />
      )}
      <div className="menu-list">
        {random && matches(random) && <KeyRow count={random} hidden={hidden.has("")} />}
        {grouped
          ? groups.map((group) => (
              <div key={group.id}>
                <GroupRow label={group.label} keys={group.rows.map((row) => row.key)} />
                {group.rows.map((row) => (
                  <KeyRow key={row.key} count={row} hidden={hidden.has(row.key)} />
                ))}
              </div>
            ))
          : flat.map((count) => (
              <KeyRow key={count.key} count={count} hidden={hidden.has(count.key)} />
            ))}
      </div>
      <button type="button" role="menuitem" className="menu-item sub" onClick={showAllInitializers}>
        <span className="muted">{t("chrome.legend.show_all")}</span>
      </button>
      <button
        type="button"
        role="menuitem"
        className="menu-item sub"
        onClick={() => hideAllInitializers(counts.map((c) => c.key))}
      >
        <span className="muted">{t("chrome.legend.hide_all")}</span>
      </button>
    </div>
  );
}
