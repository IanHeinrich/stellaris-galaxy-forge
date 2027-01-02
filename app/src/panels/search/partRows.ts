import { empireGroup, type EmpireGroupKey } from "../../lib/browserRows";
import {
  partHits,
  searchesPart,
  SEARCHED_PARTS,
  type SearchedPart,
} from "../../lib/empires/partSearch";
import { t } from "../../lib/i18n";
import { entityName } from "../../lib/names";
import { AREA_RESOURCES } from "../../lib/technologies/technologies";
import { useTextMemo } from "../../store/app/languageStore";
import { useCanEdit } from "../../store/fileSessionStore";
import { useGalaxyStore } from "../../store/galaxyStore";
import { useGameDataStore } from "../../store/gameDataStore";
import { useLeadersStore } from "../../store/leaders/leadersStore";
import { useRelicsStore } from "../../store/empires/relicsStore";
import { useTechnologiesStore } from "../../store/pickers/technologiesStore";
import { GROUP_LABELS, type Query } from "./query";
import type { Row } from "./searchRows";

const OPEN: Record<SearchedPart, (country: number) => void> = {
  technologies: (country) => useTechnologiesStore.getState().open(country),
  leaders: (country) => useLeadersStore.getState().open(country),
  relics: (country) => useRelicsStore.getState().open(country),
};

/** The groups of the Empires tab whose countries can have every part. */
const SEARCHED: ReadonlySet<EmpireGroupKey | null> = new Set(["empire", "fallen", "awakened"]);

/** The game's own picture for each part, while the install has one. */
function usePartPictures(): Record<SearchedPart, string | undefined> {
  const relics = useGameDataStore((s) => s.relics);
  const technologies = useGameDataStore(
    (s) => s.strategicResources.find((def) => def.key === AREA_RESOURCES.physics)?.icon,
  );
  const classes = useGameDataStore((s) => s.leaderClasses);
  return {
    technologies: technologies ?? undefined,
    leaders: [...classes.values()].find((def) => def.icon != null)?.icon ?? undefined,
    relics: [...relics.values()].find((def) => def.icon !== null)?.icon ?? undefined,
  };
}

/** The rows that open a part of an empire `query` names, the player's empire first, then the biggest. */
export function usePartRows({ kind, text }: Query): Row[] {
  const pages = useCanEdit("empires");
  const wanted = pages && (kind === null || kind === "country") && searchesPart(text);
  const countries = useGalaxyStore((s) => s.countries);
  const player = useGalaxyStore((s) => s.galaxy?.player_country ?? null);
  const types = useGameDataStore((s) => s.countryTypes);
  const names = useGameDataStore((s) => s.names);
  const pictures = usePartPictures();
  const hits = useTextMemo(() => {
    if (!wanted) return [];
    void names;
    const empires = [...countries.values()]
      .filter((each) => each.id === player || SEARCHED.has(empireGroup(each, types)))
      .sort(
        (a, b) =>
          Number(b.id === player) - Number(a.id === player) || b.system_count - a.system_count,
      );
    return partHits(
      text,
      empires.map((each) => ({ id: each.id, name: entityName("country", each) })),
    );
  }, [wanted, text, countries, player, types, names]);
  return hits.map(({ part, country, empire }) => ({
    key: `part.${part}.${country}`,
    group: t(GROUP_LABELS.country),
    icon: "country",
    picture: pictures[part],
    name: () => t(SEARCHED_PARTS[part].name),
    subline: country === player ? t("browser.empires.own") : empire,
    activate: () => OPEN[part](country),
  }));
}
