import type { MapKnowledge } from "../../../generated/MapKnowledge";
import { valueOf, type Read } from "../../../lib/read";
import { useT } from "../../../store/app/languageStore";
import { EditNote } from "../../EditField";
import { ReadLine } from "../../ReadLine";

/** How many anomalies a survey of the rest leaves unfound; nothing where there are none. */
export function AnomaliesNote({ waiting }: { waiting: number }) {
  const t = useT();
  if (waiting === 0) return null;
  return <EditNote>{t("entity.knowledge.anomalies_wait", { n: waiting })}</EditNote>;
}

/**
 * Why what an empire knows of the map couldn't be read, or how many anomalies a survey of the
 * rest leaves unfound. Nothing where there are none.
 */
export function KnowledgeNote({
  read,
  surveys,
  onRetry,
}: {
  read: Read<MapKnowledge>;
  surveys: boolean;
  onRetry: () => void;
}) {
  const t = useT();
  if (read.kind === "failed") {
    return (
      <ReadLine
        read={read}
        waiting=""
        failed={(error) => t("entity.knowledge.unreadable", { error })}
        className="edit-note warn"
        onRetry={onRetry}
      />
    );
  }
  return surveys ? <AnomaliesNote waiting={valueOf(read)?.anomalies_waiting ?? 0} /> : null;
}
