import type { ReactNode } from "react";
import { useWormholePair } from "../../../../store/galaxy/bypassSelectors";
import { useSystemName } from "../../../../store/browserRows";
import { useEditorStore } from "../../../../store/editorStore";
import { useCanEdit } from "../../../../store/fileSessionStore";
import { useT } from "../../../../store/app/languageStore";
import { richMessage } from "../../../richMessage";
import { Section } from "../../parts";

/** The section around what it says of the pair, with how the document pairs wormholes. */
function PairSection({ children }: { children: ReactNode }) {
  const t = useT();
  const natural = useCanEdit("wormhole_pairs");
  return (
    <Section id="system.wormholePair" title={t("system.wormhole.title")}>
      <div className="ins-line">{children}</div>
      <div className="muted ins-hint">
        {natural ? t("system.wormhole.natural_intro") : t("system.wormhole.paint_intro")}
      </div>
    </Section>
  );
}

/**
 * The wormhole pair a system is one end of, with the way to its other end. Shown only while the
 * system is in one; linking and unlinking are done from a two-system selection.
 */
export function WormholePairSection({ system }: { system: number }) {
  const t = useT();
  const found = useWormholePair(system);
  const select = useEditorStore((s) => s.select);
  const partnerName = useSystemName(found?.partner ?? system);
  if (found === null) return null;
  const { pair, partner } = found;
  if (partner === null) {
    return pair === null ? null : (
      <PairSection>{t("system.wormhole.partner_missing", { pair: String(pair) })}</PairSection>
    );
  }
  return (
    <PairSection>
      {richMessage(
        pair === null ? "system.wormhole.pair_with" : "system.wormhole.numbered_pair_with",
        {
          partner: (
            <button
              type="button"
              className="link"
              title={t("system.wormhole.select_other")}
              onClick={() => void select(partner)}
            >
              {partnerName}
            </button>
          ),
        },
        pair === null ? {} : { pair: String(pair) },
      )}
    </PairSection>
  );
}
