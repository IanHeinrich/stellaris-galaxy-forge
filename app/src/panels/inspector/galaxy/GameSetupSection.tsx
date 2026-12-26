import { Fragment } from "react";
import type { HeaderField } from "../../../generated/HeaderField";
import { issueMessage, type AppIssue } from "../../../lib/issues";
import type { MessageKey } from "../../../lib/i18n";
import { valueOf } from "../../../lib/read";
import { applyOp } from "../../../store/editor/editorEdits";
import { useFeZoneFitStore } from "../../../store/editor/feZoneEdits";
import { hasGameData, useGameDataStore } from "../../../store/gameDataStore";
import { updateEmpireCounts } from "../../../store/editor/headerEdits";
import { useT } from "../../../store/app/languageStore";
import { requestRegistry, useRegistry } from "../../../store/gameData/registryReads";
import { dropRepeat } from "../../keys";
import { ReadLine } from "../../ReadLine";
import { Section } from "../parts";
import {
  LOAD_SHAPES_HINT,
  NO_SHAPES_HINT,
  SCRIPTS_LINE_TITLE,
  setupViews,
  SHAPES_LABEL,
  SHAPES_TITLE,
  shapeChoices,
  toggleShape,
  UNKNOWN_SHAPE_SUFFIX,
  type SetupView,
} from "./gameSetup";
import { BoundCells, ScalarCell } from "./SetupCells";

function SetupRow({ view }: { view: SetupView }) {
  const t = useT();
  const { row } = view;
  return (
    <>
      <span className="k">{t(row.label)}</span>
      <BoundCells view={view} applyOp={applyOp} />
      <ScalarCell
        label={t("galaxy.setup.default_label", { label: t(row.label) })}
        keyName={row.default}
        reading={view.default}
        decimals={row.decimals ?? false}
        applyOp={applyOp}
      />
    </>
  );
}

/**
 * The shapes the header names, one checkbox each. While the game data's list is read again its old
 * rows stay, disabled, since a shape ticked in them could be one it no longer has.
 */
function ShapesRow({ header }: { header: readonly HeaderField[] }) {
  const t = useT();
  const ready = useGameDataStore(hasGameData);
  const read = useRegistry("galaxyShapes");
  const held = useGameDataStore((s) => s.heldLists.galaxyShapes);
  const waiting = ready && read.kind === "waiting";
  const choices = shapeChoices(header, valueOf(waiting && held ? held : read));
  return (
    <>
      <div className="ins-shapes" title={t(SHAPES_TITLE)}>
        <span className="k">{t(SHAPES_LABEL)}</span>
        <div className="ins-shape-list">
          {choices.map((choice) => (
            <label key={choice.name} className="ins-shape">
              <input
                type="checkbox"
                aria-label={t("galaxy.shapes.shape_label", { name: choice.name })}
                checked={choice.ticked}
                disabled={waiting}
                onChange={() => applyOp(toggleShape(choices, choice.name))}
              />
              <span className="mono">{choice.name}</span>
              {!choice.known && (
                <>
                  {" "}
                  <span className="muted">{t(UNKNOWN_SHAPE_SUFFIX)}</span>
                </>
              )}
            </label>
          ))}
        </div>
      </div>
      {!ready && <div className="muted ins-hint">{t(LOAD_SHAPES_HINT)}</div>}
      {ready && (
        <ReadLine
          read={read}
          waiting={t("galaxy.shapes.reading")}
          className="muted ins-hint"
          onRetry={() => requestRegistry("galaxyShapes")}
        />
      )}
      {!choices.some((choice) => choice.ticked) && (
        <div className="ins-warn">{t(NO_SHAPES_HINT)}</div>
      )}
    </>
  );
}

/** The validator's word on the header's empire counts, and the button that rewrites them. */
function EmpireCounts({ issue }: { issue: AppIssue }) {
  const t = useT();
  return (
    <>
      <div className="ins-warn">{issueMessage(issue)}</div>
      <div className="ins-actions">
        <button
          type="button"
          title={t("galaxy.setup.update_counts_title")}
          onClick={() => void updateEmpireCounts()}
        >
          {t("galaxy.setup.update_counts")}
        </button>
      </div>
    </>
  );
}

/** The button that asks how many of the mod's automatic zones to place, spread across the map. */
function FeZoneFit() {
  const t = useT();
  const promptFeZoneFit = useFeZoneFitStore((s) => s.ask);
  return (
    <div className="ins-actions">
      <button
        type="button"
        title={t("galaxy.setup.fit_zones_title")}
        onClick={() => void promptFeZoneFit()}
        onKeyDown={dropRepeat}
      >
        {t("galaxy.setup.fit_zones")}
      </button>
    </div>
  );
}

/** The row the scripts line sits under: the last of the bypass rows the day-one events add to. */
const SCRIPTS_LINE_AFTER: MessageKey = "galaxy.setup.row_gateways";

/** The counts the new-game screen reads from the header, as a grid of min, max and default. */
export function GameSetupSection({
  header,
  paint,
  seatsLine,
  scriptsLine,
  countsIssue,
}: {
  header: readonly HeaderField[];
  paint: boolean;
  seatsLine: string | null;
  /** What the scripts add to the bypass counts, from `randomBypassLine`. */
  scriptsLine: string | null;
  countsIssue: AppIssue | null;
}) {
  const t = useT();
  const views = setupViews(header);
  return (
    <Section id="galaxy.setup" title={t("galaxy.setup.title")}>
      <div className="ins-setup">
        <span />
        <span className="ins-setup-head">{t("galaxy.setup.head_min")}</span>
        <span className="ins-setup-head">{t("galaxy.setup.head_max")}</span>
        <span className="ins-setup-head">{t("galaxy.setup.head_default")}</span>
        {views.map((view) => (
          <Fragment key={view.row.label}>
            <SetupRow view={view} />
            {scriptsLine !== null && view.row.label === SCRIPTS_LINE_AFTER && (
              <div className="muted ins-hint ins-setup-note" title={t(SCRIPTS_LINE_TITLE)}>
                {t("galaxy.setup.scripts_line", { line: scriptsLine })}
              </div>
            )}
          </Fragment>
        ))}
      </div>
      {views.flatMap((view) =>
        view.hints.map((hint) => (
          <div className="ins-warn" key={hint}>
            {hint}
          </div>
        )),
      )}
      <ShapesRow header={header} />
      {paint && seatsLine !== null && <div className="muted ins-hint">{seatsLine}</div>}
      {countsIssue !== null && <EmpireCounts issue={countsIssue} />}
      {paint && <FeZoneFit />}
    </Section>
  );
}
