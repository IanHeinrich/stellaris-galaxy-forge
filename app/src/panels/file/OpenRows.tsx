import { useEffect, useState, type MouseEvent, type RefObject } from "react";
import {
  recentLine,
  recentTitle,
  type CampaignRow,
  type LatestRow,
  type RecentRow,
  type Row,
  type SaveRow,
  type ScenarioRow,
  type Section,
} from "../../lib/openRows";
import { DOCUMENT_KINDS } from "../../lib/documentKinds";
import type { MessageKey } from "../../lib/i18n";
import { CLOUD_TITLE } from "../../lib/sessionCopy";
import { useOpenScreenStore } from "../../store/file/openScreenStore";
import { Twisty } from "../Twisty";
import type { SaveMeta } from "../../generated/SaveMeta";
import type { ScenarioListing } from "../../generated/ScenarioListing";
import { saveFlagKey } from "../../lib/empires/flagKey";
import { SCENARIO_FOR_PAINT, SCENARIO_PLAIN } from "../../lib/scenario/paintCopy";
import { formatSize, formatWhen, savedAgo } from "../../lib/text";
import { useGameDataStore } from "../../store/gameDataStore";
import { useT } from "../../store/app/languageStore";
import { useTextureUrl } from "../useTextureUrl";
import { useForPaint } from "./useForPaint";
import { messageText } from "../../lib/i18n";

export const IRONMAN_TITLE: MessageKey = "file.open_rows.ironman_title";

/** The empire's own colour, when game data knows the key the header names. */
function EmpireDot({ meta }: { meta: SaveMeta | null }) {
  const mapColors = useGameDataStore((s) => s.mapColors);
  const color = meta?.color ? mapColors.get(meta.color)?.flag : undefined;
  if (!color) return null;
  return <span className="swatch dot" style={{ background: color }} />;
}

/** The empire's flag once game data has drawn it, its colour until then. */
export function EmpireMark({ meta, size }: { meta: SaveMeta | null; size: "row" | "large" }) {
  const key = saveFlagKey(meta);
  const url = useTextureUrl(key === null ? [] : [key]);
  if (url === undefined) return <EmpireDot meta={meta} />;
  return <img className={`empire-flag ${size}`} src={url} alt="" />;
}

/** A scenario row's tag: for Paint a Galaxy or plain, when that can be told. */
function PaintTag({
  path,
  listings,
}: {
  path: string;
  listings: readonly ScenarioListing[] | null;
}) {
  const t = useT();
  const forPaint = useForPaint(path, listings);
  if (forPaint === null) return null;
  const copy = forPaint ? SCENARIO_FOR_PAINT : SCENARIO_PLAIN;
  return (
    <span className="flag" title={t(copy.line)}>
      {t(copy.tag)}
    </span>
  );
}

function CloudFlag({ cloud }: { cloud: boolean }) {
  const t = useT();
  if (!cloud) return null;
  return (
    <span className="flag" title={t(CLOUD_TITLE)}>
      ☁
    </span>
  );
}

function IronmanFlag({ ironman }: { ironman: boolean }) {
  const t = useT();
  if (!ironman) return null;
  return (
    <span className="flag" title={t(IRONMAN_TITLE)}>
      ⚿
    </span>
  );
}

function RecentRowLine({ row, onForget }: { row: RecentRow; onForget: () => void }) {
  const t = useT();
  const scenarios = useOpenScreenStore((s) => s.scenarios);
  return (
    <>
      <span className="open-main">
        <span className={row.missing ? "open-title gone" : "open-title"}>
          <span className="flag kind">{DOCUMENT_KINDS[row.doc.kind].label.toUpperCase()}</span>
          {recentTitle(row.doc)}
          {row.doc.kind === "scenario" && <PaintTag path={row.doc.path} listings={scenarios} />}
        </span>
        <span className="open-sub">{recentLine(row.doc) || row.doc.path}</span>
      </span>
      <span className="open-side">
        {row.missing ? (
          <span className="warn">{t("file.open_rows.not_found")}</span>
        ) : (
          formatWhen(row.doc.openedAt / 1000)
        )}
      </span>
      {row.missing && (
        <button
          type="button"
          className="ghost"
          tabIndex={-1}
          title={t("file.open_rows.forget_title")}
          onMouseDown={(e) => {
            e.preventDefault();
            e.stopPropagation();
            onForget();
          }}
        >
          {t("file.open_rows.forget")}
        </button>
      )}
    </>
  );
}

function CampaignRowLine({ row }: { row: CampaignRow }) {
  const t = useT();
  return (
    <>
      <span className="open-main">
        <span className="open-title">
          <Twisty open={row.expanded} />
          <EmpireMark meta={row.campaign.meta} size="row" />
          {row.empire}
          <CloudFlag cloud={row.campaign.cloud} />
        </span>
        <span className="open-sub">
          {row.subtitle}
          {row.error && <span className="warn"> · {row.error}</span>}
        </span>
      </span>
      <span className="open-side">
        {row.loading ? t("file.open_rows.reading") : row.count}
        <span>{formatWhen(row.campaign.newest)}</span>
      </span>
    </>
  );
}

const MINUTE_MS = 60_000;

/** The clock in seconds, read again each minute while the component stays mounted. */
function useMinuteClock(): number {
  const [now, setNow] = useState(() => Date.now() / 1000);
  useEffect(() => {
    const timer = setInterval(() => setNow(Date.now() / 1000), MINUTE_MS);
    return () => clearInterval(timer);
  }, []);
  return now;
}

/** The All tab's card: the newest save, how long ago it was saved, and its own Open. */
function LatestCard({ row, onOpen }: { row: LatestRow; onOpen?: (path: string) => void }) {
  const t = useT();
  const now = useMinuteClock();
  return (
    <>
      <span className="open-main">
        <span className="open-latest-head">
          {t("file.open_rows.latest_head", { ago: savedAgo(row.modified, now) })}
        </span>
        <span className="open-title">
          <EmpireMark meta={row.campaign.meta} size="row" />
          {row.empire}
          <CloudFlag cloud={row.campaign.cloud} />
          <IronmanFlag ironman={row.campaign.meta?.ironman ?? false} />
        </span>
        <span className="open-sub">{row.subtitle}</span>
      </span>
      <button
        type="button"
        className="primary"
        tabIndex={-1}
        onMouseDown={(e) => {
          e.preventDefault();
          e.stopPropagation();
        }}
        onClick={() => onOpen?.(row.path)}
      >
        {t("file.open_rows.open")}
      </button>
    </>
  );
}

function SaveRowLine({ row }: { row: SaveRow }) {
  const t = useT();
  return (
    <>
      <span className="open-main">
        <span className="open-title">
          <span className="open-date">{row.title}</span>
          {row.autosave && <span className="flag">{t("file.open_rows.autosave")}</span>}
          <CloudFlag cloud={row.file.cloud} />
          <IronmanFlag ironman={row.file.meta?.ironman ?? false} />
        </span>
        {row.sub && <span className="open-sub open-date">{row.sub}</span>}
      </span>
      <span className="open-side">{formatWhen(row.file.modified)}</span>
    </>
  );
}

function ScenarioRowLine({ row }: { row: ScenarioRow }) {
  const t = useT();
  const { listing } = row;
  return (
    <>
      <span className="open-main">
        <span className="open-title">
          {listing.name}
          <PaintTag path={listing.path} listings={[listing]} />
          {!listing.enabled && listing.source === "mod" && (
            <span className="flag" title={t("file.open_rows.not_in_playset_title")}>
              {t("file.open_rows.not_in_playset")}
            </span>
          )}
        </span>
        <span className="open-sub">
          {row.subtitle}
          {listing.shadowed_by && (
            <span className="warn">
              {" · "}
              {t("file.open_rows.overridden_by", { name: listing.shadowed_by })}
            </span>
          )}
          {listing.error && <span className="warn"> · {messageText(listing.error)}</span>}
        </span>
      </span>
      <span className="open-side">
        {formatSize(listing.size)}
        <span>{formatWhen(listing.modified)}</span>
      </span>
    </>
  );
}

export function RowLine({
  row,
  onForget,
  onOpen,
}: {
  row: Row;
  onForget: (path: string) => void;
  onOpen?: (path: string) => void;
}) {
  switch (row.kind) {
    case "latest":
      return <LatestCard row={row} onOpen={onOpen} />;
    case "recent":
      return <RecentRowLine row={row} onForget={() => onForget(row.doc.path)} />;
    case "campaign":
      return <CampaignRowLine row={row} />;
    case "save":
      return <SaveRowLine row={row} />;
    case "scenario":
      return <ScenarioRowLine row={row} />;
    default:
      return row satisfies never;
  }
}

/** The path a row opens, for the busy state and any error it reports. */
function rowPath(row: Row): string | null {
  switch (row.kind) {
    case "recent":
      return row.doc.path;
    case "save":
      return row.file.path;
    case "latest":
      return row.path;
    case "scenario":
      return row.listing.path;
    case "campaign":
      return null;
    default:
      return row satisfies never;
  }
}

function rowTitle(row: Row): string | undefined {
  if (row.kind === "scenario" && row.listing.error) return messageText(row.listing.error);
  return rowPath(row) ?? undefined;
}

export function SectionRows({
  section,
  current,
  busy,
  rowError,
  rows,
  onPress,
  onForget,
  onOpen,
  onClear,
  onShowAll,
}: {
  section: Section;
  current: Row | undefined;
  busy: string | null;
  rowError: { path: string; message: string } | null;
  rows: RefObject<Map<string, HTMLDivElement>>;
  onPress: (row: Row, e: MouseEvent) => void;
  onForget: (path: string) => void;
  onOpen: (path: string) => void;
  onClear: () => void;
  onShowAll: () => void;
}) {
  const t = useT();
  return (
    <section className="open-section">
      {section.id !== "latest" && (
        <div className="open-heading">
          {section.label}
          {section.id === "recent" && section.rows.length > 0 && (
            <button
              type="button"
              className="ghost"
              title={t("file.open_rows.clear_title")}
              onMouseDown={(e) => e.preventDefault()}
              onClick={onClear}
            >
              {t("file.open_rows.clear")}
            </button>
          )}
        </div>
      )}
      {section.note && <div className="open-note">{section.note}</div>}
      {section.notices.map((notice, i) => (
        <div key={`${i}:${messageText(notice)}`} className="open-note warn">
          {messageText(notice)}
        </div>
      ))}
      {section.rows.map((row, i) => {
        const path = rowPath(row);
        const opening = path !== null && path === busy;
        const error = path !== null && rowError?.path === path ? rowError.message : null;
        const group = row.kind === "scenario" ? row.group : null;
        const before = section.rows[i - 1];
        const shownGroup =
          group !== null && group !== (before?.kind === "scenario" ? before.group : null);
        const classes = ["open-row", `open-${row.kind}`];
        if (row === current) classes.push("active");
        if (opening) classes.push("busy");
        if (row.kind === "scenario" && row.disabled) classes.push("disabled");
        if (row.kind === "scenario" && row.listing.shadowed_by) classes.push("shadowed");
        return (
          <div key={row.key} className={row.kind === "save" ? "open-nested" : undefined}>
            {shownGroup && <div className="open-group">{group}</div>}
            <div
              id={`open-row-${row.key}`}
              ref={(el) => {
                if (el) rows.current.set(row.key, el);
                return () => {
                  rows.current.delete(row.key);
                };
              }}
              role="option"
              aria-selected={row === current}
              aria-disabled={row.kind === "scenario" && row.disabled}
              className={classes.join(" ")}
              title={rowTitle(row)}
              onMouseDown={(e) => {
                e.preventDefault();
                onPress(row, e);
              }}
            >
              <RowLine row={row} onForget={onForget} onOpen={onOpen} />
              {error && <div className="open-row-error">{error}</div>}
            </div>
          </div>
        );
      })}
      {section.more !== undefined && (
        <button
          type="button"
          className="link open-more"
          onMouseDown={(e) => e.preventDefault()}
          onClick={onShowAll}
        >
          {t("file.open_rows.show_all", { n: section.count })}
        </button>
      )}
    </section>
  );
}
