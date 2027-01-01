import type { ResearchView } from "../../../../../generated/ResearchView";
import { valueOf } from "../../../../../lib/read";
import { AREA_NAMES, shownTechnology } from "../../../../../lib/technologies/technologies";
import { keyWords } from "../../../../../lib/text";
import { useT } from "../../../../../store/app/languageStore";
import { useRegistry } from "../../../../../store/gameData/registryReads";
import { useTechnologiesStore } from "../../../../../store/pickers/technologiesStore";
import { Icon } from "../../../../parts";
import { AreaIcon } from "../../../../technologies/AreaIcon";
import { ResearchBar } from "../../../../technologies/ResearchBar";
import { PageBlock } from "../../PageBlock";
import { EmpireCard } from "./EmpireCard";

function Research({ country, research }: { country: number; research: ResearchView }) {
  const t = useT();
  const open = useTechnologiesStore((s) => s.open);
  const catalogue = valueOf(useRegistry("technologies")) ?? [];
  const { technologies, areas } = research.held;
  return (
    <EmpireCard
      title={t("technologies.block.title")}
      count={t("technologies.block.tail", { n: technologies.length })}
      window
      onOpen={() => open(country)}
    >
      <div className="empire-research">
        {areas.map(({ area, current }) => {
          const def = current && shownTechnology(catalogue, research, current.technology);
          return (
            <div key={area} title={t(AREA_NAMES[area])}>
              {def?.icon == null ? (
                <AreaIcon area={area} />
              ) : (
                <Icon className="empire-technology" keys={[def.icon]} />
              )}
              <span className={current === undefined ? "muted" : undefined}>
                {current === undefined
                  ? t("technologies.now.nothing")
                  : (def?.name ?? keyWords(current.technology))}
              </span>
              {current !== undefined && (
                <ResearchBar area={area} progress={current.progress} cost={def?.cost ?? null} />
              )}
            </div>
          );
        })}
      </div>
    </EmpireCard>
  );
}

/** What an empire researches, which opens its technologies; nothing for one that can't. */
export function ResearchCard({ country }: { country: number }) {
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
