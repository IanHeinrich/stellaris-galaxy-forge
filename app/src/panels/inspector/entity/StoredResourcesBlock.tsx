import { useMemo, useState } from "react";
import type { ResourceAmount } from "../../../generated/ResourceAmount";
import { setStoredResourceOp, storedRows, type StoredRow } from "../../../lib/storedResources";
import { useGameDataStore } from "../../../store/gameDataStore";
import { useT } from "../../../store/languageStore";
import type { ResourceTarget } from "../../../store/resourcePickerStore";
import { EditBlock, EditNote, EditRow, TextField } from "../../EditField";
import { useApplyOp } from "../../useApplyOp";
import { PlanetPicker } from "./PlanetPicker";
import { ResourceIcon } from "./ResourceIcon";
import { RESOURCE_PICKER } from "./ResourcePicker";
import { useStoredResources } from "./useEntity";

function Rows({ country, held }: { country: number; held: readonly ResourceAmount[] }) {
  const t = useT();
  const applyOp = useApplyOp();
  const defs = useGameDataStore((s) => s.strategicResources);
  /** The resources added here, each keeping its row while the page is open. */
  const [picked, setPicked] = useState<readonly string[]>([]);
  const rows = useMemo(() => storedRows(held, defs, picked), [held, defs, picked]);
  const target = useMemo(
    (): ResourceTarget => ({
      key: `resources:${country}`,
      shown: rows.map((row) => row.resource),
      choose: (resource) => setPicked((before) => [...before, resource]),
    }),
    [country, rows],
  );
  const set = (row: StoredRow, amount: number) => {
    if (amount !== row.amount) {
      applyOp(setStoredResourceOp(country, row.resource, amount, defs));
    }
  };
  return (
    <EditBlock className="long-labels" title={t("entity.stored.title")}>
      {rows.map((row) => (
        <EditRow key={row.resource} label={row.name} lead={<ResourceIcon amount={row} />}>
          <TextField
            kind="number"
            label={row.name}
            title={t("entity.stored.hint")}
            value={row.amount}
            display={row.amount.toFixed(1)}
            autoFocus={row.resource === picked[picked.length - 1]}
            onCommit={(amount) => set(row, amount)}
          />
        </EditRow>
      ))}
      <div className="edit-wide">
        <PlanetPicker kind={RESOURCE_PICKER} target={target} />
      </div>
      {rows.some((row) => row.max !== null && row.amount > row.max) && (
        <EditNote>{t("entity.stored.over_limit")}</EditNote>
      )}
    </EditBlock>
  );
}

/** What an empire has stored of each resource; nothing for one that keeps none. */
export function StoredResourcesBlock({ country }: { country: number }) {
  const held = useStoredResources(country);
  return held == null ? null : <Rows country={country} held={held} />;
}
