import { useState } from "react";
import { typedDate } from "../../../lib/gameDate";
import { useT } from "../../../store/languageStore";
import { EditBlock, EditNote, EditRow, TextField } from "../../EditField";
import { useApplyOp } from "../../useApplyOp";

/** The save's date, moved by typing another. Text that is no date is refused under the field. */
export function DateBlock({ date }: { date: string }) {
  const t = useT();
  const applyOp = useApplyOp();
  // The date the refused text was typed over, so the note goes once the date changes.
  const [refusedOver, setRefusedOver] = useState<string | null>(null);
  const commit = (text: string) => {
    const typed = typedDate(text);
    setRefusedOver(typed === null ? date : null);
    if (typed !== null && typed !== date) applyOp({ type: "SetDate", date: typed });
  };
  return (
    <EditBlock title={t("galaxy.date.title")}>
      <EditRow label={t("galaxy.date.label")}>
        <TextField
          kind="text"
          label={t("galaxy.date.label")}
          sends="SetDate"
          title={t("galaxy.date.hint")}
          value={date}
          onCommit={commit}
        />
      </EditRow>
      {refusedOver === date && <EditNote warn>{t("galaxy.date.not_a_date")}</EditNote>}
    </EditBlock>
  );
}
