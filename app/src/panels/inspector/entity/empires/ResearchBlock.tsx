import type { AreaResearch } from "../../../../generated/AreaResearch";
import type { ResearchView } from "../../../../generated/ResearchView";
import { valueOf } from "../../../../lib/read";
import { AREA_NAMES } from "../../../../lib/technologies/technologies";
import { keyWords } from "../../../../lib/text";
import { useT } from "../../../../store/app/languageStore";
import { setProgress, setStoredResearch } from "../../../../store/empires/researchEdits";
import { useRegistry } from "../../../../store/gameData/registryReads";
import { hasGameData, useGameDataStore } from "../../../../store/gameDataStore";
import { useTechnologiesStore } from "../../../../store/pickers/technologiesStore";
import { EditNote, EditRow, TextField } from "../../../EditField";
import { AreaIcon } from "../../../technologies/AreaIcon";
import { FoldBlock } from "../../FoldBlock";
import { PageBlock } from "../PageBlock";

/** More points than any technology takes, which the game completes on the next day it plays. */
const ENOUGH_TO_FINISH = 100_000_000;

/** One area: what the empire researches in it, how far along that is, and its stored points. */
function Area({
  country,
  research: { area, current, stored, special_project },
}: {
  country: number;
  research: AreaResearch;
}) {
  const t = useT();
  const open = useTechnologiesStore((s) => s.open);
  const ready = useGameDataStore(hasGameData);
  const def = valueOf(useRegistry("technologies"))?.find(
    (each) => each.key === current?.technology,
  );
  const name = current && (def?.name ?? keyWords(current.technology));
  const title = t(AREA_NAMES[area]);
  const labelled = (label: string) => t("technologies.block.of_area", { area: title, label });
  return (
    <>
      <div className="edit-wide dp-group research-area">
        <AreaIcon area={area} />
        {title}
      </div>
      <EditRow label={t("technologies.block.researching")}>
        {current === undefined || name === undefined ? (
          t("technologies.now.nothing")
        ) : (
          <button
            type="button"
            className="link in-text research-now"
            disabled={!ready}
            title={t("technologies.block.show", { technology: name })}
            onClick={() => open(country, current.technology)}
          >
            {name}
          </button>
        )}
      </EditRow>
      {current !== undefined && (
        <EditRow label={t("technologies.block.progress")}>
          <TextField
            kind="number"
            label={labelled(t("technologies.block.progress"))}
            title={t("technologies.block.progress_hint")}
            value={Math.round(current.progress)}
            onCommit={(points) => void setProgress(country, area, current, Math.max(points, 0))}
          />
          <button
            type="button"
            disabled={current.progress >= ENOUGH_TO_FINISH}
            onClick={() => void setProgress(country, area, current, ENOUGH_TO_FINISH)}
          >
            {t("technologies.block.finish")}
          </button>
        </EditRow>
      )}
      <EditRow label={t("technologies.block.stored")}>
        <TextField
          kind="number"
          label={labelled(t("technologies.block.stored"))}
          title={t("technologies.block.stored_hint")}
          value={Math.round(stored)}
          onCommit={(points) => void setStoredResearch(country, area, Math.max(points, 0))}
        />
      </EditRow>
      {special_project && <EditNote>{t("technologies.block.special_project")}</EditNote>}
    </>
  );
}

function Research({ country, research }: { country: number; research: ResearchView }) {
  const t = useT();
  const open = useTechnologiesStore((s) => s.open);
  const ready = useGameDataStore(hasGameData);
  const { technologies, areas } = research.held;
  return (
    <FoldBlock
      id="country.research"
      title={t("technologies.block.title")}
      tail={t("technologies.block.tail", { n: technologies.length })}
      folded
    >
      <div className="edit-wide">
        <button
          type="button"
          disabled={!ready}
          title={ready ? undefined : t("technologies.block.needs_game_data")}
          onClick={() => open(country)}
        >
          {t("technologies.block.open")}
        </button>
      </div>
      {areas.map((each) => (
        <Area key={each.area} country={country} research={each} />
      ))}
      {areas.some((each) => each.current !== undefined) && (
        <EditNote>{t("technologies.block.finish_note")}</EditNote>
      )}
    </FoldBlock>
  );
}

/** What an empire researches, and the way to its technologies; nothing for one that can't. */
export function ResearchBlock({ country }: { country: number }) {
  const t = useT();
  return (
    <PageBlock
      kind="research"
      ask={country}
      title={t("technologies.block.title")}
      failed={(error) => t("technologies.block.unreadable", { error })}
    >
      {(research) => <Research country={country} research={research} />}
    </PageBlock>
  );
}
