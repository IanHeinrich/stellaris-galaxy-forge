import { useId, useState } from "react";
import { parseDays } from "../../../../../lib/details/modifierPicker";
import { useT } from "../../../../../store/app/languageStore";
import { useModifierPickerStore } from "../../../../../store/bodies/modifierPickerStore";
import { richMessage } from "../../../../richMessage";
import "../../../../chrome/tools/tools.css";

const DEFAULT_DAYS = 360;

const typedDays = (text: string) => parseDays(text) ?? "wrong";

/** How long the next add lasts: for ever, or a number of days, which it asks for until it has one. */
export function ModifierDuration() {
  const days = useModifierPickerStore((s) => s.days);
  const t = useT();
  const [text, setText] = useState(days === "wrong" ? "" : String(days ?? DEFAULT_DAYS));
  const wrong = days === "wrong";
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
          onChange={() => setDays(typedDays(text))}
        />
        {richMessage(
          "entity.modifier_duration.for_days",
          {
            days: (
              <input
                type="number"
                min={1}
                aria-label={t("entity.modifier_duration.days_field")}
                aria-invalid={wrong}
                aria-describedby={wrong ? note : undefined}
                value={text}
                onChange={(e) => {
                  setText(e.target.value);
                  setDays(typedDays(e.target.value));
                }}
                onFocus={() => {
                  if (days === null) setDays(typedDays(text));
                }}
              />
            ),
          },
          { n: parseDays(text) ?? DEFAULT_DAYS },
        )}
      </label>
      {wrong && (
        <span id={note} className="number-field-note warn" role="alert">
          {t("entity.modifier_duration.wrong_days")}
        </span>
      )}
    </div>
  );
}
