import { Fragment, useState } from "react";
import type { HeaderField } from "../../../generated/HeaderField";
import { DOCUMENT_KINDS } from "../../../lib/documentKinds";
import { scenarioHeaderName, seatSummary, type SeatSummary } from "../../../lib/scenario/paint";
import { t as text } from "../../../lib/i18n";
import { fileName } from "../../../lib/paths";
import { randomBypassLine } from "../../../lib/scenario/scenarioBypasses";
import { joinIslands } from "../../../store/editor/brushEdits";
import { useShownBypasses } from "../../../store/galaxy/bypassSelectors";
import { applyOp } from "../../../store/editor/editorEdits";
import { useEditorStore } from "../../../store/editorStore";
import { useCanEdit, useFileSessionStore, usePaintLayer } from "../../../store/fileSessionStore";
import { useT } from "../../../store/app/languageStore";
import { useGalaxyVersion } from "../../../store/browserRows";
import { galaxyIslandCount, galaxyLaneCount, useGalaxyStore } from "../../../store/galaxyStore";
import { useGameDataStore } from "../../../store/gameDataStore";
import { useIssuesStore } from "../../../store/issuesStore";
import { useSetupScreen } from "../../../store/prepareStore";
import { FlagsBlock } from "../flags/FlagsBlock";
import { editsFlags } from "../../../lib/gameFlags";
import { documentCapabilities, supports } from "../../../lib/capabilities";
import { capabilityFor } from "../../../lib/entities";
import { DateBlock } from "./DateBlock";
import { GameSetupSection } from "./GameSetupSection";
import { LGateBlock } from "./LGateBlock";
import { PowersSection } from "./PowersSection";
import { PrepareSection } from "./PrepareSection";
import { SaveSetupBlock } from "./SaveSetupBlock";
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
import { PageHead } from "../PageHead";
import { Empty, Properties, PropertyRow, Section } from "../parts";
import "./galaxy.css";
import { RemoveButton } from "../entity/RowParts";
import { listed } from "../../../lib/text";

/** One header statement as the file writes it: its key, its raw text, and the way to drop it. */
function HeaderRow({ field }: { field: HeaderField }) {
  const t = useT();
  return (
    <div className="ins-header-row">
      <span className="k mono">{field.key}</span>
      <TextField
        kind="text"
        className="mono"
        label={t("galaxy.header.value_label", { key: field.key })}
        value={field.value}
        onCommit={(value) => applyOp(setHeaderField(field.key, value))}
      />
      <RemoveButton
        remove={{
          title: t("galaxy.header.remove_label", { key: field.key }),
          label: t("galaxy.header.remove_label", { key: field.key }),
          run: () => applyOp(removeHeaderField(field.key)),
        }}
      />
    </div>
  );
}

/** A key the file states more than once: the op names the key, so only the first row edits it. */
function RepeatedRow({ field }: { field: HeaderField }) {
  const t = useT();
  return (
    <div className="ins-header-row repeated" title={t(DUPLICATE_KEY_TITLE)}>
      <span className="k mono">{field.key}</span>
      <span className="mono muted">{field.value}</span>
    </div>
  );
}

function AddHeaderRow({ header }: { header: readonly HeaderField[] }) {
  const t = useT();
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
          aria-label={t("galaxy.header.new_key_label")}
          placeholder={t("galaxy.header.new_key_placeholder")}
          value={key}
          onChange={(e) => setKey(e.target.value)}
        />
        <input
          className="mono"
          aria-label={t("galaxy.header.new_value_label")}
          placeholder={t("galaxy.header.new_value_placeholder")}
          value={value}
          onChange={(e) => setValue(e.target.value)}
        />
        <button type="button" disabled={key.trim() === "" || taken} onClick={add}>
          {t("galaxy.header.add")}
        </button>
      </div>
      {taken && <div className="muted ins-hint">{t(KEY_TAKEN)}</div>}
    </>
  );
}

/** `Seats N · 1st Player P · reserved A, C · Sol · safe AI empires K`, parts dropped while zero. */
function seatSummaryLine({ seats, preferred, reserved, sol, safeAi }: SeatSummary): string | null {
  if (seats === 0) return null;
  const parts = [text("galaxy.seats.seats", { n: seats })];
  if (preferred > 0) parts.push(text("galaxy.seats.first_player", { n: preferred }));
  if (reserved.length > 0)
    parts.push(text("galaxy.seats.reserved", { names: listed(reserved, "comma") }));
  if (sol) parts.push(text("ops.seat.sol"));
  if (safeAi > 0) parts.push(text("galaxy.seats.safe_ai", { n: safeAi }));
  return parts.join(" · ");
}

/** The name the game lists the scenario under, at the top of its Galaxy page. */
function NameField({ header }: { header: readonly HeaderField[] }) {
  const t = useT();
  return (
    <>
      <div className="ins-map-name">
        <span className="k">{t("galaxy.name.label")}</span>
        <TextField
          kind="text"
          label={t("galaxy.name.label")}
          value={scenarioHeaderName(header) ?? ""}
          onCommit={(value) => {
            const op = setScenarioName(value);
            if (op !== null) applyOp(op);
          }}
        />
      </div>
      <div className="muted ins-hint">{t(NAME_HINT)}</div>
    </>
  );
}

/**
 * Every key the scenario's own header holds that neither the Name field nor the game setup grid
 * edits, in file order, duplicates as the file writes them. A repeated `name` shows as a repeated
 * row, since the Name field edits the first.
 */
function HeaderSection({ header }: { header: readonly HeaderField[] }) {
  const t = useT();
  const handled = handledKeys(header);
  const name = header.findIndex((field) => field.key === "name");
  const raw = header.filter((field, i) => i !== name && !handled.has(field.key));
  return (
    <Section id="galaxy.header" title={t("galaxy.header.title")} count={raw.length} startClosed>
      {raw.map((field, i) => {
        const repeated = field.key === "name" || isRepeatedKey(raw, i);
        const note = repeated ? undefined : HEADER_KEY_NOTES[field.key];
        return (
          <Fragment key={headerRowKey(field, i)}>
            {repeated ? <RepeatedRow field={field} /> : <HeaderRow field={field} />}
            {note !== undefined && <div className="muted ins-hint">{t(note)}</div>}
          </Fragment>
        );
      })}
      <AddHeaderRow header={header} />
    </Section>
  );
}

/** Nothing selected: the save itself, and what to do next. */
export function GalaxyView() {
  const t = useT();
  const meta = useFileSessionStore((s) => s.meta);
  const title = useFileSessionStore((s) => s.title);
  const kind = useFileSessionStore((s) => s.kind);
  const ownHeader = useCanEdit("header");
  const scripted = useCanEdit("scripts");
  const lgateEditable = useCanEdit("lgate");
  const datable = useCanEdit("set_date");
  const prepares = useCanEdit("prepare");
  const path = useFileSessionStore((s) => s.path);
  const cloud = useFileSessionStore((s) => s.cloud);
  const countsIssue = useIssuesStore(
    (s) => s.issues.find((issue) => issue.code === "header_empire_count") ?? null,
  );
  const requestFit = useEditorStore((s) => s.requestFit);
  const galaxy = useGalaxyStore((s) => s.galaxy);
  const header = useGalaxyStore((s) => s.header);
  const systems = useGalaxyStore((s) => s.systems);
  const countries = useGalaxyStore((s) => s.countries);
  const nebulae = useGalaxyStore((s) => s.nebulae);
  const lgate = useGalaxyStore((s) => s.lgate);
  const settings = useGalaxyStore((s) => s.settings);
  const globalFlags = useGalaxyStore((s) => s.globalFlags);
  const kaleidoscope = useGalaxyStore((s) => s.kaleidoscope);
  const globalEditable = useFileSessionStore((s) => editsFlags(documentCapabilities(s), "galaxy"));
  const warring = useFileSessionStore((s) =>
    supports(documentCapabilities(s), capabilityFor("country")),
  );
  const bypasses = useShownBypasses().length;
  const placed = useGameDataStore((s) => s.scenarioBypasses);
  const paint = usePaintLayer();
  const setup = useSetupScreen();
  useGalaxyVersion();

  const random = scripted ? randomBypassLine(placed) : null;
  const seatsLine = paint ? seatSummaryLine(seatSummary(systems.values())) : null;
  const components = galaxyIslandCount(systems);
  if (galaxy === null) return <Empty>{t("galaxy.view.open_a_save")}</Empty>;
  const name = title ?? t("galaxy.view.default_title");
  if (setup) {
    return (
      <div className="prep-setup">
        <PageHead name={name} />
        <PrepareSection setup />
      </div>
    );
  }
  return (
    <>
      <PageHead
        name={name}
        sub={meta === null ? DOCUMENT_KINDS[kind ?? "save"].noMetaLine : meta.version}
      />
      {ownHeader && <NameField header={header} />}
      {datable && meta !== null && <DateBlock date={meta.date} />}
      {settings !== null && <SaveSetupBlock settings={settings} />}
      {prepares && <PrepareSection />}
      {lgateEditable && lgate !== null && <LGateBlock lgate={lgate} />}
      {globalEditable && (
        <FlagsBlock holder={{ kind: "galaxy" }} flags={globalFlags} system={null} />
      )}
      {warring && <PowersSection />}
      <Section id="galaxy.counts" title={t("galaxy.counts.title")}>
        <Properties>
          <PropertyRow label={t("galaxy.counts.systems")}>{systems.size}</PropertyRow>
          <PropertyRow label={t("galaxy.counts.hyperlanes")}>
            {galaxyLaneCount(systems)}
          </PropertyRow>
          <PropertyRow label={t("galaxy.counts.empires")}>{countries.size}</PropertyRow>
          <PropertyRow label={t("galaxy.counts.nebulae")}>{nebulae.length}</PropertyRow>
          <PropertyRow label={t("galaxy.counts.bypasses")}>{bypasses}</PropertyRow>
          <PropertyRow label={t("galaxy.counts.components")}>
            {components}
            {components > 1 && (
              <>
                {" "}
                <button
                  type="button"
                  className="link"
                  title={t("galaxy.counts.join_title")}
                  onClick={() => void joinIslands()}
                >
                  {t("galaxy.counts.join")}
                </button>
              </>
            )}
          </PropertyRow>
          <PropertyRow label={t("galaxy.counts.radius")}>{galaxy.galaxy_radius}</PropertyRow>
          {kaleidoscope && (
            <PropertyRow label={t("galaxy.counts.kaleidoscope")} title={t(KALEIDOSCOPE_TITLE)}>
              {t(KALEIDOSCOPE_VALUE)}
            </PropertyRow>
          )}
          {ownHeader && (
            <PropertyRow
              label={t("galaxy.counts.core_radius")}
              title={t("galaxy.counts.core_radius_title")}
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
      <Section id="galaxy.file" title={t("galaxy.file.title")}>
        <Properties>
          <PropertyRow label={t("galaxy.name.label")}>
            {path === null ? t("galaxy.file.not_saved") : fileName(path)}
          </PropertyRow>
          <PropertyRow label={t("galaxy.file.path")} mono>
            {path ?? "—"}
          </PropertyRow>
        </Properties>
        {cloud && <div className="ins-warn">{t("galaxy.file.cloud_warning")}</div>}
      </Section>
      <Section id="galaxy.next" title={t("galaxy.next.title")}>
        <div className="ins-actions">
          <button type="button" onClick={() => requestFit()}>
            {t("galaxy.next.fit")}
          </button>
        </div>
        <div className="muted ins-hint">{t("galaxy.next.hint")}</div>
      </Section>
    </>
  );
}
