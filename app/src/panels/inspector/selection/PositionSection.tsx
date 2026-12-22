import { useState } from "react";
import { ROTATE_TURNS } from "../../../lib/rotation";
import { ARRANGE_IN_SHAPE, ROTATE_NOTE } from "../../../lib/selectionCopy";
import { typedNumber } from "../../../lib/text";
import { useEditorStore } from "../../../store/editorStore";
import { useCanEdit } from "../../../store/fileSessionStore";
import { useT } from "../../../store/languageStore";
import { ArrangeButton, SwapSystemsButton } from "../../BulkActions";
import { useArrange } from "../../useSelectionActions";
import { BulkHeight } from "../../BulkHeight";
import { EditButton } from "../../EditControls";
import { EditBlock, EditNote, EditRow, TextField, ToggleField } from "../../EditField";
import { Section } from "../parts";

/** Several systems selected: where they sit, turned together, raised or laid onto a shape. */
export function PositionSection() {
  const selection = useEditorStore((s) => s.selection);
  const heights = useCanEdit("system_heights");
  const t = useT();
  return (
    <Section id="selection.position" title={t("selection.position.title")}>
      <RotateBlock />
      {heights && <BulkHeight ids={selection} />}
      <ShapeBlock ids={selection} />
      {selection.length === 2 && (
        <EditBlock title={t("selection.position.swap")}>
          <SwapSystemsButton className="edit-wide" a={selection[0]} b={selection[1]} />
        </EditBlock>
      )}
    </Section>
  );
}

/** Turns the selection about the pivot by a typed angle or a quarter or half turn. */
function RotateBlock() {
  const rotatePivot = useEditorStore((s) => s.rotatePivot);
  const rotateNebulae = useEditorStore((s) => s.rotateNebulae);
  const setRotatePivot = useEditorStore((s) => s.setRotatePivot);
  const setRotateNebulae = useEditorStore((s) => s.setRotateNebulae);
  const rotateSelection = useEditorStore((s) => s.rotateSelection);
  const [degrees, setDegrees] = useState(45);
  const t = useT();

  const turn = (by: number) => void rotateSelection(by);
  return (
    <EditBlock title={t("selection.position.rotate")}>
      <EditRow label={t("selection.position.degrees")}>
        <span
          className="rotate-angle"
          onKeyDown={(e) => {
            // Runs after the field's own Enter, which commits the draft: the typed text applies once.
            if (e.key !== "Enter" || !(e.target instanceof HTMLInputElement)) return;
            const typed = typedNumber(e.target.value);
            if (typed !== null) turn(typed);
          }}
        >
          <TextField
            kind="number"
            label={t("selection.position.degrees")}
            sends={null}
            title={t("selection.position.degrees_hint")}
            value={degrees}
            onCommit={setDegrees}
          />
          <EditButton sends="RotateSystems" onClick={() => turn(degrees)}>
            {t("selection.position.rotate_button")}
          </EditButton>
        </span>
      </EditRow>
      <div
        className="rotate-turns edit-wide"
        role="group"
        aria-label={t("selection.position.quick_turns")}
      >
        {ROTATE_TURNS.map(({ label, degrees: by }) => (
          <EditButton sends="RotateSystems" key={label} onClick={() => turn(by)}>
            {t(label)}
          </EditButton>
        ))}
      </div>
      <ToggleField
        label={t("selection.position.nebulae_too")}
        sends={null}
        title={t("selection.position.nebulae_hint")}
        checked={rotateNebulae}
        onChange={setRotateNebulae}
      />
      {rotatePivot !== null && (
        <EditRow label={t("selection.position.pivot")}>
          <span className="rotate-pivot">
            {t("selection.position.pivot_moved")}
            <button
              type="button"
              className="link"
              title={t("selection.position.centre_hint")}
              onClick={() => setRotatePivot(null)}
            >
              {t("selection.position.centre")}
            </button>
          </span>
        </EditRow>
      )}
      <EditNote>{t(ROTATE_NOTE)}</EditNote>
    </EditBlock>
  );
}

/** Opens the Shape tool to lay the selection onto a shape, where the bar mode offers it. */
function ShapeBlock({ ids }: { ids: readonly number[] }) {
  const t = useT();
  if (useArrange(ids) === null) return null;
  return (
    <EditBlock title={t("selection.position.shape")}>
      <ArrangeButton className="edit-wide" ids={ids} label={t(ARRANGE_IN_SHAPE)} />
    </EditBlock>
  );
}
