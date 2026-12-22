import { Fragment, useEffect } from "react";
import type { HeaderField } from "../../../generated/HeaderField";
import { issueMessage, type AppIssue } from "../../../lib/issues";
import type { MessageKey } from "../../../lib/i18n";
import { useEditorStore } from "../../../store/editorStore";
import { useGameDataStore } from "../../../store/gameDataStore";
import { useT } from "../../../store/languageStore";
import { EditButton, EditInput } from "../../EditControls";
import { useApplyOp } from "../../useApplyOp";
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
  const applyOp = useApplyOp();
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

/** The shapes the header names, one checkbox each. */
function ShapesRow({ header }: { header: readonly HeaderField[] }) {
  const t = useT();
  const applyOp = useApplyOp();
  const ready = useGameDataStore((s) => s.status === "ready");
  const shapes = useGameDataStore((s) => s.galaxyShapes);
  // Reading the install again once game data is ready is what fills the list in.
  useEffect(() => void useGameDataStore.getState().loadGalaxyShapes(), [ready]);
  const choices = shapeChoices(header, shapes);
  return (
    <>
      <div className="ins-shapes" title={t(SHAPES_TITLE)}>
        <span className="k">{t(SHAPES_LABEL)}</span>
        <div className="ins-shape-list">
          {choices.map((choice) => (
            <label key={choice.name} className="ins-shape">
              <EditInput
                sends="SetHeaderList"
                type="checkbox"
                aria-label={t("galaxy.shapes.shape_label", { name: choice.name })}
                checked={choice.ticked}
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
      {shapes === null && <div className="muted ins-hint">{t(LOAD_SHAPES_HINT)}</div>}
      {!choices.some((choice) => choice.ticked) && (
        <div className="ins-warn">{t(NO_SHAPES_HINT)}</div>
      )}
    </>
  );
}

/** The validator's word on the header's empire counts, and the button that rewrites them. */
function EmpireCounts({ issue }: { issue: AppIssue }) {
  const t = useT();
  const updateEmpireCounts = useEditorStore((s) => s.updateEmpireCounts);
  return (
    <>
      <div className="ins-warn">{issueMessage(issue)}</div>
      <div className="ins-actions">
        <EditButton
          sends="SetHeaderKeys"
          title={t("galaxy.setup.update_counts_title")}
          onClick={() => void updateEmpireCounts()}
        >
          {t("galaxy.setup.update_counts")}
        </EditButton>
      </div>
    </>
  );
}

/** The button that asks how many of the mod's automatic zones to place, spread across the map. */
function FeZoneFit() {
  const t = useT();
  const promptFeZoneFit = useEditorStore((s) => s.promptFeZoneFit);
  return (
    <div className="ins-actions">
      <EditButton
        sends="SetFeZone"
        title={t("galaxy.setup.fit_zones_title")}
        onClick={() => void promptFeZoneFit()}
      >
        {t("galaxy.setup.fit_zones")}
      </EditButton>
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
