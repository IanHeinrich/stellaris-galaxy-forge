import { useId, useState } from "react";
import { daysFaultText, parseDays } from "../../../../../lib/details/modifierPicker";
import { useT } from "../../../../../store/app/languageStore";
import { useModifierPickerStore } from "../../../../../store/bodies/modifierPickerStore";
import { richMessage } from "../../../../richMessage";
import "../../../../chrome/tools/tools.css";

const DEFAULT_DAYS = 360;

/** How long the next add lasts: for ever, or a number of days, which it asks for until it has one. */
export function ModifierDuration() {
  const days = useModifierPickerStore((s) => s.days);
  const t = useT();
  const [text, setText] = useState(typeof days === "string" ? "" : String(days ?? DEFAULT_DAYS));
  const fault = typeof days === "string" ? days : null;
  const typed = parseDays(text);
  const note = useId();
  const setDays = useModifierPickerStore.getState().setDays;
  return (
    <div className="mp-duration" role="group" aria-label={t("entity.modifier_duration.label")}>
      <label>
        <input
          type="radio"
          name="mp-duration"
          checked={days === null}
          onChange={() => setDays(null)}
        />
        {t("entity.modifier_duration.permanent")}
      </label>
      <label>
        <input
          type="radio"
          name="mp-duration"
          checked={days !== null}
          onChange={() => setDays(typed)}
        />
        {richMessage(
          "entity.modifier_duration.for_days",
          {
            days: (
              <input
                type="number"
                min={1}
                aria-label={t("entity.modifier_duration.days_field")}
                aria-invalid={fault !== null}
                aria-describedby={fault === null ? undefined : note}
                value={text}
                onChange={(e) => {
                  setText(e.target.value);
                  setDays(parseDays(e.target.value));
                }}
                onFocus={() => {
                  if (days === null) setDays(typed);
                }}
              />
            ),
          },
          { n: typeof typed === "string" ? DEFAULT_DAYS : typed },
        )}
      </label>
      {fault !== null && (
        <span id={note} className="number-field-note warn" role="alert">
          {daysFaultText(fault)}
        </span>
      )}
    </div>
  );
}
