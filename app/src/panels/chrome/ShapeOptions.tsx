import type { ComponentType, ReactNode } from "react";
import { copies } from "../../lib/geometry/symmetry";
import { messageText, msg } from "../../lib/i18n";
import { PLACEMENT_RULES, shapePath, type PlacementPath } from "../../lib/placement/rules";
import { appliedExtras } from "../../lib/shapes/extras";
import {
  ARRANGE_HINT,
  arrangeLabel,
  PLACE_HINT,
  placeLabel,
  SHAPE_OPTIONS,
  SHAPE_SECTIONS,
  symmetryHint,
  type ShapeSection,
} from "../../lib/shapes/shapeCopy";
import type { PendingShape } from "../../lib/shapes/types";
import { iconTitle } from "../../lib/toolCopy";
import { useT } from "../../store/app/languageStore";
import { placePendingShape } from "../../store/editor/shapeEdits";
import { needsStarClasses, shapeRefusal, useShapePreview } from "../../store/editor/shapePreview";
import { rememberedFor } from "../../store/editor/toolStore.shape";
import { useFileSessionStore } from "../../store/fileSessionStore";
import { useGameDataStore } from "../../store/gameDataStore";
import { useToolStore } from "../../store/toolStore";
import { Glyph } from "../Glyph";
import { choiceOf } from "./symmetryChoices";
import { ExactValues } from "./tools/ShapeExact";
import { FormSection } from "./tools/ShapeForm";
import { FillSection, KindSection } from "./tools/ShapeKindFill";
import { LanesSection } from "./tools/ShapeLanes";
import type { SectionProps, ShapePanel } from "./tools/shapePanel";
import { SystemsSection } from "./tools/ShapeSystems";
import "./chrome.css";
import "./tools/tools.css";

/** Place, or Arrange, with `children` beside it, and why it is off on a line below. */
function PlaceButton({
  path,
  arranging,
  children,
}: {
  path: PlacementPath;
  arranging: boolean;
  children: ReactNode;
}) {
  const t = useT();
  const preview = useShapePreview();
  const gameData = useGameDataStore((s) => s.status === "ready");
  const refusal = preview && shapeRefusal(preview, path);
  // With game data loaded, the star classes are only a moment away.
  const reason = preview && gameData && needsStarClasses(preview, path) ? null : refusal;
  const label =
    preview === null
      ? t("chrome.shape.place")
      : preview.arranged
        ? arrangeLabel(preview.arranged.count)
        : placeLabel(preview);
  return (
    <>
      <button
        type="button"
        className="primary"
        disabled={preview === null || preview.points.length === 0 || refusal !== null}
        title={reason ?? t(arranging ? ARRANGE_HINT : PLACE_HINT)}
        onClick={() => void placePendingShape()}
      >
        {label}
      </button>
      {children}
      {reason && <span className="tool-hint warn">{reason}</span>}
    </>
  );
}

/** Whether Shuffle changes `pending`: a scattered fill, or a band or wobble, draws from its seed. */
function drawsAtRandom(pending: PendingShape): boolean {
  const { band, wobble } = appliedExtras(pending);
  return pending.fill.kind === "scattered" || band > 1 || wobble > 0;
}

const SECTION_BODIES: Record<ShapeSection, ComponentType<SectionProps>> = {
  shape: KindSection,
  fill: FillSection,
  form: FormSection,
  systems: SystemsSection,
  lanes: LanesSection,
};

/** Says the shape is being copied, while the global symmetry is on. */
function SymmetryNote() {
  const t = useT();
  const symmetry = useToolStore((s) => s.symmetry);
  if (symmetry.kind === "off") return null;
  return (
    <span className="tool-hint muted" title={symmetryHint()}>
      {t("chrome.shape.symmetry_note", {
        label: t(SHAPE_OPTIONS.symmetry.label),
        choice: messageText(choiceOf(symmetry).label),
        copies: msg("counts.copy", { n: copies(symmetry) }),
      })}
    </span>
  );
}

/** Two crossing arrows: Shuffle. */
const SHUFFLE_GLYPH =
  "M2 5h2.2c3.6 0 4 6 7.6 6H14M2 11h2.2c1.4 0 2.3-.9 3-2M8.8 7c.7-1.1 1.6-2 3-2H14M12 3l2 2-2 2M12 9l2 2-2 2";

/**
 * The Shape tool's options: the shape, its fill, its size and form, its systems, its lanes and
 * Place. With nothing pending they set what the next shape drawn starts from. Arranging, the count
 * is the selection's and the lanes section is about the selection's own lanes.
 */
export function ShapeOptions() {
  const t = useT();
  const pending = useToolStore((s) => s.pendingShape);
  const memory = useToolStore((s) => s.shapeMemory);
  const shuffle = useToolStore((s) => s.shuffleShape);
  const path = useFileSessionStore((s) => shapePath(s.capabilities));
  if (path === null) return null;
  const rules = PLACEMENT_RULES[path];
  const settings = pending ?? rememberedFor(memory);
  const arranging = pending?.purpose.kind === "arrange" ? pending.purpose : null;
  const panel: ShapePanel = {
    settings,
    pending,
    path,
    rules,
    arranging,
    stars: pending?.stars ?? memory.stars,
    skipNear: pending?.skipNear ?? memory.skipNear,
  };
  return (
    <div className="shape-options">
      {SHAPE_SECTIONS.map((section) => {
        const Body = SECTION_BODIES[section];
        return <Body key={section} section={section} panel={panel} />;
      })}
      {pending && <ExactValues settings={settings} rules={rules} arranging={arranging !== null} />}
      <SymmetryNote />
      <div className="shape-foot">
        {pending ? (
          <PlaceButton path={path} arranging={arranging !== null}>
            {drawsAtRandom(pending) && (
              <button
                type="button"
                className="shape-shuffle"
                title={iconTitle(SHAPE_OPTIONS.shuffle.label, SHAPE_OPTIONS.shuffle.hint)}
                aria-label={t(SHAPE_OPTIONS.shuffle.label)}
                onClick={() => shuffle()}
              >
                <Glyph className="shape-glyph">
                  <path d={SHUFFLE_GLYPH} />
                </Glyph>
              </button>
            )}
            <span className="muted">
              {t(arranging ? "chrome.shape.esc_moves_nothing" : "chrome.shape.esc_drops")}
            </span>
          </PlaceButton>
        ) : (
          <span className="tool-hint muted">{t("chrome.shape.drag_hint")}</span>
        )}
      </div>
    </div>
  );
}
