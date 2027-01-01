import { useEffect, useRef, useState } from "react";
import { errorMessage } from "../../api/ipc";
import { pinnedEntry, type WatchEntry } from "../../lib/watchlist";
import { useEditorStore } from "../../store/editorStore";
import type { DocumentKind } from "../../generated/DocumentKind";
import { useFileSessionStore } from "../../store/fileSessionStore";
import { useGalaxyStore } from "../../store/galaxyStore";
import { useGameDataStore } from "../../store/gameDataStore";
import { useWatchlistStore } from "../../store/galaxy/watchlistStore";
import { precursorNames, searchesPrecursors } from "../../lib/empires/empirePrecursors";
import { useEmpirePrecursors } from "../../store/empires/empirePrecursorStore";
import { useOpenedPrecursors } from "../../store/precursors";
import type { MessageKey } from "../../lib/i18n";
import { shortcutLabel } from "../../lib/keys";
import { Icon } from "../parts";
import { useNamed } from "../useNamed";
import { useOutsidePress } from "../useOutsidePress";
import { RowIcon, StarTypeIcon } from "./icons";
import { buildRows, precursorRow, type Hits, type Row } from "./searchRows";
import { usePartRows } from "./partRows";
import { PinnedRows, PinToggle } from "./Pins";
import { nextPrefix, paletteRowId, parseQuery, prefixLabel, sublineKeys } from "./query";
import "./search.css";
import { paletteHint, paletteKey } from "../paletteKeys";
import { useT } from "../../store/app/languageStore";

export const SEARCH_INPUT_ID = "system-search";
const DEBOUNCE_MS = 120;
const LIMIT = 20;
const NO_PINS: readonly WatchEntry[] = [];

/** Why the search for `text` failed, so a backend failure is not read as no results. */
interface Failure {
  text: string;
  message: string;
}

/** Lets the palette open out past the field without leaving the window. */
function fitToWindow(el: HTMLDivElement | null) {
  if (el) el.style.maxWidth = `${window.innerWidth - el.getBoundingClientRect().left - 8}px`;
}

/** Find anything the document names; nothing to search without one. */
export function Search() {
  const ready = useFileSessionStore((s) => s.status === "ready");
  return ready ? <SearchPanel /> : null;
}

function SearchGlyph() {
  return (
    <svg
      className="search-glyph"
      viewBox="0 0 16 16"
      width="14"
      height="14"
      aria-hidden="true"
      focusable="false"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.6"
      strokeLinecap="round"
    >
      <circle cx="7" cy="7" r="4.5" />
      <path d="M10.4 10.4 14 14" />
    </svg>
  );
}

/** What the field can find, in the words of each document kind. */
const PLACEHOLDER: Record<DocumentKind, MessageKey> = {
  save: "browser.search.placeholder_save",
  scenario: "browser.search.placeholder_scenario",
};

function SearchPanel() {
  const t = useT();
  const kind = useFileSessionStore((s) => s.kind);
  const recent = useEditorStore((s) => s.recentHits);
  const ringed = useEditorStore((s) => s.searchRings.length);
  const systems = useGalaxyStore((s) => s.systems);
  const names = useGameDataStore((s) => s.names);
  const countries = useGalaxyStore((s) => s.countries);
  const regions = useOpenedPrecursors();
  const [query, setQuery] = useState("");
  const [hits, setHits] = useState<Hits>({ text: "", items: [] });
  const [failed, setFailed] = useState<Failure | null>(null);
  const [open, setOpen] = useState(false);
  const [active, setActive] = useState(0);
  const input = useRef<HTMLInputElement>(null);
  const box = useRef<HTMLDivElement>(null);
  const latest = useRef(0);

  const parsed = parseQuery(query);
  const { text } = parsed;
  const entries = useWatchlistStore((s) => s.entries);
  const pinned = text !== "" && pinnedEntry(entries, text) !== undefined;

  useOutsidePress(open, () => setOpen(false), box);

  useEffect(() => {
    const seq = ++latest.current;
    if (text === "" || !open) {
      useEditorStore.getState().clearSearch();
      return;
    }
    const timer = setTimeout(() => {
      useEditorStore
        .getState()
        .runSearch(text, LIMIT)
        .then((result) => {
          if (result === null || seq !== latest.current) return;
          setHits({ text, items: result.hits });
          setFailed(null);
          setActive(0);
          void useGameDataStore
            .getState()
            .resolveNames(
              result.hits.flatMap((h) => (h.owner === null ? [h.name] : [h.name, h.owner])),
            );
        })
        .catch((e: unknown) => {
          if (seq !== latest.current) return;
          setHits({ text, items: [] });
          setFailed({ text, message: errorMessage(e) });
        });
    }, DEBOUNCE_MS);
    return () => clearTimeout(timer);
  }, [text, open]);

  const searching =
    text !== "" &&
    (parsed.kind === null || parsed.kind === "country") &&
    searchesPrecursors(text, regions);
  const precursors = useEmpirePrecursors(searching);
  const parts = usePartRows(parsed);
  const held =
    searching && precursors !== null
      ? precursors.empires.map((empire) => precursorRow(empire, countries, precursorNames(regions)))
      : [];
  useNamed(sublineKeys([...hits.items, ...recent]));
  const rows = buildRows(parsed, hits, recent, { systems, names }, [...parts, ...held]);
  const failure = failed !== null && failed.text === text ? failed.message : null;

  const pins = text === "" ? entries : NO_PINS;
  const total = pins.length + rows.length;
  const at = Math.min(active, total - 1);
  const pinAt = at >= 0 && at < pins.length ? pins[at] : undefined;
  const current = at >= pins.length ? rows[at - pins.length] : undefined;
  const shown = open && (total > 0 || failure !== null);

  const close = () => {
    useEditorStore.getState().clearSearch();
    setQuery("");
    setHits({ text: "", items: [] });
    setOpen(false);
    input.current?.blur();
  };

  const run = (entry: WatchEntry) => {
    setQuery(entry.query);
    setActive(0);
  };

  const take = (row: Row | undefined, add: boolean) => {
    if (!row) return;
    useEditorStore.getState().clearSearch();
    row.activate(add);
    if (!add) close();
  };

  const findKey = shortcutLabel("focusSearch");
  const wide = open || query !== "";
  const placeholder = t(kind === null ? "browser.search.placeholder" : PLACEHOLDER[kind]);
  const hints =
    text === ""
      ? [
          paletteHint("go", pinAt ? "browser.search.hint_run" : "browser.search.hint_go"),
          ...(pins.length > 0 ? [paletteHint("unpin", "browser.search.hint_unpin")] : []),
          paletteHint("close", "browser.search.hint_close"),
        ]
      : [
          paletteHint("go", "browser.search.hint_go"),
          paletteHint("select", "browser.search.hint_select"),
          paletteHint("pin", pinned ? "browser.search.hint_unpin" : "browser.search.hint_pin"),
          paletteHint("close", "browser.search.hint_close"),
        ];
  const classes = ["search"];
  if (wide) classes.push("wide");
  if (text !== "") classes.push("has-pin");

  return (
    <div className={classes.join(" ")} ref={box}>
      <SearchGlyph />
      {!wide && (
        <kbd className="search-key" aria-hidden="true">
          {findKey}
        </kbd>
      )}
      <input
        id={SEARCH_INPUT_ID}
        ref={input}
        type="search"
        className="palette-field"
        placeholder={wide ? placeholder : ""}
        aria-label={t("browser.search.label")}
        title={wide ? t("browser.search.tab_hint") : t("browser.search.titled", { key: findKey })}
        value={query}
        autoComplete="off"
        role="combobox"
        aria-expanded={shown}
        aria-controls="search-palette"
        aria-activedescendant={shown && at >= 0 ? paletteRowId(at) : undefined}
        onFocus={() => {
          setOpen(true);
          setActive(0);
        }}
        onBlur={(e) => {
          if (!box.current?.contains(e.relatedTarget as Node | null)) setOpen(false);
        }}
        onChange={(e) => {
          setQuery(e.currentTarget.value);
          setActive(0);
          setOpen(true);
        }}
        onKeyDown={(e) => {
          const key = paletteKey(e);
          if (key === "pin") {
            e.preventDefault();
            useWatchlistStore.getState().togglePin(text);
          } else if (key === "go" || key === "select") {
            e.preventDefault();
            if (pinAt) run(pinAt);
            else take(current, key === "select");
          } else if (key === "unpin" && pinAt && (e.key === "Delete" || query === "")) {
            e.preventDefault();
            useWatchlistStore.getState().unpin(pinAt.query);
          } else if (key === "down") {
            e.preventDefault();
            setActive(Math.max(Math.min(at + 1, total - 1), 0));
          } else if (key === "up") {
            e.preventDefault();
            setActive(Math.max(at - 1, 0));
          } else if (key === "kind" && query !== "") {
            e.preventDefault();
            setQuery(nextPrefix(query));
            setActive(0);
          } else if (key === "close") {
            close();
          }
        }}
      />
      {query !== "" && (
        <span className="search-trail">
          {text !== "" && <PinToggle text={text} />}
          <button
            type="button"
            className="search-clear"
            aria-label={t("browser.search.clear")}
            title={t("browser.search.clear")}
            tabIndex={-1}
            onMouseDown={(e) => e.preventDefault()}
            onClick={() => {
              setQuery("");
              setActive(0);
            }}
          >
            ×
          </button>
        </span>
      )}
      {shown && (
        <div className="palette" id="search-palette" ref={fitToWindow}>
          {failure !== null && (
            <div className="palette-error warn" role="alert">
              {t("browser.search.failed", { message: failure })}
            </div>
          )}
          <ul className="palette-rows" role="listbox" aria-label={prefixLabel(parsed)}>
            {pins.length > 0 && (
              <PinnedRows active={pinAt ? at : -1} onHover={setActive} onRun={run} />
            )}
            {rows.map((row, i) => (
              <li key={row.key}>
                {row.group !== rows[i - 1]?.group && (
                  <div className="palette-group">
                    <span>{row.group}</span>
                    {i === 0 && ringed > 0 && (
                      <span className="palette-group-count">
                        {t("browser.search.ringed", { n: ringed })}
                      </span>
                    )}
                  </div>
                )}
                <div
                  id={paletteRowId(pins.length + i)}
                  role="option"
                  aria-selected={row === current}
                  className={row === current ? "palette-row active" : "palette-row"}
                  onMouseEnter={() => setActive(pins.length + i)}
                  onMouseDown={(e) => {
                    e.preventDefault();
                    take(row, e.shiftKey);
                  }}
                >
                  {row.picture !== undefined ? (
                    <Icon className="palette-picture" keys={[row.picture]} />
                  ) : row.starClass === undefined ? (
                    <RowIcon kind={row.icon} />
                  ) : (
                    <StarTypeIcon starClass={row.starClass} />
                  )}
                  <span className="palette-name">{row.name()}</span>
                  <span className="palette-sub">{row.subline}</span>
                </div>
              </li>
            ))}
          </ul>
          <div className="palette-foot">
            {hints.map((hint) => (
              <span key={hint}>{hint}</span>
            ))}
          </div>
        </div>
      )}
    </div>
  );
}
