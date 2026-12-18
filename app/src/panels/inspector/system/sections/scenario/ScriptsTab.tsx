import { useEffect, useMemo, useState } from "react";
import type { ReferenceVia } from "../../../../../generated/ReferenceVia";
import type { ScriptRow } from "../../../../../generated/ScriptRow";
import type { ScriptRowKind } from "../../../../../generated/ScriptRowKind";
import type { ScriptSite } from "../../../../../generated/ScriptSite";
import type { ScriptTiming } from "../../../../../generated/ScriptTiming";
import type { MessageKey } from "../../../../../lib/i18n";
import { useScriptsStore } from "../../../../../store/scriptsStore";
import { useT } from "../../../../../store/languageStore";
import { Twisty } from "../../../../Twisty";
import { Chip, FILTER_MIN, FilterField } from "../../../../parts";
import { Empty, MoreButton } from "../../../parts";
import { ScriptActions } from "./scriptActions";
import { groupRows, rowKey, summaryLine } from "./scriptRows";
import "../../system.css";

type Text = ReturnType<typeof useT>;

const KIND_LABEL: Record<ScriptRowKind, MessageKey> = {
  initializer: "system.scripts.kind_initializer",
  spawned_initializer: "system.scripts.kind_spawned_initializer",
  scripted_effect: "system.scripts.kind_scripted_effect",
  scenario_effect: "system.scripts.kind_scenario_effect",
  event: "system.scripts.kind_event",
  on_action: "system.scripts.kind_on_action",
};

/** Where a kind's hidden rows are, as the show-more button says it. */
const KIND_WHERE: Record<ScriptRowKind, MessageKey> = {
  initializer: "system.scripts.where_initializer",
  spawned_initializer: "system.scripts.where_spawned_initializer",
  scripted_effect: "system.scripts.where_scripted_effect",
  scenario_effect: "system.scripts.where_scenario_effect",
  event: "system.scripts.where_event",
  on_action: "system.scripts.where_on_action",
};

const KIND_GLYPH: Record<ScriptRowKind, string> = {
  initializer: "✦",
  spawned_initializer: "✧",
  scripted_effect: "ƒ",
  scenario_effect: "▤",
  event: "!",
  on_action: "⟳",
};

const TIMING_LABEL: Record<ScriptTiming, MessageKey> = {
  generation: "system.scripts.timing_generation",
  day_one: "system.scripts.timing_day_one",
  later: "system.scripts.timing_later",
  unknown: "system.scripts.timing_unknown",
};

const TIMING_TITLE: Record<ScriptTiming, MessageKey> = {
  generation: "system.scripts.timing_title_generation",
  day_one: "system.scripts.timing_title_day_one",
  later: "system.scripts.timing_title_later",
  unknown: "system.scripts.timing_title_unknown",
};

const HAS_FLAG: Partial<Record<ReferenceVia, string>> = {
  star_flag: "has_star_flag",
  global_flag: "has_global_flag",
  planet_flag: "has_planet_flag",
};

export const SCRIPTS_LIMITS: MessageKey = "system.scripts.limits";

/** What the Overview's closed Scripts row says on hover, and where it sends the reader. */
export const SCRIPTS_TAB_TITLE: MessageKey = "system.scripts.tab_title";

/** How many rows the backend lists before it stops; the footnote says so when it did. */
const SHOWN = 200;

/** What made the script a reference to this system, as the script itself writes it. */
function viaPhrase(via: ReferenceVia | null, token: string | null, t: Text): string | null {
  if (via === null) return null;
  const key = HAS_FLAG[via];
  if (key !== undefined) return token === null ? key : `${key} = ${token}`;
  if (via === "event_target") {
    return token === null ? t("system.scripts.via_event_target") : `event_target:${token}`;
  }
  if (via === "initializer") return token === null ? "initializer" : `initializer = ${token}`;
  return token === null ? t("system.scripts.via_called") : t("system.scripts.via_calls", { token });
}

/** One line of a script that names several: where in the file, what it wrote, and the ways out. */
function SiteRow({ site }: { site: ScriptSite }) {
  const t = useT();
  const via = viaPhrase(site.via, site.token, t);
  return (
    <div className="ins-script-site" title={site.location.display}>
      <span className="mono ins-script-line">:{site.location.line}</span>
      <span className="mono ins-script-path">{via ?? site.location.display}</span>
      <ScriptActions location={site.location} />
    </div>
  );
}

/** The head of a row: what the script is, when it runs, and where the reader can open it. */
function RowHead({ row }: { row: ScriptRow }) {
  const t = useT();
  const first = row.sites[0];
  const many = row.site_count > 1;
  const via = viaPhrase(first.via, first.token, t);
  return (
    <>
      <span className="pi ghost" title={t(KIND_LABEL[row.kind])}>
        {KIND_GLYPH[row.kind]}
      </span>
      <span>
        <span className="l1">
          {many && <Twisty />}
          <span className="mono">{row.name}</span>
          {many && <span className="ins-script-count">×{row.site_count}</span>}
          <Chip title={t(TIMING_TITLE[row.timing])}>{t(TIMING_LABEL[row.timing])}</Chip>
        </span>
        {row.title !== null && <span className="l2">{row.title}</span>}
        {((!many && via !== null) || row.fired_by !== null) && (
          <span className="l2">
            {!many && via !== null && <span className="mono">{via}</span>}
            {row.fired_by !== null && (
              <span>{t("system.scripts.fired_by", { name: row.fired_by })}</span>
            )}
          </span>
        )}
        <span className="l2 ins-script-where" title={many ? undefined : first.location.display}>
          {many ? (
            <span>{summaryLine(row)}</span>
          ) : (
            <>
              <span className="mono ins-script-path">{first.location.display}</span>
              <span>{first.location.layer}</span>
            </>
          )}
        </span>
      </span>
      <ScriptActions location={first.location} />
    </>
  );
}

/** One script. A script that names the system on one line shows that line and does not open. */
function Row({ row }: { row: ScriptRow }) {
  const t = useT();
  if (row.site_count <= 1) {
    return (
      <div className="ins-prow static">
        <RowHead row={row} />
      </div>
    );
  }
  return (
    <details className="ins-script">
      <summary className="ins-prow ins-script-row">
        <RowHead row={row} />
      </summary>
      <div className="ins-script-sites">
        {row.sites.map((site) => (
          <SiteRow key={site.location.display} site={site} />
        ))}
        {row.sites.length < row.site_count && (
          <Empty>
            {t("system.scripts.showing_of", {
              shown: String(row.sites.length),
              total: String(row.site_count),
            })}
          </Empty>
        )}
      </div>
    </details>
  );
}

/**
 * Every script the loaded game data has that reaches this scenario system: what it is generated
 * from, the effects that chain calls, and what names it by flag or event target afterwards.
 */
export function ScriptsTab({ system }: { system: number }) {
  const t = useT();
  const request = useScriptsStore((s) => s.request);
  const scripts = useScriptsStore((s) => s.scripts.get(system));
  const missing = useScriptsStore((s) => s.missing.has(system));
  const failed = useScriptsStore((s) => s.failed.get(system));
  const version = useScriptsStore((s) => s.version);
  const [query, setQuery] = useState("");
  const [uncapped, setUncapped] = useState<ReadonlySet<ScriptRowKind>>(new Set());

  useEffect(() => request(system), [system, request, version]);

  const rows = useMemo(() => scripts?.rows ?? [], [scripts]);
  const grouped = useMemo(() => groupRows(rows, query, uncapped), [rows, query, uncapped]);
  return (
    <>
      {scripts === undefined ? (
        <Empty>{waitingText(missing, failed, t)}</Empty>
      ) : (
        <>
          {rows.length > FILTER_MIN && (
            <FilterField
              label={t("system.scripts.filter", { n: rows.length })}
              value={query}
              onChange={setQuery}
            />
          )}
          {grouped.pinned.map((row) => (
            <Row key={rowKey(row)} row={row} />
          ))}
          {grouped.groups.map((group) => (
            <div key={group.kind}>
              <div className="muted ins-spawn-head">{t(KIND_LABEL[group.kind])}</div>
              {group.rows.map((row) => (
                <Row key={rowKey(row)} row={row} />
              ))}
              {group.hidden > 0 && (
                <MoreButton
                  count={group.hidden}
                  where={t(KIND_WHERE[group.kind])}
                  onClick={() => setUncapped((kinds) => new Set(kinds).add(group.kind))}
                />
              )}
            </div>
          ))}
          {grouped.matched === 0 && <Empty>{t("system.scripts.no_match")}</Empty>}
        </>
      )}
      {scripts?.truncated === true && (
        <Empty>{t("system.scripts.showing_first", { n: SHOWN })}</Empty>
      )}
      <Empty>{t(SCRIPTS_LIMITS)}</Empty>
    </>
  );
}

/** What stands in for the rows: still reading, nothing to read, or why the reading failed. */
function waitingText(missing: boolean, failed: string | undefined, t: Text): string {
  if (failed !== undefined) return t("system.scripts.failed", { error: failed });
  if (missing) return t("system.scripts.none_reach");
  return t("system.scripts.reading");
}
