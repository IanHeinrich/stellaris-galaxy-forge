import type { AreaResearch } from "../../generated/AreaResearch";
import { AREA_NAMES, type TechnologyRow } from "../../lib/technologies/technologies";
import { keyWords, thousands } from "../../lib/text";
import { useT } from "../../store/app/languageStore";
import { AreaIcon } from "./AreaIcon";

/** What the empire researches in each area, and how far along it is. */
export function CurrentResearch({
  areas,
  byKey,
  onShow,
}: {
  areas: readonly AreaResearch[];
  byKey: ReadonlyMap<string, TechnologyRow>;
  onShow: (key: string) => void;
}) {
  const t = useT();
  return (
    <div className="tech-now" role="group" aria-label={t("technologies.now.title")}>
      <div className="tech-heading">{t("technologies.now.title")}</div>
      {areas.map(({ area, current }) => (
        <div key={area} className="tech-now-area">
          <span className={`tech-area ${area}`}>
            <AreaIcon area={area} />
            {t(AREA_NAMES[area])}
          </span>
          {current === undefined ? (
            <span className="muted">{t("technologies.now.nothing")}</span>
          ) : (
            <>
              <button
                type="button"
                className="link in-text"
                onClick={() => onShow(current.technology)}
              >
                {byKey.get(current.technology)?.def.name ?? keyWords(current.technology)}
              </button>
              <span className="muted">
                {t("technologies.now.points", {
                  n: Math.floor(current.progress),
                  count: thousands(Math.floor(current.progress)),
                })}
              </span>
            </>
          )}
        </div>
      ))}
    </div>
  );
}
