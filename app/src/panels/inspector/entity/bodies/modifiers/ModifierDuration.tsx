import { useState } from "react";
import { parseDays } from "../../../../../lib/details/modifierPicker";
import { useT } from "../../../../../store/app/languageStore";
import { useModifierPickerStore } from "../../../../../store/bodies/modifierPickerStore";
import { richMessage } from "../../../../richMessage";

const DEFAULT_DAYS = 360;

/** How long the next add lasts: for ever, or a number of days. */
export function ModifierDuration() {
  const days = useModifierPickerStore((s) => s.days);
  const t = useT();
  const [text, setText] = useState(String(days ?? DEFAULT_DAYS));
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
          onChange={() => setDays(parseDays(text) ?? DEFAULT_DAYS)}
        />
        {richMessage(
          "entity.modifier_duration.for_days",
          {
            days: (
              <input
                type="number"
                min={1}
                aria-label={t("entity.modifier_duration.days_field")}
                value={text}
                onChange={(e) => {
                  setText(e.target.value);
                  const parsed = parseDays(e.target.value);
                  if (parsed !== null) setDays(parsed);
                }}
                onFocus={() => {
                  if (days === null) setDays(parseDays(text) ?? DEFAULT_DAYS);
                }}
              />
            ),
          },
          { n: parseDays(text) ?? DEFAULT_DAYS },
        )}
      </label>
    </div>
  );
}
