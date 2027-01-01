import type { GiftSort } from "../../generated/GiftSort";
import { GIVER_NAMES, type TechnologyRow } from "../../lib/technologies/technologies";
import type { MessageKey } from "../../lib/i18n";
import { useT } from "../../store/app/languageStore";
import { GiftRow } from "./GiftRow";

const HEADINGS: readonly (readonly [GiftSort, MessageKey])[] = [
  ["researched", "technologies.detail.given_by"],
  ["option", "technologies.detail.option_from"],
  ["progress", "technologies.detail.progress_from"],
];

/** What can give a technology the game never makes an option by itself, by how much it gives. */
export function GivenBy({ def }: Pick<TechnologyRow, "def">) {
  const t = useT();
  const { givers, more_givers: more } = def;
  return (
    <>
      {HEADINGS.map(([sort, heading]) => {
        const of = givers.filter(({ gives }) => gives === sort);
        return (
          of.length > 0 && (
            <div key={sort}>
              <div className="tech-heading">{t(heading)}</div>
              {of.map((giver) => (
                <GiftRow
                  key={`${giver.kind}:${giver.name}`}
                  item={giver}
                  kind={t(GIVER_NAMES[giver.kind])}
                />
              ))}
            </div>
          )
        );
      })}
      {more > 0 && (
        <div className="muted">{t("technologies.detail.more", { count: String(more) })}</div>
      )}
    </>
  );
}
