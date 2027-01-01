import type { SystemDetails } from "../../generated/SystemDetails";
import { bodyName, wormholePlateName } from "../../lib/details/labels";
import { messageText, t } from "../../lib/i18n";
import { ambientObjectName } from "../../lib/megastructures/ambientObjectAdd";
import { placedAmbientObject } from "../../lib/megastructures/ambientObjects";
import { megastructureName } from "../../lib/megastructures/megastructureLabels";
import { leaderName, speciesName, templateName, kindAndId } from "../../lib/names";
import { valueOf } from "../../lib/read";
import { useDetailsStore } from "../../store/detailsStore";
import { useGalaxyStore } from "../../store/galaxyStore";
import { useGameDataStore } from "../../store/gameDataStore";
import type { EntityRef, Entry } from "../../store/inspectorStore";
import { useT } from "../../store/app/languageStore";
import { lastAnswer, usePageStore } from "../../store/pages/pageStore";
import { useShownRegistry } from "../../store/gameData/registryReads";
import { useSceneStore } from "../../store/sceneStore";

/** The first `find` answers with, over every system whose details are read. */
function inDetails<T>(
  details: ReadonlyMap<number, SystemDetails>,
  find: (system: SystemDetails) => T | null | undefined,
): T | undefined {
  for (const system of details.values()) {
    const found = find(system);
    if (found != null) return found;
  }
  return undefined;
}

/**
 * What names an entry's page, in the crumbs and over the page: its name as it stands now, since a
 * rename or a change of language happens with the page open, and the label it was opened with where
 * nothing read says better, or not yet.
 */
export function useEntryName(): (entry: Entry) => string {
  useT();
  const held = usePageStore((s) => s.held);
  const details = useDetailsStore((s) => s.details);
  const countries = useGalaxyStore((s) => s.countries);
  const systemName = useGalaxyStore((s) => s.systemName);
  const names = useGameDataStore((s) => s.names);
  const findObject = valueOf(useShownRegistry("ambientObjects", false));
  const selectedBodies = useSceneStore((s) => s.bodySelection?.ids.length ?? 0);

  /** What `ref` is called now, and `opened` where its name couldn't be read. */
  function nameNow(ref: EntityRef, opened: string): string | undefined {
    switch (ref.kind) {
      case "bodies":
        if (selectedBodies === 0) return undefined;
        return t("inspector.crumbs.n_selected", { n: selectedBodies });
      case "country": {
        const country = countries.get(ref.id);
        return country && templateName(country, opened || kindAndId("country", ref.id));
      }
      case "body": {
        const body =
          lastAnswer(held, "planet", ref.id) ??
          details.get(ref.system)?.planets.find(({ id }) => id === ref.id);
        return body && (templateName(body, opened) || bodyName(body, names));
      }
      case "leader": {
        const leaders = lastAnswer(held, "leaders", ref.country);
        const leader = leaders?.find(({ id }) => id === ref.id);
        return leader && leaderName(leader);
      }
      case "species": {
        const species = lastAnswer(held, "species", ref.id);
        return species && speciesName(species);
      }
      case "fleet": {
        const fleet = inDetails(details, (system) =>
          system.fleets_present.find(({ id }) => id === ref.id),
        );
        return fleet && templateName(fleet, opened || kindAndId("fleet", ref.id));
      }
      case "starbase": {
        const starbase = inDetails(details, (system) =>
          system.starbase?.id === ref.id ? system.starbase : null,
        );
        return starbase && templateName(starbase, opened || kindAndId("starbase", ref.id));
      }
      case "megastructure": {
        const megastructure = inDetails(details, (system) =>
          system.megastructures.find(({ id }) => id === ref.id),
        );
        return megastructure && megastructureName(megastructure.kind, names);
      }
      case "wormhole": {
        const wormhole = details.get(ref.system)?.wormholes.find(({ id }) => id === ref.id);
        return wormhole && wormholePlateName(systemName(ref.system), wormhole.kind);
      }
      case "ambient_object": {
        const object = placedAmbientObject(details.get(ref.system), ref.id);
        const view = object && findObject?.(({ key }) => key === object.kind);
        return object && ambientObjectName(object.kind, view);
      }
      // The rest are named by what opened them, or, at the root, by the selection.
      case "galaxy":
      case "system":
      case "lane":
      case "nebula":
      case "selection":
      case "ship":
      case "colony":
      case "pop_group":
      case "sector":
      case "deposit":
      case "nodelist":
      case "country_part":
        return undefined;
      default:
        return ref satisfies never;
    }
  }

  return ({ ref, label, message }) => {
    const opened = message === undefined ? label : messageText(message);
    return nameNow(ref, opened) || opened;
  };
}
