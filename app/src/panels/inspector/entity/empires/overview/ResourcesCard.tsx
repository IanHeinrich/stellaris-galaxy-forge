import { useMemo } from "react";
import type { ResourceAmount } from "../../../../../generated/ResourceAmount";
import { isMain, isOverLimit, storedRows } from "../../../../../lib/empires/storedResources";
import { useT } from "../../../../../store/app/languageStore";
import { countryPartEntry } from "../../../../../store/empires/countryParts";
import { useGameDataStore } from "../../../../../store/gameDataStore";
import { useInspectorStore } from "../../../../../store/inspectorStore";
import { EditNote } from "../../../../EditField";
import { PageBlock } from "../../PageBlock";
import { ResourceIcon } from "../../ResourceIcon";
import { AmountField } from "../AmountField";

const NONE_PICKED: readonly string[] = [];

function Main({ country, held }: { country: number; held: readonly ResourceAmount[] }) {
  const t = useT();
  const open = useInspectorStore((s) => s.open);
  const defs = useGameDataStore((s) => s.strategicResources);
  const rows = useMemo(() => storedRows(held, defs, NONE_PICKED), [held, defs]);
  const main = rows.filter(isMain);
  return (
    <div className="empire-card still" role="group" aria-label={t("entity.stored.title")}>
      <div className="empire-card-head">
        <span className="empire-card-title">{t("entity.stored.title")}</span>
        <button
          type="button"
          className="link empire-opens edits"
          onClick={() => open(countryPartEntry(country, "resources"))}
        >
          {t("entity.overview.all", { count: String(rows.length) })}
          <span aria-hidden="true">›</span>
        </button>
      </div>
      <div className="empire-amounts">
        {main.map((row) => (
          <span key={row.resource} className="empire-amount">
            <span title={row.name}>
              <ResourceIcon amount={row} />
            </span>
            <AmountField country={country} row={row} title={row.name} />
          </span>
        ))}
      </div>
      {main.some(isOverLimit) && <EditNote>{t("entity.stored.over_limit")}</EditNote>}
    </div>
  );
}

/** What an empire has of the main resources, each a field, and the way to the rest. */
export function ResourcesCard({ country }: { country: number }) {
  const t = useT();
  return (
    <PageBlock
      kind="stored"
      ask={country}
      title={t("entity.stored.title")}
      failed={(error) => t("entity.stored.unreadable", { error })}
    >
      {(held) => <Main country={country} held={held} />}
    </PageBlock>
  );
}
