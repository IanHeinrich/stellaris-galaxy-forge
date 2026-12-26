import { MAP_PREVIEW_NOTE, OUTCOME_LABELS, type Outcome } from "../../lib/scenario/prepareCopy";
import { toCss } from "../../lib/visual/color";
import { OUTCOME_COLORS, OUTCOME_STROKE } from "../../lib/visual/outcomeColors";
import { useT } from "../../store/app/languageStore";
import { shownProjection, systemOutcomes, usePrepareStore } from "../../store/prepareStore";
import "./chrome.css";
import "../panels.css";

const OUTCOMES: readonly Outcome[] = ["seat", "zone"];

/**
 * What the map's rings mean, at its bottom right, with how many systems have each, while the map
 * shows at least one new starting position or fallen empire zone; and a note while the map shows
 * the galaxy as the choices leave it.
 */
export function PrepareLegend() {
  const t = useT();
  const shown = usePrepareStore((s) => s.outcomeShown);
  const preview = usePrepareStore((s) => s.preview);
  const projected = usePrepareStore((s) => shownProjection(s) !== null);
  if (!shown || preview === null) return null;
  const counts = new Map<Outcome, number>();
  for (const outcome of systemOutcomes({ preview }).values()) {
    counts.set(outcome, (counts.get(outcome) ?? 0) + 1);
  }
  if (counts.size === 0 && !projected) return null;
  return (
    <div
      className="prepare-legend pop-surface"
      role="note"
      aria-label={t("chrome.prepare_legend.label")}
    >
      {projected && <div className="muted">{t(MAP_PREVIEW_NOTE)}</div>}
      {OUTCOMES.filter((outcome) => counts.has(outcome)).map((outcome) => (
        <div key={outcome} className="prepare-legend-row">
          <span
            className="prepare-legend-ring"
            style={{
              borderColor: toCss(OUTCOME_COLORS[outcome]),
              borderWidth: OUTCOME_STROKE.width,
            }}
            aria-hidden="true"
          />
          <span>{t(OUTCOME_LABELS[outcome])}</span>
          <span className="muted">{counts.get(outcome)}</span>
        </div>
      ))}
    </div>
  );
}
