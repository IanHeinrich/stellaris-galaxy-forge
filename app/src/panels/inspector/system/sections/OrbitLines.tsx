import type { SystemDetails } from "../../../../generated/SystemDetails";
import { useSystemBodyNamer } from "../../../useBodyName";
import { removeLineOp, strayLines } from "../../../../lib/details/orbitLines";
import { rounded } from "../../../../lib/details/orbits";
import { useEditorStore } from "../../../../store/editorStore";
import { EditRow } from "../../../EditField";
import { Section } from "../../parts";

/**
 * The system's orbit lines that no body's orbit keeps, each with its Remove: a body's own line is
 * edited on its page.
 */
export function OrbitLineSection({ details }: { details: SystemDetails }) {
  const nameOf = useSystemBodyNamer(details.id);
  const applyOp = useEditorStore((s) => s.applyOp);
  const lines = strayLines(details);
  if (lines.length === 0) return null;
  return (
    <Section id="system.orbitLines" title="Orbit lines" count={lines.length}>
      <div className="edit-grid">
        {lines.map((line) => {
          const about =
            line.around === null ? "" : ` around ${nameOf(line.around) ?? `#${line.around}`}`;
          return (
            <EditRow key={line.id} label={`Orbit ${rounded(line.orbit)}`}>
              <span className="sys-belt-radius">
                <span>{`No body on it${about}`}</span>
                <button
                  type="button"
                  className="link"
                  title="Remove this orbit line"
                  aria-label={`Remove the orbit line at orbit ${rounded(line.orbit)}`}
                  onClick={() => void applyOp(removeLineOp(details.id, line.id))}
                >
                  ×
                </button>
              </span>
            </EditRow>
          );
        })}
      </div>
    </Section>
  );
}
