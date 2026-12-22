import { useState } from "react";
import {
  ARRANGE_ITEM,
  CUT_BETWEEN,
  ISOLATE_THEM,
  LINK_EVERY_PAIR_ITEM,
  LINK_NEARBY_ITEM,
  RESET_LENGTHS,
} from "../../../lib/selectionCopy";
import { useEditorStore } from "../../../store/editorStore";
import { useCanEdit } from "../../../store/fileSessionStore";
import { useT } from "../../../store/languageStore";
import {
  ArrangeButton,
  CountedButton,
  MarauderClanButton,
  SwapSystemsButton,
  WormholePairButton,
} from "../../BulkActions";
import { EditButton } from "../../EditControls";
import {
  previewedLanes,
  useBulkLanes,
  useLanePreview,
  useNearbyLanes,
  useSelectionDeletion,
} from "../../useSelectionActions";
import { LaneDensitySlider, LaneIslandsCheckbox } from "../../LaneDensitySlider";

/** The system menu's items for a selection it is part of: its lanes, its pair or clan, its shape and its removal. */
export function SelectionItems({ dismiss }: { dismiss: () => void }) {
  const t = useT();
  const selection = useEditorStore((s) => s.selection);
  const connectSelected = useEditorStore((s) => s.connectSelected);
  const cutLanesBetweenSelected = useEditorStore((s) => s.cutLanesBetweenSelected);
  const isolateSelected = useEditorStore((s) => s.isolateSelected);
  const resetSelectedLaneLengths = useEditorStore((s) => s.resetSelectedLaneLengths);
  const canCreate = useCanEdit("create_systems");
  const lanes = useBulkLanes();
  const deletion = useSelectionDeletion();
  const host = { dismiss, itemRole: "menuitem" } as const;
  return (
    <>
      <CountedButton
        {...host}
        label={t(LINK_EVERY_PAIR_ITEM)}
        sends="AddLanePairs"
        count={lanes.unlinked}
        refusal={lanes.everyPairRefusal}
        run={connectSelected}
      />
      <NearbyRow dismiss={dismiss} />
      <CountedButton
        {...host}
        label={t(CUT_BETWEEN)}
        sends="RemoveLanePairs"
        count={lanes.linked}
        run={cutLanesBetweenSelected}
      />
      <CountedButton
        {...host}
        label={t(ISOLATE_THEM)}
        sends="IsolateSystems"
        count={lanes.laned}
        run={isolateSelected}
      />
      {lanes.stale !== null && (
        <CountedButton
          {...host}
          label={t(RESET_LENGTHS)}
          sends="NormaliseLaneLengths"
          count={lanes.stale}
          run={resetSelectedLaneLengths}
        />
      )}
      {selection.length === 2 && <WormholePairButton {...host} a={selection[0]} b={selection[1]} />}
      {selection.length === 2 && <SwapSystemsButton {...host} a={selection[0]} b={selection[1]} />}
      {canCreate && selection.length === 3 && <MarauderClanButton {...host} ids={selection} />}
      <ArrangeButton {...host} ids={selection} label={t(ARRANGE_ITEM)} />
      {deletion !== null && (
        <EditButton
          sends="RemoveSystems"
          role="menuitem"
          onClick={() => {
            dismiss();
            deletion.run();
          }}
        >
          {deletion.kind === "systems"
            ? t("overlays.menu.delete_systems", { count: String(selection.length) })
            : deletion.label}
        </EditButton>
      )}
    </>
  );
}

/** Link nearby, under the Lane density it links at, previewing its lanes while hovered or focused. */
function NearbyRow({ dismiss }: { dismiss: () => void }) {
  const t = useT();
  const connectSelectedMesh = useEditorStore((s) => s.connectSelectedMesh);
  const [hovered, setHovered] = useState(false);
  const [focused, setFocused] = useState(false);
  const previewing = hovered || focused;
  const pairs = useNearbyLanes(true, previewing);
  useLanePreview(previewedLanes(previewing, pairs));
  return (
    <div
      className="mesh-row"
      onPointerEnter={() => setHovered(true)}
      onPointerLeave={() => setHovered(false)}
    >
      <label className="mesh-slider">
        <span className="muted">{t("overlays.menu.sparse")}</span>
        <LaneDensitySlider
          label={t("overlays.menu.lane_density")}
          onFocus={() => setFocused(true)}
          onBlur={() => setFocused(false)}
        />
        <span className="muted">{t("overlays.menu.dense")}</span>
      </label>
      <LaneIslandsCheckbox className="mesh-slider" />
      <EditButton
        sends="AddLanePairs"
        role="menuitem"
        disabled={pairs?.length === 0}
        onClick={() => {
          dismiss();
          void connectSelectedMesh();
        }}
      >
        {pairs === null
          ? t(LINK_NEARBY_ITEM)
          : t("fields.bulk.counted", { label: t(LINK_NEARBY_ITEM), count: String(pairs.length) })}
      </EditButton>
    </div>
  );
}
