import { laneLabel } from "../../../lib/names";
import { useSystemNames } from "../../../store/browserRows";
import { useEditorStore } from "../../../store/editorStore";
import { useCanEdit } from "../../../store/fileSessionStore";
import { useGalaxyStore } from "../../../store/galaxyStore";
import { useT } from "../../../store/languageStore";
import type { ContextTarget } from "../../../store/mapChromeStore";
import { MenuFrame, type Frame } from "./MenuFrame";
import { MenuItem } from "./MenuItem";

/** The menu on a hyperlane: cutting it, and resetting a length a move left stale. */
export function LaneMenu({
  target,
  frame,
}: {
  target: Extract<ContextTarget, { kind: "lane" }>;
  frame: Frame;
}) {
  const t = useT();
  const applyOp = useEditorStore((s) => s.applyOp);
  const applySymmetric = useEditorStore((s) => s.applySymmetric);
  const preventLanes = useEditorStore((s) => s.preventLanes);
  const systems = useGalaxyStore((s) => s.systems);
  const canPrevent = useCanEdit("create_systems");
  const { a, b } = target.lane;
  const named = useSystemNames([a, b]);

  const lane = systems.get(a)?.lanes.find((l) => l.to === b);
  const canReset = lane?.stale ?? false;
  const gone = !systems.has(a) || !systems.has(b);
  const label = laneLabel(named[0], named[1]);
  return (
    <MenuFrame {...frame} label={label}>
      <div className="context-menu-header">{label}</div>
      <MenuItem
        disabled={gone}
        title={gone ? t("overlays.menu.lane_gone") : undefined}
        sends="RemoveLane"
        run={() => applySymmetric({ type: "RemoveLane", a, b })}
      >
        {t("overlays.menu.cut")}
      </MenuItem>
      {canPrevent && (
        <MenuItem
          disabled={gone}
          title={gone ? t("overlays.menu.lane_gone") : undefined}
          sends={["RemoveLane", "PreventLane"]}
          run={() => preventLanes([[a, b]])}
        >
          {t("overlays.menu.cut_and_prevent")}
        </MenuItem>
      )}
      {canReset && (
        <MenuItem
          sends="NormaliseLaneLength"
          run={() => applyOp({ type: "NormaliseLaneLength", a, b })}
        >
          {t("overlays.menu.reset_length")}
        </MenuItem>
      )}
    </MenuFrame>
  );
}
