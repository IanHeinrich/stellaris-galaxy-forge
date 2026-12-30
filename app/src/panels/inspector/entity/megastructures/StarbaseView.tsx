import { useMemo } from "react";
import type { EntityAddr } from "../../../../generated/EntityAddr";
import type { Fact } from "../../../../generated/Fact";
import { NULL_ID } from "../../../../generated/constants";
import { formatPower } from "../../../../lib/details/fleets";
import { starbaseName } from "../../../../lib/details/starbaseLabels";
import { type MessageKey, messageText } from "../../../../lib/i18n";
import { valueOf } from "../../../../lib/read";
import { keyWords } from "../../../../lib/text";
import { useGameDataStore } from "../../../../store/gameDataStore";
import type { Entry } from "../../../../store/inspectorStore";
import { usePage } from "../../../../store/pages/usePage";
import { useNamed } from "../../../useNamed";
import { EntityView, type FactReader } from "../EntityView";
import { useNameOf } from "../useEntity";

const ROOT: readonly string[] = [];

/** What only the save has a use for: the page's title as its key, a queue's kind and the queues' ids. */
const LEFT_OUT: ReadonlySet<string> = new Set<MessageKey>([
  "core.field.name",
  "core.field.construction",
  "core.field.build_queue",
  "core.field.shipyard_queue",
]);

/** The type of a starbase made of shipyards. */
const SHIPYARD_TYPE = "sshipyard";

/** Plain words for the starbase type `key`, such as `sshipyard`. */
const typeWords = (key: string) => keyWords(key.replace(/^s/, ""));

/** `25000 / 25000` with its thousands apart. */
const hullText = (text: string) =>
  text
    .split(" / ")
    .map((points) => formatPower(Number(points)))
    .join(" / ");

/** Words for the facts the core gives of starbase `id` as the save's own keys, ids and long numbers. */
function useStarbaseWords(id: number): FactReader {
  const addr = useMemo(() => ({ kind: "starbase" as const, id }), [id]);
  const facts = valueOf(usePage("view", { addr, path: ROOT }))?.overview ?? [];
  const levels = useGameDataStore((s) => s.starbaseLevels);
  const names = useGameDataStore((s) => s.names);
  const find = (label: MessageKey) => facts.find((fact) => fact.label.key === label);
  const type = find("core.field.type");
  const named = useNamed(type === undefined ? [] : [messageText(type.value)], typeWords);
  const station = useStationName(find("core.field.station")?.link ?? null);
  return (fact: Fact) => {
    const text = messageText(fact.value);
    switch (fact.label.key) {
      case "core.field.level":
        return starbaseName(text, levels, names);
      case "core.field.type":
        return named(text);
      // A type of shipyard says it already.
      case "core.field.shipyard":
        return messageText(type?.value ?? fact.value) === SHIPYARD_TYPE ? null : text;
      case "core.field.hull":
        return hullText(text);
      case "core.field.station":
        return station;
      default:
        return LEFT_OUT.has(fact.label.key) ? null : text;
    }
  };
}

/** What the ship `link` names is called: empty while it is read, and null for none. */
function useStationName(link: EntityAddr | null): string | null {
  const id = link?.id ?? NULL_ID;
  const addr = useMemo(() => ({ kind: "ship" as const, id }), [id]);
  return useNameOf(addr, link !== null);
}

/** A starbase: the generic entity view with what the core reads of it in words. */
export function StarbaseView({ entry }: { entry: Entry }) {
  const read = useStarbaseWords(entry.ref.kind === "starbase" ? entry.ref.id : NULL_ID);
  return <EntityView entry={entry} read={read} />;
}
