import type { DocumentKind } from "../../generated/DocumentKind";
import type { ExportResult } from "../../generated/ExportResult";
import type { SystemDetails } from "../../generated/SystemDetails";
import { shownBodyName } from "../../lib/details/labels";
import type { GivenName } from "../../lib/details/spawnNames";
import { DRAG_HINTS, inspectedBody } from "../../lib/details/orbitIntent";
import type { SystemLayout } from "../../lib/details/orbits";
import { messageText, msg, t, type MessageKey } from "../../lib/i18n";
import { shortcutLabel } from "../../lib/keys";
import { nodeName, type Names } from "../../lib/names";
import { copyCountLabel, cutCountLabel, PASTE_HINT, selectedHint } from "../../lib/planetMove";
import { CLOUD_TITLE } from "../../lib/sessionCopy";
import { shapePath } from "../../lib/placement/rules";
import { shapeStatus } from "../../lib/shapes/shapeCopy";
import { useEditorStore } from "../../store/editorStore";
import { useFileSessionStore } from "../../store/fileSessionStore";
import { diskChangeShown } from "../../store/file/fileSessionStore.refresh";
import { useGalaxyVersion, useSystemNames } from "../../store/browserRows";
import { useDetailsStore } from "../../store/detailsStore";
import { galaxyLaneCount, useGalaxyStore } from "../../store/galaxyStore";
import { useGameDataStore } from "../../store/gameDataStore";
import { useT } from "../../store/app/languageStore";
import { useInspectorStore } from "../../store/inspectorStore";
import { useFreshIssues } from "../../store/issuesStore";
import { useLayoutStore } from "../../store/app/layoutStore";
import { useMapChromeStore } from "../../store/mapChromeStore";
import { pickedIn, useSceneStore, useSceneSystem } from "../../store/sceneStore";
import { useShapePreview } from "../../store/editor/shapePreview";
import { useSystemGeometry } from "../../store/galaxy/systemGeometry";
import { useToolStore } from "../../store/toolStore";
import { HelpLink } from "../HelpLink";
import { useGivenNames } from "../useBodyName";
import { useClipboard, useWaiting, type Clipboard } from "../useCut";
import { GameDataPanel } from "./GameDataPanel";

const DOCUMENT_KIND: Record<DocumentKind, MessageKey> = {
  save: "core.document.save",
  scenario: "chrome.status.kind_scenario",
};

function idleHint(): string {
  return t("chrome.status.idle_hint", {
    fit: shortcutLabel("fit"),
    fitSelection: shortcutLabel("fitSelection"),
    search: shortcutLabel("focusSearch"),
  });
}

const DELETE_KEY = shortcutLabel("deleteSelection");

function leaveHint(): string {
  return t("chrome.status.leave_hint", { key: shortcutLabel("clearSelection") });
}

/** `14:02`: when the save landed, by the clock the user reads. */
function clockTime(at: number): string {
  const when = new Date(at);
  return `${String(when.getHours()).padStart(2, "0")}:${String(when.getMinutes()).padStart(2, "0")}`;
}

/** The backup the export set aside and what it left out, a line each; nothing when neither. */
function exportedTitle({ save, report }: ExportResult): string | undefined {
  const lines: string[] = [];
  if (save.backup_path !== null) lines.push(t("chrome.status.backup", { path: save.backup_path }));
  const dropped = report.dropped_summary ?? null;
  if (dropped !== null) lines.push(t("chrome.status.not_carried_over", { what: dropped }));
  if (report.fallen_empire_zones > 0) {
    lines.push(t("chrome.status.fallen_empire_zones", { n: report.fallen_empire_zones }));
  }
  return lines.length === 0 ? undefined : lines.join("\n");
}

function Counts() {
  const t = useT();
  const galaxy = useGalaxyStore((s) => s.galaxy);
  const systems = useGalaxyStore((s) => s.systems);
  useGalaxyVersion();
  if (!galaxy) return null;
  const lanes = galaxyLaneCount(systems);
  return (
    <span>
      {t("chrome.status.counts", {
        systems: msg("counts.system", { n: systems.size }),
        lanes: msg("counts.lane", { n: lanes }),
        components: msg("counts.component", { n: galaxy.components }),
      })}
    </span>
  );
}

function IssueBadge() {
  const t = useT();
  const { fresh, errors } = useFreshIssues();
  const setTab = useLayoutStore((s) => s.setTab);
  if (fresh.length === 0) return null;
  return (
    <button
      type="button"
      className={errors > 0 ? "badge warn" : "badge"}
      title={t("chrome.status.issues_title", {
        errors: msg("counts.error", { n: errors }),
        warnings: msg("counts.warning", { n: fresh.length - errors }),
      })}
      onClick={() => setTab("issues")}
    >
      {t("chrome.status.issue_badge", { issues: msg("counts.issue", { n: fresh.length }) })}
    </button>
  );
}

/** How often the hot file changed, when the backend counted it. */
function pauseTitle(hotFile: string | null, hotCount: number): string | undefined {
  if (hotFile === null) return undefined;
  if (hotCount === 0) return t("chrome.status.hot_file", { file: hotFile });
  return t("chrome.status.hot_file_counted", { file: hotFile, n: hotCount });
}

/** What auto-reload is not doing and why: the breaker with the way back on, or the watcher's reason. */
function AutoReloadBadge() {
  const t = useT();
  const paused = useGameDataStore((s) => s.autoReloadPaused);
  const hotFile = useGameDataStore((s) => s.hotFile);
  const hotCount = useGameDataStore((s) => s.hotCount);
  const watching = useGameDataStore((s) => s.watching);
  const reason = useGameDataStore((s) => s.watchReason);
  const resume = useGameDataStore((s) => s.resumeAutoReload);
  if (paused) {
    return (
      <span className="badge warn auto-reload" title={pauseTitle(hotFile, hotCount)}>
        {t("chrome.status.reload_paused")}
        <button type="button" className="link" onClick={() => void resume()}>
          {t("chrome.game_data.resume")}
        </button>
      </span>
    );
  }
  if (reason === null) return null;
  return (
    <span className="badge warn auto-reload" title={messageText(reason)}>
      {t(watching === 0 ? "chrome.status.reload_off" : "chrome.status.reload_incomplete")}
    </span>
  );
}

/** The open file changed on disk and the user chose to keep editing: the next save asks. */
function DiskChangeBadge() {
  const t = useT();
  const shown = useFileSessionStore(diskChangeShown);
  if (shown !== "badge") return null;
  return (
    <span className="badge warn" title={t("chrome.status.disk_badge_title")}>
      {t("chrome.status.disk_badge")}
    </span>
  );
}

/** The system shown, with its bodies and belts once its details are in. */
function SceneSelected({ system }: { system: number }) {
  const t = useT();
  const [name] = useSystemNames([system]);
  const details = useDetailsStore((s) => s.details.get(system));
  if (!details) return <span className="accent">{name}</span>;
  return (
    <span className="accent">
      {t("chrome.status.scene_selected", {
        name,
        bodies: msg("counts.body", { n: details.planets.length }),
        belts: msg("counts.belt", { n: details.belts.length }),
      })}
    </span>
  );
}

function Selected() {
  const t = useT();
  const shown = useSceneSystem();
  const selection = useEditorStore((s) => s.selection);
  const selectedLane = useEditorStore((s) => s.selectedLane);
  const selectedNebula = useEditorStore((s) => s.selectedNebula);
  const nebulae = useGalaxyStore((s) => s.nebulae);
  const named = useSystemNames(
    selectedLane ? [selectedLane.a, selectedLane.b] : selection.slice(0, 1),
  );
  if (shown !== null) return <SceneSelected system={shown} />;
  if (selectedNebula !== null) {
    const nebula = nebulae[selectedNebula];
    if (!nebula) return null;
    return (
      <span className="accent">
        {t("chrome.status.nebula_selected", {
          name: nodeName(nebula.name),
          systems: msg("counts.system", { n: nebula.systems.length }),
        })}
      </span>
    );
  }
  if (selectedLane) {
    return (
      <span className="accent">
        {t("chrome.status.lane_selected", { a: named[0], b: named[1] })}
      </span>
    );
  }
  if (selection.length === 0) return null;
  return (
    <span className="accent">
      {selection.length === 1
        ? t("chrome.status.selected", { what: named[0] })
        : t("selection.view.title", { n: selection.length })}
    </span>
  );
}

/** On the galaxy map, the systems a star type taken from search left ringed, with a × that clears them. */
function HeldRings() {
  const t = useT();
  const shown = useSceneSystem();
  const count = useEditorStore((s) => s.heldRings.length);
  const label = useEditorStore((s) => s.heldLabel);
  const clear = useEditorStore((s) => s.clearHeldRings);
  if (shown !== null || count === 0) return null;
  return (
    <span className="accent held-rings">
      {t("chrome.status.held_rings", { label, n: count })}
      <button
        type="button"
        className="link"
        aria-label={t("chrome.status.clear_rings")}
        title={t("chrome.status.clear_rings_titled", { key: shortcutLabel("clearSelection") })}
        onClick={() => clear()}
      >
        ×
      </button>
    </span>
  );
}

/** While a shape waits on the galaxy map: what placing it adds, then what it leaves out. */
function PendingShapeStatus() {
  const shown = useSceneSystem();
  const pending = useToolStore((s) => s.pendingShape);
  const preview = useShapePreview();
  const path = useFileSessionStore((s) => shapePath(s.capabilities));
  if (shown !== null || pending === null || preview === null || path === null) return null;
  const { summary, warnings } = shapeStatus(pending, preview, path);
  return (
    <span className="shape-status">
      <span className="accent">{summary}</span>
      {warnings.map((w) => (
        <span key={w} className="warn">
          {w}
        </span>
      ))}
    </span>
  );
}

/** While systems wait marked in the Territory tool: how many Confirm gives away. */
function MarkedStatus() {
  const t = useT();
  const marked = useToolStore((s) => s.marks.size);
  if (marked === 0) return null;
  return (
    <span className="accent">
      {t("chrome.status.territory_marked", { systems: msg("counts.system", { n: marked }) })}
    </span>
  );
}

/** `Sol III · orbit 45 · angle 212°` for body `id` where `layout` draws it, or null when it does not place it. */
function bodyReadout(
  details: SystemDetails,
  layout: SystemLayout,
  id: number,
  given: ReadonlyMap<number, GivenName>,
  names: Names,
): string | null {
  const planet = details.planets.find((p) => p.id === id);
  const placed = layout.bodies.find((b) => b.id === id);
  if (!planet || !placed) return null;
  const name = shownBodyName(planet, given, names);
  if (placed.ring === null) return name;
  const orbit = Math.round(placed.ring.radius);
  return t("chrome.status.body_readout", {
    name,
    orbit: String(orbit),
    angle: String(Math.round(placed.angle) % 360),
  });
}

/**
 * The system view's hint: what the scene says (a clicked lane, a drag), else how to place the
 * planet that waits for a click, else how to paste while planets are cut, else the page's body where it is one of the system's, with how to move it
 * where it can move, else the way out.
 */
function SceneHint({ system }: { system: number }) {
  const t = useT();
  const details = useDetailsStore((s) => s.details.get(system));
  const reading = useDetailsStore(
    (s) => !s.details.has(system) && !s.missing.has(system) && !s.failed.has(system),
  );
  const top = useInspectorStore((s) => s.stack[s.stack.length - 1]);
  const names = useGameDataStore((s) => s.names);
  const given = useGivenNames(details);
  const sceneHint = useMapChromeStore((s) => s.sceneHint);
  const { layout, editing } = useSystemGeometry(system);
  const waiting = useWaiting();
  const clipboard = useClipboard();
  const selected = useSceneStore((s) =>
    pickedIn(s)?.system === system ? (pickedIn(s)?.ids.length ?? 0) : 0,
  );
  const ofFleets = useSceneStore((s) => s.fleetSelection !== null);
  if (reading) return <span className="muted">{t("chrome.status.reading_system")}</span>;
  if (sceneHint !== null) return <span className="muted">{sceneHint}</span>;
  if (waiting !== null) {
    const key = shortcutLabel("clearSelection");
    return <span className="muted">{t(waiting.line, { what: waiting.what, key })}</span>;
  }
  if (clipboard !== null) return <ClipboardHint clipboard={clipboard} />;
  if (selected > 1) {
    return (
      <span className="muted">
        {selectedHint(selected, ofFleets, shortcutLabel("clearSelection"))}
      </span>
    );
  }
  const id = details ? inspectedBody(layout, system, top?.ref ?? null) : null;
  const body = details && id !== null ? bodyReadout(details, layout, id, given, names) : null;
  if (body === null) return <span className="muted">{leaveHint()}</span>;
  const movable = id !== null && editing.bodies.get(id)?.move === true;
  return (
    <span className="muted">
      {movable ? t("chrome.status.body_movable", { body, hint: t(DRAG_HINTS.movable) }) : body}
    </span>
  );
}

/** While planets are cut or copied: how to paste them, and how many there are. */
function ClipboardHint({ clipboard: { kind, count } }: { clipboard: Clipboard }) {
  const t = useT();
  return (
    <>
      <span className="muted">{t(PASTE_HINT)}</span>
      <span className="muted">{kind === "cut" ? cutCountLabel(count) : copyCountLabel(count)}</span>
    </>
  );
}

function Hint() {
  const t = useT();
  const shown = useSceneSystem();
  const hover = useEditorStore((s) => s.hover);
  const selectedLane = useEditorStore((s) => s.selectedLane);
  const selectedNebula = useEditorStore((s) => s.selectedNebula);
  const gesture = useMapChromeStore((s) => s.gesture);
  const clipboard = useClipboard();
  const shapePending = useToolStore((s) => s.pendingShape?.purpose.kind ?? null);
  const marking = useToolStore((s) => s.tool === "territory");
  const marked = useToolStore((s) => s.marks.size > 0);
  const giving = useToolStore((s) => s.givingMarks);
  if (gesture === "connecting") {
    return <span className="muted">{t("chrome.status.connecting")}</span>;
  }
  if (shown !== null && gesture === null) return <SceneHint system={shown} />;
  if (shapePending !== null && gesture === null) {
    const hint = t(
      shapePending === "arrange" ? "chrome.status.arrange_hint" : "chrome.status.shape_hint",
    );
    return <span className="muted">{hint}</span>;
  }
  if (marking && gesture === null) {
    if (giving) return <span className="muted">{t("chrome.territory.giving")}</span>;
    const hint = t(marked ? "chrome.status.territory_marked_hint" : "chrome.status.territory_hint");
    return <span className="muted">{hint}</span>;
  }
  if (clipboard !== null && gesture === null) return <ClipboardHint clipboard={clipboard} />;
  if (hover !== null) {
    return <span className="muted">{t("chrome.status.hover_hint")}</span>;
  }
  if (gesture === "lane")
    return <span className="muted">{t("chrome.status.lane_gesture_hint")}</span>;
  if (selectedNebula !== null) {
    return <span className="muted">{t("chrome.status.nebula_hint", { key: DELETE_KEY })}</span>;
  }
  if (selectedLane) {
    return <span className="muted">{t("chrome.status.lane_hint", { key: DELETE_KEY })}</span>;
  }
  return <span className="muted">{idleHint()}</span>;
}

/** A failure, read out as it appears. */
function Failure({ text }: { text: string | null }) {
  if (text === null) return null;
  return (
    <span className="warn" role="alert" title={text}>
      {text}
    </span>
  );
}

/** Save counts and issues on the left, the selection and its gesture hint in the centre, the file's state and the game data on the right. */
export function StatusBar() {
  const t = useT();
  const status = useFileSessionStore((s) => s.status);
  const error = useFileSessionStore((s) => s.error);
  const saveError = useFileSessionStore((s) => s.saveError);
  const notice = useFileSessionStore((s) => s.notice);
  const dirty = useFileSessionStore((s) => s.dirty);
  const lastSave = useFileSessionStore((s) => s.lastSave);
  const lastExport = useFileSessionStore((s) => s.lastExport);
  const savedAt = useFileSessionStore((s) => s.savedAt);
  const exportedAt = useFileSessionStore((s) => s.exportedAt);
  const cloud = useFileSessionStore((s) => s.cloud);
  const meta = useFileSessionStore((s) => s.meta);
  const kind = useFileSessionStore((s) => s.kind);

  if (status !== "ready") {
    return (
      <footer className="status-bar">
        <span className="muted">
          {t(status === "loading" ? "chrome.status.opening" : "chrome.status.no_save")}
        </span>
        <Failure text={error} />
        <AutoReloadBadge />
        <span className="spacer" />
        <span className="muted status-hint">{idleHint()}</span>
        <span className="spacer" />
        <GameDataPanel />
      </footer>
    );
  }
  return (
    <footer className="status-bar">
      <Counts />
      <IssueBadge />
      <AutoReloadBadge />
      <DiskChangeBadge />
      <Failure text={saveError && t("status.save.failed", { why: saveError })} />
      <Failure text={error} />
      {!error && notice && <span className="muted">{notice}</span>}
      <span className="spacer" />
      <HeldRings />
      <PendingShapeStatus />
      <MarkedStatus />
      <Selected />
      <span className="status-hint">
        <Hint />
      </span>
      <span className="spacer" />
      {cloud && (
        <span className="warn" title={t(CLOUD_TITLE)}>
          {t("chrome.status.cloud")}{" "}
          <HelpLink place="steamCloud" topic={t("chrome.status.cloud_topic")} />
        </span>
      )}
      {!dirty && lastSave && savedAt !== null && (
        <span
          className="muted"
          title={
            lastSave.backup_path === null
              ? undefined
              : t("chrome.status.backup", { path: lastSave.backup_path })
          }
        >
          {t("chrome.status.saved", { time: clockTime(savedAt) })}
        </span>
      )}
      {lastExport && exportedAt !== null && (
        <span className="muted" title={exportedTitle(lastExport)}>
          {t("chrome.status.exported", { time: clockTime(exportedAt) })}
        </span>
      )}
      <span className="muted">
        {meta
          ? t("chrome.status.meta", { date: meta.date, version: meta.version })
          : t(DOCUMENT_KIND[kind ?? "save"])}
      </span>
      <GameDataPanel />
    </footer>
  );
}
