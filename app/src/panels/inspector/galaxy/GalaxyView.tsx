import { Fragment, useState } from "react";
import type { HeaderField } from "../../../generated/HeaderField";
import { DOCUMENT_KINDS } from "../../../lib/documentKinds";
import { scenarioHeaderName, seatSummary, type SeatSummary } from "../../../lib/paint";
import { fileName } from "../../../lib/paths";
import { randomBypassLine } from "../../../lib/scenarioBypasses";
import { useShownBypasses } from "../../../store/bypassSelectors";
import { useEditorStore } from "../../../store/editorStore";
import { useCanEdit, useFileSessionStore, usePaintLayer } from "../../../store/fileSessionStore";
import { useGalaxyVersion } from "../../../store/browserRows";
import { galaxyIslandCount, galaxyLaneCount, useGalaxyStore } from "../../../store/galaxyStore";
import { useGameDataStore } from "../../../store/gameDataStore";
import { useIssuesStore } from "../../../store/issuesStore";
import { useSetupScreen } from "../../../store/prepareStore";
import { useApplyOp } from "../../useApplyOp";
import { FlagsBlock } from "../flags/FlagsBlock";
import { editsFlags } from "../../../lib/gameFlags";
import { documentCapabilities } from "../../../lib/capabilities";
import { GameSetupSection } from "./GameSetupSection";
import { LGateBlock } from "./LGateBlock";
import { PrepareSection } from "./PrepareSection";
import { SaveSetupSection } from "./SaveSetupSection";
import { KALEIDOSCOPE_TITLE, KALEIDOSCOPE_VALUE } from "./saveSetup";
import { handledKeys } from "./gameSetup";
import {
  addHeaderField,
  DUPLICATE_KEY_TITLE,
  HEADER_KEY_NOTES,
  hasHeaderKey,
  headerRowKey,
  isRepeatedKey,
  KEY_TAKEN,
  NAME_HINT,
  removeHeaderField,
  setHeaderField,
  setScenarioName,
} from "./header";
import { TextField } from "../../EditField";
import { Empty, Properties, PropertyRow, Section } from "../parts";
import "./galaxy.css";

/** One header statement as the file writes it: its key, its raw text, and the way to drop it. */
function HeaderRow({ field }: { field: HeaderField }) {
  const applyOp = useApplyOp();
  return (
    <div className="ins-header-row">
      <span className="k mono">{field.key}</span>
      <TextField
        kind="text"
        className="mono"
        label={`${field.key} value`}
        value={field.value}
        onCommit={(value) => applyOp(setHeaderField(field.key, value))}
      />
      <button
        type="button"
        className="link"
        title={`Remove ${field.key}`}
        aria-label={`Remove ${field.key}`}
        onClick={() => applyOp(removeHeaderField(field.key))}
      >
        ×
      </button>
    </div>
  );
}

/** A key the file states more than once: the op names the key, so only the first row edits it. */
function RepeatedRow({ field }: { field: HeaderField }) {
  return (
    <div className="ins-header-row repeated" title={DUPLICATE_KEY_TITLE}>
      <span className="k mono">{field.key}</span>
      <span className="mono muted">{field.value}</span>
    </div>
  );
}

function AddHeaderRow({ header }: { header: readonly HeaderField[] }) {
  const applyOp = useApplyOp();
  const [key, setKey] = useState("");
  const [value, setValue] = useState("");
  const taken = key.trim() !== "" && hasHeaderKey(header, key);
  const add = () => {
    const op = addHeaderField(header, key, value);
    if (op === null) return;
    applyOp(op);
    setKey("");
    setValue("");
  };
  return (
    <>
      <div className="ins-header-row add">
        <input
          className="mono"
          aria-label="New key"
          placeholder="key"
          value={key}
          onChange={(e) => setKey(e.target.value)}
        />
        <input
          className="mono"
          aria-label="New value"
          placeholder="value"
          value={value}
          onChange={(e) => setValue(e.target.value)}
        />
        <button type="button" disabled={key.trim() === "" || taken} onClick={add}>
          Add
        </button>
      </div>
      {taken && <div className="muted ins-hint">{KEY_TAKEN}</div>}
    </>
  );
}

/** `Seats N · 1st Player P · reserved A, C · Sol · safe AI empires K`, parts dropped while zero. */
function seatSummaryLine({ seats, preferred, reserved, sol, safeAi }: SeatSummary): string | null {
  if (seats === 0) return null;
  const parts = [`Seats ${seats}`];
  if (preferred > 0) parts.push(`1st Player ${preferred}`);
  if (reserved.length > 0) parts.push(`reserved ${reserved.join(", ")}`);
  if (sol) parts.push("Sol");
  if (safeAi > 0) parts.push(`safe AI empires ${safeAi}`);
  return parts.join(" · ");
}

/** The name the game lists the scenario under, at the top of its Galaxy page. */
function NameField({ header }: { header: readonly HeaderField[] }) {
  const applyOp = useApplyOp();
  return (
    <>
      <div className="ins-map-name">
        <span className="k">Name</span>
        <TextField
          kind="text"
          label="Name"
          value={scenarioHeaderName(header) ?? ""}
          onCommit={(value) => {
            const op = setScenarioName(value);
            if (op !== null) applyOp(op);
          }}
        />
      </div>
      <div className="muted ins-hint">{NAME_HINT}</div>
    </>
  );
}

/**
 * Every key the scenario's own header holds that neither the Name field nor the game setup grid
 * edits, in file order, duplicates as the file writes them. A repeated `name` shows as a repeated
 * row, since the Name field edits the first.
 */
function HeaderSection({ header }: { header: readonly HeaderField[] }) {
  const handled = handledKeys(header);
  const name = header.findIndex((field) => field.key === "name");
  const raw = header.filter((field, i) => i !== name && !handled.has(field.key));
  return (
    <Section id="galaxy.header" title="Scenario header" count={raw.length} startClosed>
      {raw.map((field, i) => {
        const repeated = field.key === "name" || isRepeatedKey(raw, i);
        const note = repeated ? undefined : HEADER_KEY_NOTES[field.key];
        return (
          <Fragment key={headerRowKey(field, i)}>
            {repeated ? <RepeatedRow field={field} /> : <HeaderRow field={field} />}
            {note !== undefined && <div className="muted ins-hint">{note}</div>}
          </Fragment>
        );
      })}
      <AddHeaderRow header={header} />
    </Section>
  );
}

/** Nothing selected: the save itself, and what to do next. */
export function GalaxyView() {
  const meta = useFileSessionStore((s) => s.meta);
  const title = useFileSessionStore((s) => s.title);
  const kind = useFileSessionStore((s) => s.kind);
  const ownHeader = useCanEdit("header");
  const scripted = useCanEdit("scripts");
  const lgateEditable = useCanEdit("lgate");
  const prepares = useCanEdit("prepare");
  const path = useFileSessionStore((s) => s.path);
  const cloud = useFileSessionStore((s) => s.cloud);
  const countsIssue = useIssuesStore(
    (s) => s.issues.find((issue) => issue.code === "header_empire_count") ?? null,
  );
  const requestFit = useEditorStore((s) => s.requestFit);
  const joinIslands = useEditorStore((s) => s.joinIslands);
  const galaxy = useGalaxyStore((s) => s.galaxy);
  const header = useGalaxyStore((s) => s.header);
  const systems = useGalaxyStore((s) => s.systems);
  const countries = useGalaxyStore((s) => s.countries);
  const nebulae = useGalaxyStore((s) => s.nebulae);
  const lgate = useGalaxyStore((s) => s.lgate);
  const globalFlags = useGalaxyStore((s) => s.globalFlags);
  const globalEditable = useFileSessionStore((s) => editsFlags(documentCapabilities(s), "galaxy"));
  const bypasses = useShownBypasses().length;
  const placed = useGameDataStore((s) => s.scenarioBypasses);
  const paint = usePaintLayer();
  const setup = useSetupScreen();
  useGalaxyVersion();

  const random = scripted ? randomBypassLine(placed) : null;
  const seatsLine = paint ? seatSummaryLine(seatSummary(systems.values())) : null;
  const components = galaxyIslandCount(systems);
  if (galaxy === null) return <Empty>Open a save to look at its galaxy.</Empty>;
  const head = (
    <div className="ins-head">
      <span className="name">{title ?? "Galaxy"}</span>
    </div>
  );
  if (setup) {
    return (
      <div className="prep-setup">
        {head}
        <PrepareSection setup />
      </div>
    );
  }
  return (
    <>
      {head}
      <div className="ins-sub muted">
        {meta ? `${meta.date} · ${meta.version}` : DOCUMENT_KINDS[kind ?? "save"].noMetaLine}
      </div>
      {ownHeader && <NameField header={header} />}
      {prepares && <PrepareSection />}
      {lgateEditable && lgate !== null && <LGateBlock lgate={lgate} />}
      {globalEditable && (
        <FlagsBlock holder={{ kind: "galaxy" }} flags={globalFlags} system={null} />
      )}
      <Section id="galaxy.counts" title="Galaxy">
        <Properties>
          <PropertyRow label="Systems">{systems.size}</PropertyRow>
          <PropertyRow label="Hyperlanes">{galaxyLaneCount(systems)}</PropertyRow>
          <PropertyRow label="Empires">{countries.size}</PropertyRow>
          <PropertyRow label="Nebulae">{nebulae.length}</PropertyRow>
          <PropertyRow label="Bypasses">{bypasses}</PropertyRow>
          <PropertyRow label="Components">
            {components}
            {components > 1 && (
              <>
                {" "}
                <button
                  type="button"
                  className="link"
                  title="Link every separate cluster with the shortest hyperlanes that cross none"
                  onClick={() => void joinIslands()}
                >
                  Join
                </button>
              </>
            )}
          </PropertyRow>
          <PropertyRow label="Radius">{galaxy.galaxy_radius}</PropertyRow>
          {galaxy.kaleidoscope && (
            <PropertyRow label="Kaleidoscope" title={KALEIDOSCOPE_TITLE}>
              {KALEIDOSCOPE_VALUE}
            </PropertyRow>
          )}
          {ownHeader && (
            <PropertyRow
              label="Core radius"
              title="Where the scenario's core sits, as its text states it"
            >
              {galaxy.core_radius}
            </PropertyRow>
          )}
        </Properties>
      </Section>
      {ownHeader && (
        <>
          <GameSetupSection
            header={header}
            paint={paint}
            seatsLine={seatsLine}
            scriptsLine={random}
            countsIssue={countsIssue}
          />
          <HeaderSection header={header} />
        </>
      )}
      {galaxy.settings !== null && <SaveSetupSection settings={galaxy.settings} />}
      <Section id="galaxy.file" title="File">
        <Properties>
          <PropertyRow label="Name">{path === null ? "not saved yet" : fileName(path)}</PropertyRow>
          <PropertyRow label="Path" mono>
            {path ?? "—"}
          </PropertyRow>
        </Properties>
        {cloud && (
          <div className="ins-warn">
            This save sits in Steam Cloud; Steam may overwrite it with its cloud copy.
          </div>
        )}
      </Section>
      <Section id="galaxy.next" title="Next">
        <div className="ins-actions">
          <button type="button" onClick={() => requestFit()}>
            Fit the galaxy (Home)
          </button>
        </div>
        <div className="muted ins-hint">
          Click a system to inspect it, drag a system to move it, or drag from a system&apos;s ring
          to lay a hyperlane.
        </div>
      </Section>
    </>
  );
}
