import type { SystemNode } from "../../../../../generated/SystemNode";
import type { MessageKey } from "../../../../../lib/i18n";
import { linkedAnchors } from "../../../../../lib/feLinks";
import { useSystemNames } from "../../../../../store/browserRows";
import { useEditorStore } from "../../../../../store/editorStore";
import { usePaintLayer } from "../../../../../store/fileSessionStore";
import { useGalaxyStore } from "../../../../../store/galaxyStore";
import { useT } from "../../../../../store/languageStore";
import { EditButton } from "../../../../EditControls";
import { richMessage } from "../../../../richMessage";
import { Section } from "../../../parts";

export const FE_LINKS_INTRO: MessageKey = "system.fe_links.intro";

/**
 * The fallen empire zones a scenario system is linked to, by anchor, each with a way to the
 * anchor and a way out of the link. Shown only for a system that links to a zone and anchors
 * none; an anchor's own links are in its Fallen empire zone section.
 */
export function FeLinksSection({ system }: { system: SystemNode }) {
  const t = useT();
  const paint = usePaintLayer();
  const systems = useGalaxyStore((s) => s.systems);
  const select = useEditorStore((s) => s.select);
  const unlinkFromFeZone = useEditorStore((s) => s.unlinkFromFeZone);
  const anchors = system.fe_zone === null ? linkedAnchors(system, systems) : [];
  const names = useSystemNames(anchors.map((a) => a.id));
  if (!paint || anchors.length === 0) return null;
  return (
    <Section id="system.feLinks" title={t("system.fe_links.title")}>
      {anchors.map((a, i) => (
        <div className="ins-line" key={a.id}>
          {richMessage("system.fe_links.linked_to", {
            zone: (
              <button
                type="button"
                className="link"
                title={t("system.fe_links.select_zone")}
                onClick={() => void select(a.id)}
              >
                {names[i]}
              </button>
            ),
          })}
          <EditButton
            sends="SetFeLinks"
            className="link"
            aria-label={t("system.fe_links.unlink", { name: names[i] })}
            title={t("system.fe_links.unlink", { name: names[i] })}
            onClick={() => void unlinkFromFeZone(a.id, system.id)}
          >
            ×
          </EditButton>
        </div>
      ))}
      <div className="muted ins-hint">{t(FE_LINKS_INTRO)}</div>
    </Section>
  );
}
