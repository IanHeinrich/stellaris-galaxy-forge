import type { SystemDetails } from "../../../../generated/SystemDetails";
import { useSystemBodyNamer } from "../../../useBodyName";
import { removeLineOp, strayLines } from "../../../../lib/details/orbitLines";
import { rounded } from "../../../../lib/details/orbits";
import { useEditorStore } from "../../../../store/editorStore";
import { useT } from "../../../../store/languageStore";
import { EditButton } from "../../../EditControls";
import { EditRow } from "../../../EditField";
import { Section } from "../../parts";

/**
 * The system's orbit lines that no body's orbit keeps, each with its Remove: a body's own line is
 * edited on its page.
 */
export function OrbitLineSection({ details }: { details: SystemDetails }) {
  const t = useT();
  const nameOf = useSystemBodyNamer(details.id);
  const applyOp = useEditorStore((s) => s.applyOp);
  const lines = strayLines(details);
  if (lines.length === 0) return null;
  return (
    <Section id="system.orbitLines" title={t("system.orbit_lines.title")} count={lines.length}>
      <div className="edit-grid">
        {lines.map((line) => {
          const orbit = String(rounded(line.orbit));
          return (
            <EditRow key={line.id} label={t("system.orbit_lines.orbit", { orbit })}>
              <span className="sys-belt-radius">
                <span>
                  {line.around === null
                    ? t("system.orbit_lines.no_body")
                    : t("system.orbit_lines.no_body_around", {
                        name: nameOf(line.around) ?? `#${line.around}`,
                      })}
                </span>
                <EditButton
                  sends="RemoveOrbitalLine"
                  className="link"
                  title={t("system.orbit_lines.remove_title")}
                  aria-label={t("system.orbit_lines.remove_label", { orbit })}
                  onClick={() => void applyOp(removeLineOp(details.id, line.id))}
                >
                  ×
                </EditButton>
              </span>
            </EditRow>
          );
        })}
      </div>
    </Section>
  );
}
