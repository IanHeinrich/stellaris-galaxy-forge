import type { LGate } from "../../../generated/LGate";
import type { LGateOutcome } from "../../../generated/LGateOutcome";
import {
  LGATE_MOD_WARNING_LIMIT,
  LGATE_OPENED_TITLE,
  LGATE_OUTCOME_LABELS,
  LGATE_OUTCOMES,
  LGATE_TEMPEST_NOTE,
  lgateModWarningLine,
  lgateModWarnings,
} from "../../../lib/lgate";
import { useGameDataStore } from "../../../store/gameDataStore";
import { useT } from "../../../store/languageStore";
import { useLGateStore } from "../../../store/lgateStore";
import { EditBlock, EditNote, EditRow, PickerField } from "../../EditField";
import { useApplyOp } from "../../useApplyOp";

/** The outcome day one rolled for the L-Cluster, behind Reveal, and editable until a gate opens. */
export function LGateBlock({ lgate }: { lgate: LGate }) {
  const t = useT();
  const outcomes = LGATE_OUTCOMES.map((key) => ({ key, label: t(LGATE_OUTCOME_LABELS[key]) }));
  const applyOp = useApplyOp();
  const revealed = useLGateStore((s) => s.revealed);
  const reveal = useLGateStore((s) => s.reveal);
  const hide = useLGateStore((s) => s.hide);
  const lgateMods = useGameDataStore((s) => s.lgateMods);
  const modWarnings = revealed ? lgateModWarnings(lgateMods) : [];
  const shownWarnings = modWarnings.slice(0, LGATE_MOD_WARNING_LIMIT);
  const moreWarnings = modWarnings.length - shownWarnings.length;
  return (
    <EditBlock title={t("galaxy.lgate.title")}>
      <EditRow label={t("galaxy.lgate.outcome")}>
        {revealed ? (
          <span className="ins-lgate-outcome">
            <PickerField
              label={t("galaxy.lgate.outcome_label")}
              sends="SetLGateOutcome"
              disabledReason={lgate.opened ? t(LGATE_OPENED_TITLE) : undefined}
              current={{ key: lgate.outcome, label: t(LGATE_OUTCOME_LABELS[lgate.outcome]) }}
              items={outcomes}
              onPick={(key) => applyOp({ type: "SetLGateOutcome", outcome: key as LGateOutcome })}
            />
            <button type="button" className="link" onClick={() => hide()}>
              {t("galaxy.lgate.hide")}
            </button>
          </span>
        ) : (
          <button type="button" className="link" onClick={() => reveal()}>
            {t("galaxy.lgate.reveal")}
          </button>
        )}
      </EditRow>
      {revealed && !lgate.opened && lgate.outcome === "gray_tempest" && (
        <EditNote>{t(LGATE_TEMPEST_NOTE)}</EditNote>
      )}
      {shownWarnings.map((warning) => (
        <EditNote key={warning.mod}>
          <span title={warning.title}>{lgateModWarningLine(warning.mod)}</span>
        </EditNote>
      ))}
      {moreWarnings > 0 && <EditNote>{t("galaxy.lgate.more", { n: moreWarnings })}</EditNote>}
    </EditBlock>
  );
}
