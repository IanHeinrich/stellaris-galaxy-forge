import type { AreaResearch } from "../../generated/AreaResearch";
import { AREA_NAMES, type TechnologyRow } from "../../lib/technologies/technologies";
import { keyWords } from "../../lib/text";
import { useT } from "../../store/app/languageStore";
import { setProgress, setStoredResearch } from "../../store/empires/researchEdits";
import { TextField } from "../EditField";
import { Icon } from "../parts";
import { AreaIcon } from "./AreaIcon";
import { ResearchBar } from "./ResearchBar";

/** More points than any technology takes, which the game completes on the next day it plays. */
const ENOUGH_TO_FINISH = 100_000_000;

/** One area: what the empire researches in it, how far along that is, and its stored points. */
function Area({
  country,
  research: { area, current, stored, special_project },
  byKey,
  onShow,
}: {
  country: number;
  research: AreaResearch;
  byKey: ReadonlyMap<string, TechnologyRow>;
  onShow: (key: string) => void;
}) {
  const t = useT();
  const def = current && byKey.get(current.technology)?.def;
  const title = t(AREA_NAMES[area]);
  const field = (label: string, hint: string, value: number, set: (points: number) => void) => (
    <label className="tech-now-field">
      {label}
      <TextField
        kind="number"
        label={t("technologies.block.of_area", { area: title, label })}
        title={hint}
        value={Math.round(value)}
        onCommit={(points) => set(Math.max(points, 0))}
      />
    </label>
  );
  return (
    <div className="tech-now-area">
      <div className="tech-now-head">
        {def?.icon != null && <Icon className="tech-icon" keys={[def.icon]} />}
        <span className="tech-names">
          <span className={`tech-area ${area}`}>
            <AreaIcon area={area} />
            {title}
          </span>
          {current === undefined ? (
            <span className="muted">{t("technologies.now.nothing")}</span>
          ) : (
            <button
              type="button"
              className="link in-text"
              onClick={() => onShow(current.technology)}
            >
              {def?.name ?? keyWords(current.technology)}
            </button>
          )}
        </span>
        {current !== undefined && (
          <button
            type="button"
            className="edit-field"
            title={t("technologies.block.finish_note")}
            disabled={current.progress >= ENOUGH_TO_FINISH}
            onClick={() => void setProgress(country, area, current, ENOUGH_TO_FINISH)}
          >
            {t("technologies.block.finish")}
          </button>
        )}
      </div>
      {current !== undefined && (
        <ResearchBar area={area} progress={current.progress} cost={def?.cost ?? null} />
      )}
      <div className="tech-now-fields">
        {current !== undefined &&
          field(
            t("technologies.block.progress"),
            t("technologies.block.progress_hint"),
            current.progress,
            (points) => void setProgress(country, area, current, points),
          )}
        {field(
          t("technologies.block.stored"),
          t("technologies.block.stored_hint"),
          stored,
          (points) => void setStoredResearch(country, area, points),
        )}
      </div>
      {special_project && <span className="muted">{t("technologies.block.special_project")}</span>}
    </div>
  );
}

/** What the empire researches in each area and its points, with the fields that change them. */
export function CurrentResearch({
  country,
  areas,
  byKey,
  onShow,
}: {
  country: number;
  areas: readonly AreaResearch[];
  byKey: ReadonlyMap<string, TechnologyRow>;
  onShow: (key: string) => void;
}) {
  const t = useT();
  return (
    <div className="tech-now" role="group" aria-label={t("technologies.now.title")}>
      <div className="tech-heading">{t("technologies.now.title")}</div>
      {areas.map((each) => (
        <Area key={each.area} country={country} research={each} byKey={byKey} onShow={onShow} />
      ))}
    </div>
  );
}
