import { splitBonus, type EffectGroup } from "../../../../lib/leaders/traitTotals";
import { GameText } from "../../../GameText";

/** Effects by where they apply, each bonus with its number in a column of its own, green or red. */
export function TraitEffects({ groups }: { groups: readonly EffectGroup[] }) {
  return groups.map(({ heading, lines }, i) => (
    <span key={i} className="trait-effects">
      {heading !== null && <span className="trait-where">{heading}</span>}
      {lines.map((line, j) => {
        const bonus = splitBonus(line);
        if (bonus === null) {
          return (
            <span key={j} className="trait-note">
              <GameText text={line} />
            </span>
          );
        }
        return (
          <span key={j} className="trait-bonus">
            <b className={bonus.tone === null ? undefined : `gt-${bonus.tone}`}>{bonus.amount}</b>{" "}
            <GameText text={bonus.words} />
          </span>
        );
      })}
    </span>
  ));
}
