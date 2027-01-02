import { AREA_NAMES, type TechnologyRow } from "../../lib/technologies/technologies";
import { useT } from "../../store/app/languageStore";
import {
  removeWithDependents,
  researchWithNeeds,
  setOnOffer,
  setTechnologyLevel,
  startResearch,
} from "../../store/empires/researchEdits";
import { EditNote, EditRow, TextField } from "../EditField";

/** More than any game reaches, for a technology that repeats without end. */
const MOST_LEVELS = 10_000;

/** How many times a technology that repeats is researched. */
function Level({ country, row: { def, level } }: { country: number; row: TechnologyRow }) {
  const t = useT();
  const set = (typed: number) => {
    const next = Math.min(Math.max(Math.round(typed), 0), def.most ?? MOST_LEVELS);
    if (next !== level) void setTechnologyLevel(country, def.key, next);
  };
  return (
    <div className="edit-grid">
      <EditRow label={t("technologies.edit.level")}>
        <TextField
          kind="number"
          label={t("technologies.edit.level")}
          value={level}
          onCommit={set}
        />
      </EditRow>
      {def.most !== null && (
        <EditNote>{t("technologies.edit.level_most", { most: def.most })}</EditNote>
      )}
    </div>
  );
}

/** What can be changed of a technology the empire hasn't researched. */
function Unresearched({ country, row }: { country: number; row: TechnologyRow }) {
  const t = useT();
  const { def, standing } = row;
  const needed = standing?.needs.length ?? 0;
  const kept = standing?.status === "kept_on_offer";
  const barred = (standing?.barred.length ?? 0) > 0;
  const one = () => void setTechnologyLevel(country, def.key, 1);
  return (
    <>
      <div className="tech-buttons">
        {!def.repeatable &&
          (needed > 0 ? (
            <>
              <button
                type="button"
                className="edit-field"
                onClick={() => void researchWithNeeds(country, def.key)}
              >
                {t("technologies.edit.research_with", { n: needed })}
              </button>
              <button type="button" className="edit-field" onClick={one}>
                {t("technologies.edit.research_one")}
              </button>
            </>
          ) : (
            <button type="button" className="edit-field" onClick={one}>
              {t("technologies.edit.research")}
            </button>
          ))}
        {standing?.status !== "researching" && standing?.status !== "researched" && (
          <>
            <button
              type="button"
              className="edit-field"
              disabled={barred && !kept}
              title={kept ? undefined : t("technologies.edit.keep_hint")}
              onClick={() => void setOnOffer(country, def.key, !kept)}
            >
              {t(kept ? "technologies.edit.stop_keeping" : "technologies.edit.keep")}
            </button>
            <button
              type="button"
              className="edit-field"
              title={t("technologies.edit.start_hint", { area: t(AREA_NAMES[def.area]) })}
              onClick={() => void startResearch(country, def.area, def.key)}
            >
              {t("technologies.edit.start")}
            </button>
          </>
        )}
      </div>
      {kept && <EditNote>{t("technologies.edit.kept_note")}</EditNote>}
      {barred && !kept && <EditNote>{t("technologies.edit.keep_refused")}</EditNote>}
    </>
  );
}

/** What can be changed of a technology the empire has. */
function Researched({ country, row: { def, standing } }: { country: number; row: TechnologyRow }) {
  const t = useT();
  const dependents = standing?.dependents.length ?? 0;
  const one = () => void setTechnologyLevel(country, def.key, 0);
  if (standing?.starting) {
    return (
      <>
        <div className="tech-buttons">
          <button type="button" className="edit-field" disabled>
            {t("technologies.edit.remove")}
          </button>
        </div>
        <EditNote>{t("technologies.edit.starting")}</EditNote>
      </>
    );
  }
  return (
    <div className="tech-buttons">
      {dependents > 0 && (
        <button
          type="button"
          className="edit-field"
          onClick={() => void removeWithDependents(country, def.key)}
        >
          {t("technologies.edit.remove_with", { n: dependents })}
        </button>
      )}
      <button type="button" className="edit-field" onClick={one}>
        {t(dependents > 0 ? "technologies.edit.remove_one" : "technologies.edit.remove")}
      </button>
    </div>
  );
}

/** The edits of the technology chosen, always in view under what the pane says of it. */
export function TechnologyEdits({ country, row }: { country: number; row: TechnologyRow }) {
  const t = useT();
  const held = row.level > 0 && !row.def.repeatable;
  return (
    <div className="tech-edits" role="group" aria-label={t("technologies.edit.title")}>
      <div className="tech-heading">{t("technologies.edit.title")}</div>
      {row.def.repeatable && <Level country={country} row={row} />}
      {held ? (
        <Researched country={country} row={row} />
      ) : (
        <Unresearched country={country} row={row} />
      )}
    </div>
  );
}
