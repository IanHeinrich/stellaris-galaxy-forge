import { useState, type ReactNode, type RefObject } from "react";
import { useShallow } from "zustand/react/shallow";
import type { CampaignListing } from "../../generated/CampaignListing";
import type { EmpireCount } from "../../generated/EmpireCount";
import { START_YEAR } from "../../generated/constants";
import type { GalaxySettings } from "../../generated/GalaxySettings";
import type { SaveFile } from "../../generated/SaveFile";
import type { SaveMeta } from "../../generated/SaveMeta";
import type { ScenarioListing } from "../../generated/ScenarioListing";
import { DOCUMENT_KINDS } from "../../lib/documentKinds";
import { messageText, t, type MessageKey } from "../../lib/i18n";
import { displayNameIn, readableKey } from "../../lib/names";
import {
  countText,
  crisisTypeKey,
  difficultyKey,
  recentLine,
  readableScaling,
  scalingKey,
  crisisTypeName,
  backedUpFile,
  detailsSave,
  rangeText,
  recentTarget,
  timesText,
  type LatestRow,
  type OpenLists,
  type Row,
} from "../../lib/openRows";
import {
  PAINT_MOD_OFF_BREAKS,
  SCENARIO_FOR_PAINT,
  SCENARIO_PLAIN,
} from "../../lib/scenario/paintCopy";
import { fileName, folderOf } from "../../lib/paths";
import { CLOUD_TITLE } from "../../lib/sessionCopy";
import { formatSize, formatWhen, listed } from "../../lib/text";
import { versionNumber } from "../../lib/version";
import { useGameDataStore } from "../../store/gameDataStore";
import { useT } from "../../store/app/languageStore";
import { detailsKey, useOpenScreenStore } from "../../store/file/openScreenStore";
import { usePaintModStore } from "../../store/file/paintModStore";
import type { RecentDoc } from "../../store/file/recentsStore";
import { useNamed } from "../useNamed";
import { Block, Warning } from "./detailParts";
import { OpenBackups } from "./OpenBackups";
import { OPEN_KEYS } from "./openKeys";
import { EmpireMark, IRONMAN_TITLE } from "./OpenRows";
import { useForPaint } from "./useForPaint";

const DLC_SHOWN = 5;

/** The same fact in the pane, and a warning while the mod the scenario is for is off. */
function PaintFact({
  path,
  listings,
}: {
  path: string;
  listings: readonly ScenarioListing[] | null;
}) {
  const t = useT();
  const forPaint = useForPaint(path, listings);
  const modOff = usePaintModStore((s) => s.known && !s.paintMod?.enabled);
  if (forPaint === null) return null;
  return (
    <>
      <div className="od-soft">{t((forPaint ? SCENARIO_FOR_PAINT : SCENARIO_PLAIN).line)}</div>
      {forPaint && modOff && <Warning>{t(PAINT_MOD_OFF_BREAKS)}</Warning>}
    </>
  );
}

type Fact = [label: MessageKey, value: ReactNode | null | undefined];

/** The last two rows of every File block: the file's name and the folder it sits in. */
function whereFacts(path: string): Fact[] {
  return [
    ["file.details.fact_file", fileName(path)],
    ["file.details.fact_folder", folderOf(path)],
  ];
}

function Facts({ facts }: { facts: Fact[] }) {
  const t = useT();
  const shown = facts.filter(([, value]) => value !== null && value !== undefined && value !== "");
  if (shown.length === 0) return null;
  return (
    <dl className="od-facts">
      {shown.map(([label, value]) => (
        <div key={label} className="od-fact">
          <dt>{t(label)}</dt>
          <dd>{value}</dd>
        </div>
      ))}
    </dl>
  );
}

function VersionBadge({ version }: { version: string }) {
  const t = useT();
  const installed = useGameDataStore((s) => (s.status === "ready" ? s.summary?.version : null));
  const theirs = versionNumber(version);
  const ours = installed ? versionNumber(installed) : null;
  if (!theirs || !ours) return null;
  const same = theirs === ours;
  return (
    <span
      className={same ? "od-badge" : "od-badge differs"}
      title={t("file.details.game_data_is", { version: installed ?? "" })}
    >
      {t(same ? "file.details.matches_install" : "file.details.differs_from_install")}
    </span>
  );
}

function MetaHead({ meta, fallback }: { meta: SaveMeta | null; fallback: string }) {
  const t = useT();
  const label = useNamed(meta?.portrait ? [meta.portrait] : [], readableKey);
  const names = useGameDataStore((s) => s.names);
  return (
    <header className="od-head">
      <div className="od-name">
        <span className="od-mark">
          <EmpireMark meta={meta} size="large" />
        </span>
        <span>{meta ? displayNameIn(names, meta.name) : fallback}</span>
      </div>
      {meta?.portrait && <div className="od-soft">{label(meta.portrait)}</div>}
      {meta?.date && <div className="od-date">{meta.date}</div>}
      {meta?.version && (
        <div className="od-version">
          <span>
            {meta.version_revision !== null
              ? t("file.details.version_revision", {
                  version: meta.version,
                  revision: String(meta.version_revision),
                })
              : meta.version}
          </span>
          <VersionBadge version={meta.version} />
        </div>
      )}
      {meta && (
        <Facts
          facts={[
            [
              "file.details.fact_planets",
              meta.planets === null ? null : t("counts.planet", { n: meta.planets }),
            ],
            [
              "file.details.fact_fleets",
              meta.fleets === null ? null : t("counts.fleet", { n: meta.fleets }),
            ],
          ]}
        />
      )}
      {!meta && <div className="od-soft">{t("file.details.header_unreadable")}</div>}
    </header>
  );
}

function GalaxyFacts({ settings }: { settings: GalaxySettings }) {
  const label = useNamed([settings.template ?? "", settings.shape ?? ""], readableKey);
  const key = (k: string | null) => (k === null ? null : label(k));
  return (
    <Facts
      facts={[
        ["file.details.fact_galaxy_size", key(settings.template)],
        ["file.details.fact_shape", key(settings.shape)],
        ["file.details.fact_ai_empires", countText(settings.num_empires)],
        ["file.details.fact_advanced", countText(settings.num_advanced_empires)],
        ["file.details.fact_fallen", countText(settings.num_fallen_empires)],
        ["file.details.fact_marauders", countText(settings.num_marauder_empires)],
        ["file.details.fact_nomads", countText(settings.num_nomad_empires)],
        ["file.details.fact_gateways", timesText(settings.num_gateways)],
        ["file.details.fact_wormholes", timesText(settings.num_wormhole_pairs)],
        ["file.details.fact_hyperlanes", timesText(settings.num_hyperlanes)],
        ["file.details.fact_habitable", timesText(settings.habitability)],
        ["file.details.fact_primitives", timesText(settings.primitive)],
      ]}
    />
  );
}

function RulesFacts({ settings }: { settings: GalaxySettings }) {
  const t = useT();
  const names = useGameDataStore((s) => s.names);
  const { crisis_type: crisisType, difficulty, scaling } = settings;
  useNamed([
    difficulty === null ? "" : difficultyKey(difficulty),
    scaling === null ? "" : scalingKey(scaling),
    crisisType === null ? "" : crisisTypeKey(crisisType),
  ]);
  const named = (raw: string | null, keyOf: (raw: string) => string) =>
    raw === null ? null : names.get(keyOf(raw)) || readableScaling(raw);
  const year = (n: number | null) => (n === null ? null : String(START_YEAR + n));
  const crisis = [
    crisisType === null ? null : crisisTypeName(crisisType, names),
    timesText(settings.crises),
  ]
    .filter(Boolean)
    .join(" · ");
  return (
    <Facts
      facts={[
        ["file.details.fact_difficulty", named(difficulty, difficultyKey)],
        ["file.details.fact_scaling", named(scaling, scalingKey)],
        ["file.details.fact_crisis", crisis],
        ["file.details.fact_mid_game", year(settings.mid_game_start)],
        ["file.details.fact_end_game", year(settings.end_game_start)],
        [
          "file.details.fact_ironman",
          settings.ironman === null
            ? null
            : t(settings.ironman ? "file.details.yes" : "file.details.no"),
        ],
      ]}
    />
  );
}

/** The galaxy and rules blocks, read from the save when it is shown. */
function SettingsBlocks({ file }: { file: SaveFile }) {
  const t = useT();
  const details = useOpenScreenStore((s) => s.details[detailsKey(file.path, file.modified)]);
  if (details?.status === "ready") {
    return (
      <>
        <Block title={t("file.details.block_galaxy")}>
          <GalaxyFacts settings={details.settings} />
        </Block>
        <Block title={t("file.details.block_rules")}>
          <RulesFacts settings={details.settings} />
        </Block>
      </>
    );
  }
  const line =
    details?.status === "error"
      ? t("file.details.settings_failed", { message: details.message })
      : t("file.details.settings_reading");
  return (
    <Block title={t("file.details.block_galaxy")}>
      <p className={details?.status === "error" ? "od-warn" : "od-soft"}>{line}</p>
    </Block>
  );
}

function RequiredDlc({ dlcs }: { dlcs: string[] }) {
  const t = useT();
  const [all, setAll] = useState(false);
  if (dlcs.length === 0) return null;
  const shown = all ? dlcs : dlcs.slice(0, DLC_SHOWN);
  const hidden = dlcs.length - DLC_SHOWN;
  return (
    <Block title={t("file.details.required_dlc", { count: String(dlcs.length) })}>
      <div className="od-tags">
        {shown.map((dlc) => (
          <span key={dlc} className="od-tag">
            {dlc}
          </span>
        ))}
        {hidden > 0 && (
          <button
            type="button"
            className="od-tag od-more"
            title={
              all
                ? t("file.details.dlc_first", { count: String(DLC_SHOWN) })
                : t("file.details.dlc_every")
            }
            onMouseDown={(e) => e.preventDefault()}
            onClick={() => setAll(!all)}
          >
            {all
              ? t("file.details.dlc_fewer")
              : t("file.details.dlc_more", { count: String(hidden) })}
          </button>
        )}
      </div>
    </Block>
  );
}

function SaveDetails({ file }: { file: SaveFile }) {
  const t = useT();
  const meta = file.meta;
  return (
    <>
      <MetaHead meta={meta} fallback={file.file_name} />
      {file.cloud && <Warning>{t(CLOUD_TITLE)}</Warning>}
      {meta?.ironman && <Warning>{t(IRONMAN_TITLE)}</Warning>}
      {meta && <SettingsBlocks file={file} />}
      <RequiredDlc key={file.path} dlcs={meta?.required_dlcs ?? []} />
      <Block title={t("file.details.block_file")}>
        <Facts
          facts={[
            ["file.details.fact_saved", formatWhen(file.modified)],
            ["file.details.fact_file_size", formatSize(file.size)],
            ...whereFacts(file.path),
          ]}
        />
      </Block>
    </>
  );
}

/** The earliest and latest in-game dates among the saves read so far. */
function dateRange(files: SaveFile[]): string | null {
  const dates = files.flatMap((f) => (f.meta?.date ? [f.meta.date] : [])).sort();
  if (dates.length === 0) return null;
  const first = dates[0];
  const last = dates[dates.length - 1];
  return first === last ? first : t("file.details.date_range", { first, last });
}

function CampaignDetails({ campaign, empire }: { campaign: CampaignListing; empire: string }) {
  const t = useT();
  const files = useOpenScreenStore((s) => s.files[campaign.dir]);
  const newest = files?.[0];
  return (
    <>
      <MetaHead meta={campaign.meta} fallback={empire} />
      {campaign.cloud && <Warning>{t(CLOUD_TITLE)}</Warning>}
      <Block title={t("file.details.block_campaign")}>
        <Facts
          facts={[
            ["file.details.fact_saves", t("counts.save", { n: campaign.file_names.length })],
            ["file.details.fact_dates", files ? dateRange(files) : null],
            ["file.details.fact_last_saved", formatWhen(campaign.newest)],
          ]}
        />
      </Block>
      {newest?.meta && <SettingsBlocks file={newest} />}
      <RequiredDlc key={campaign.dir} dlcs={campaign.meta?.required_dlcs ?? []} />
      <Block title={t("file.details.block_folder")}>
        <Facts
          facts={[
            ["file.details.fact_name", campaign.name],
            ["file.details.fact_path", campaign.dir],
          ]}
        />
      </Block>
    </>
  );
}

type EmpireKind =
  "empires" | "advanced_empires" | "fallen_empires" | "marauder_empires" | "nomad_empires";

const EMPIRE_KINDS: Array<[MessageKey, EmpireKind]> = [
  ["file.details.fact_empires", "empires"],
  ["file.details.fact_advanced", "advanced_empires"],
  ["file.details.fact_fallen", "fallen_empires"],
  ["file.details.fact_marauders", "marauder_empires"],
  ["file.details.fact_nomads", "nomad_empires"],
];

function EmpireTable({ listing }: { listing: ScenarioListing }) {
  const t = useT();
  const rows = EMPIRE_KINDS.map(([label, key]): [MessageKey, EmpireCount] => [
    label,
    listing.summary[key],
  ]).filter(([, c]) => c.default !== null || c.max !== null);
  if (rows.length === 0) return null;
  return (
    <Block title={t("file.details.block_empires")}>
      <table className="od-table">
        <thead>
          <tr>
            <th />
            <th>{t("file.details.default")}</th>
            <th>{t("file.details.up_to")}</th>
          </tr>
        </thead>
        <tbody>
          {rows.map(([label, c]) => (
            <tr key={label}>
              <th>{t(label)}</th>
              <td>{c.default ?? "–"}</td>
              <td>{c.max ?? "–"}</td>
            </tr>
          ))}
        </tbody>
      </table>
    </Block>
  );
}

function ScenarioDetails({ listing, group }: { listing: ScenarioListing; group: string }) {
  const t = useT();
  const summary = listing.summary;
  const label = useNamed(summary.supports_shape, readableKey);
  const playset =
    listing.source !== "mod"
      ? null
      : t(listing.enabled ? "file.details.in_playset" : "file.details.not_in_playset");
  return (
    <>
      <header className="od-head">
        <div className="od-name">
          <span>{listing.name}</span>
        </div>
        <div className="od-soft">
          {t("file.details.scenario_source", { source: listing.mod_name ?? "Stellaris", group })}
        </div>
        {playset && <div className="od-soft">{playset}</div>}
        <PaintFact path={listing.path} listings={[listing]} />
      </header>
      {listing.error && <Warning>{messageText(listing.error)}</Warning>}
      {listing.shadowed_by && (
        <Warning>{t("file.details.shadowed", { name: listing.shadowed_by })}</Warning>
      )}
      <Block title={t("file.details.block_scenario")}>
        <Facts
          facts={[
            ["file.details.fact_systems", t("counts.system", { n: listing.systems })],
            ["file.details.fact_radius", countText(summary.radius)],
            ["file.details.fact_core_radius", countText(summary.core_radius)],
            ["file.details.fact_shapes", listed(summary.supports_shape.map(label), "comma")],
          ]}
        />
      </Block>
      <EmpireTable listing={listing} />
      <Block title={t("file.details.block_galaxy")}>
        <Facts
          facts={[
            ["file.details.fact_habitable", timesText(summary.colonizable_planet_odds)],
            ["file.details.fact_primitives", timesText(summary.primitive_odds)],
            ["file.details.fact_gateways", rangeText(summary.num_gateways)],
            ["file.details.fact_wormholes", rangeText(summary.num_wormhole_pairs)],
            ["file.details.fact_nebulas", rangeText(summary.num_nebulas)],
            ["file.details.fact_hyperlanes", rangeText(summary.num_hyperlanes)],
            ["file.details.fact_crisis", timesText(summary.crisis_strength)],
          ]}
        />
      </Block>
      <Block title={t("file.details.block_file")}>
        <Facts
          facts={[
            ["file.details.fact_modified", formatWhen(listing.modified)],
            ["file.details.fact_file_size", formatSize(listing.size)],
            ...whereFacts(listing.path),
          ]}
        />
      </Block>
    </>
  );
}

function RecentDetails({ doc, missing }: { doc: RecentDoc; missing: boolean }) {
  const t = useT();
  const lists = useOpenScreenStore(useShallow((s) => ({ files: s.files, scenarios: s.scenarios })));
  const target = recentTarget(doc, lists);
  if (target?.kind === "save") return <SaveDetails file={target.file} />;
  if (target?.kind === "scenario") return <ScenarioDetails {...target} />;
  return (
    <>
      <header className="od-head">
        <div className="od-name">
          <span>{doc.title}</span>
        </div>
        {recentLine(doc) && <div className="od-soft">{recentLine(doc)}</div>}
        {doc.kind === "scenario" && <PaintFact path={doc.path} listings={null} />}
      </header>
      {missing && <Warning>{t("file.details.not_found_last_time")}</Warning>}
      <Block title={t("file.details.block_file")}>
        <Facts
          facts={[
            ["file.details.fact_kind", DOCUMENT_KINDS[doc.kind].label],
            ["file.details.fact_opened", formatWhen(doc.openedAt / 1000)],
            ...whereFacts(doc.path),
          ]}
        />
      </Block>
    </>
  );
}

/** The newest save once its campaign's saves are read; its campaign, whose header is its own, before. */
function LatestDetails({ row }: { row: LatestRow }) {
  const file = useOpenScreenStore((s) => detailsSave(row, s));
  if (file) return <SaveDetails file={file} />;
  return <CampaignDetails campaign={row.campaign} empire={row.empire} />;
}

/** The header of the save `row` stands for, as far as it has been read. */
function rowMeta(row: Row | undefined, lists: OpenLists): SaveMeta | null {
  const file = detailsSave(row, lists);
  if (file === null && row?.kind === "latest") return row.campaign.meta;
  return file?.meta ?? null;
}

function RowDetails({ row }: { row: Row }) {
  switch (row.kind) {
    case "latest":
      return <LatestDetails row={row} />;
    case "save":
      return <SaveDetails file={row.file} />;
    case "campaign":
      return <CampaignDetails campaign={row.campaign} empire={row.empire} />;
    case "scenario":
      return <ScenarioDetails listing={row.listing} group={row.group} />;
    case "recent":
      return <RecentDetails doc={row.doc} missing={row.missing} />;
  }
}

/**
 * What the selected row is, at more length than its row has room for, and its file's backups.
 * Where the pane has no room it shows only while `sheet`, over the list; `closeSheet` is then the
 * button that puts it away.
 */
export function OpenDetails({
  row,
  sheet = false,
  closeSheet,
}: {
  row: Row | undefined;
  sheet?: boolean;
  closeSheet?: RefObject<HTMLButtonElement | null>;
}) {
  const t = useT();
  const setSheet = useOpenScreenStore((s) => s.setSheet);
  const meta = useOpenScreenStore((s) => rowMeta(row, s));
  const file = backedUpFile(row);
  return (
    <aside
      className={sheet ? "open-details sheet" : "open-details"}
      aria-label={t("file.details.label")}
    >
      {sheet && (
        <div className="open-sheet-head">
          <h2>{t("file.details.label")}</h2>
          <button
            ref={closeSheet}
            type="button"
            className="icon"
            title={t("file.open_screen.close", { key: OPEN_KEYS.close.label })}
            aria-label={t("file.open_screen.close", { key: OPEN_KEYS.close.label })}
            onClick={() => setSheet(false)}
          >
            ✕
          </button>
        </div>
      )}
      {row ? (
        <RowDetails row={row} />
      ) : (
        <p className="od-soft">{t("file.details.nothing_selected")}</p>
      )}
      {file !== null && <OpenBackups path={file} meta={meta} />}
    </aside>
  );
}
