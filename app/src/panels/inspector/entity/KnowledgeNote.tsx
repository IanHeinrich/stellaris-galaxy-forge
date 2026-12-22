import type { MapKnowledge } from "../../../generated/MapKnowledge";
import { useT } from "../../../store/languageStore";
import { EditNote } from "../../EditField";
import type { Read } from "./useEntity";

/**
 * Why what an empire knows of the map couldn't be read, or how many anomalies a survey of the
 * rest leaves unfound. Nothing where there are none.
 */
export function KnowledgeNote({ read, surveys }: { read: Read<MapKnowledge>; surveys: boolean }) {
  const t = useT();
  if (read.error !== undefined) {
    return <EditNote warn>{t("entity.knowledge.unreadable", { error: read.error })}</EditNote>;
  }
  const waiting = read.value?.anomalies_waiting ?? 0;
  if (!surveys || waiting === 0) return null;
  return <EditNote>{t("entity.knowledge.anomalies_wait", { n: waiting })}</EditNote>;
}
