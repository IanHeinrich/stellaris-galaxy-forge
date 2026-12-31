import { takesCentre } from "../../../lib/shapes/extras";
import { hasEdgeRow } from "../../../lib/shapes/placement";
import { ARRANGE_LANE_CHOICES, arrangeLaneRow, SHAPE_OPTIONS } from "../../../lib/shapes/shapeCopy";
import type { ShapePurpose, ShapeSettings } from "../../../lib/shapes/types";
import { TOOL_OPTIONS } from "../../../lib/toolCopy";
import { useT } from "../../../store/app/languageStore";
import { useToolStore } from "../../../store/toolStore";
import { CheckOption, LaneDensityOption, LaneModeSelect } from "../toolFields";
import { RadioButtons } from "./RadioButtons";
import { Section, type SectionProps } from "./shapePanel";

/** The new lanes' options: which lanes, how many, along the edge, and spokes once there is a centre system. */
function LaneOptions({
  settings,
  purpose,
}: {
  settings: ShapeSettings;
  purpose: ShapePurpose["kind"];
}) {
  const setShapeLanes = useToolStore((s) => s.setShapeLanes);
  const setShapeExtras = useToolStore((s) => s.setShapeExtras);
  const { lanes, fill, extras } = settings;
  return (
    <>
      <LaneModeSelect value={lanes.mode} onChange={(mode) => setShapeLanes({ mode })} />
      {lanes.mode !== "off" && (
        <>
          <LaneDensityOption />
          <CheckOption
            copy={TOOL_OPTIONS.laneIslands}
            checked={lanes.islands}
            onChange={(islands) => setShapeLanes({ islands })}
          />
        </>
      )}
      {hasEdgeRow(settings.shape, fill) && (
        <CheckOption
          copy={SHAPE_OPTIONS.follow}
          checked={lanes.follow}
          onChange={(follow) => setShapeLanes({ follow })}
        />
      )}
      {takesCentre(settings, purpose) && extras.centre !== "none" && (
        <CheckOption
          copy={SHAPE_OPTIONS.spokes}
          checked={extras.centre === "spokes"}
          onChange={(on) => setShapeExtras({ centre: on ? "spokes" : "system" })}
        />
      )}
    </>
  );
}

/** The lanes the shape lays; arranging, first what becomes of the lanes between the selected systems. */
export function LanesSection({ section, panel }: SectionProps) {
  const t = useT();
  const setArrangeLanes = useToolStore((s) => s.setArrangeLanes);
  const setArrangeAlsoOuter = useToolStore((s) => s.setArrangeAlsoOuter);
  const setArrangeTogether = useToolStore((s) => s.setArrangeTogether);
  const { settings, arranging } = panel;
  return (
    <Section section={section}>
      {arranging && (
        <RadioButtons
          className="segmented joined"
          label={t("chrome.shape.arrange_lanes")}
          value={arranging.lanes}
          onPick={setArrangeLanes}
          choices={ARRANGE_LANE_CHOICES.map((c) => {
            const row = arrangeLaneRow(c);
            return { value: c, label: t(row.label), title: t(row.title) };
          })}
        />
      )}
      {arranging && (
        <CheckOption
          copy={SHAPE_OPTIONS.together}
          checked={arranging.together}
          onChange={setArrangeTogether}
        />
      )}
      {(arranging === null || arranging.lanes === "rebuild") && (
        <LaneOptions settings={settings} purpose={arranging ? "arrange" : "add"} />
      )}
      {arranging && arranging.lanes !== "keep" && (
        <CheckOption
          copy={SHAPE_OPTIONS.alsoOuter}
          checked={arranging.alsoOuter}
          onChange={setArrangeAlsoOuter}
        />
      )}
    </Section>
  );
}
