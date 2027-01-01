import type { ChanceView } from "../../generated/ChanceView";
import { chanceText, reasonText } from "../../lib/technologies/chances";
import { useT } from "../../store/app/languageStore";

/** How likely a technology is among the next research options, and what of the empire sways it. */
export function Chance({ chance: { estimate, reasons } }: { chance: ChanceView }) {
  const t = useT();
  return (
    <div className="tech-fact" title={t("technologies.chance.hint")}>
      <span className="muted">{t("technologies.chance.label")}</span>
      <span>
        {chanceText(estimate)}
        {reasons.map((reason) => (
          <div key={`${reason.with}:${reason.name}`} className="muted">
            {reasonText(reason)}
          </div>
        ))}
      </span>
    </div>
  );
}
