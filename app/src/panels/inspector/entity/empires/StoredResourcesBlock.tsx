import { useMemo, useState } from "react";
import type { ResourceAmount } from "../../../../generated/ResourceAmount";
import {
  fromMod,
  matchesStored,
  setStoredResourceOp,
  storedRows,
  storedSections,
  type StoredRow,
} from "../../../../lib/empires/storedResources";
import { valueOf } from "../../../../lib/read";
import { applyOp } from "../../../../store/editor/editorEdits";
import { useGameDataStore } from "../../../../store/gameDataStore";
import { refKey, useInspectorStore } from "../../../../store/inspectorStore";
import { useT } from "../../../../store/app/languageStore";
import { retryPage, usePage } from "../../../../store/pages/usePage";
import type { ResourceTarget } from "../../../../store/empires/resourcePickerStore";
import { EditBlock, EditNote, EditRow, TextField } from "../../../EditField";
import { ReadLine } from "../../../ReadLine";
import { FILTER_MIN, FilterField } from "../../../parts";
import { Empty, Group } from "../../parts";
import { EntityPicker } from "../picker/EntityPicker";
import { ResourceIcon } from "../ResourceIcon";
import { RESOURCE_PICKER } from "./ResourcePicker";

const MOD_GROUP = "country.mod_resources";

/** An amount as the game's top bar shows it; the save keeps a fraction. */
const whole = (amount: number) => Math.round(amount) || 0;

/** Opens the fold of the mods' resources, which `Group` starts shut. */
function openModGroup(country: number) {
  const { groups, toggleGroup } = useInspectorStore.getState();
  const key = `${MOD_GROUP}@${refKey({ kind: "country", id: country })}`;
  if (groups[key] ?? true) toggleGroup(key, true);
}

function Rows({ country, held }: { country: number; held: readonly ResourceAmount[] }) {
  const t = useT();
  const defs = useGameDataStore((s) => s.strategicResources);
  /** The resources added here, each keeping its row while the page is open. */
  const [picked, setPicked] = useState<readonly string[]>([]);
  /** The added resource whose field takes the focus, until it is done with. */
  const [asked, setAsked] = useState<string | null>(null);
  const [query, setQuery] = useState("");
  const rows = useMemo(() => storedRows(held, defs, picked), [held, defs, picked]);
  const { base, fromMods, mods } = storedSections(rows, query);
  const target = useMemo(
    (): ResourceTarget => ({
      key: `resources:${country}`,
      shown: rows.map((row) => row.resource),
      choose: (resource) => {
        setPicked((before) => [...before, resource]);
        setAsked(resource);
        const added = storedRows([], defs, [resource]).find((row) => row.resource === resource);
        if (added !== undefined && fromMod(added)) {
          openModGroup(country);
          setQuery((typed) => (matchesStored(added, typed) ? typed : ""));
        }
      },
    }),
    [country, rows, defs],
  );
  const set = (row: StoredRow, typed: number) => {
    const amount = whole(typed);
    if (amount !== whole(row.amount)) {
      applyOp(setStoredResourceOp(country, row.resource, amount, defs));
    }
  };
  const field = (row: StoredRow) => (
    <EditRow key={row.resource} label={row.name} lead={<ResourceIcon amount={row} />}>
      <TextField
        kind="number"
        label={row.name}
        title={t("entity.stored.hint")}
        value={whole(row.amount)}
        autoFocus={row.resource === asked}
        onDone={() => setAsked(null)}
        onCommit={(amount) => set(row, amount)}
      />
    </EditRow>
  );
  return (
    <EditBlock className="long-labels" title={t("entity.stored.title")}>
      {base.map(field)}
      {fromMods > 0 && (
        <div className="edit-wide">
          <Group id={MOD_GROUP} title={t("entity.stored.from_mods")} tail={String(fromMods)} folded>
            {(fromMods > FILTER_MIN || query !== "") && (
              <FilterField label={t("entity.stored.filter")} value={query} onChange={setQuery} />
            )}
            {mods.length === 0 && <Empty>{t("entity.resource_picker.none_match")}</Empty>}
            {mods.map((section) => (
              <div key={section.title}>
                <div className="dp-group">
                  {t("inspector.picker.section_heading", {
                    title: section.title,
                    count: String(section.rows.length),
                  })}
                </div>
                <div className="edit-grid">{section.rows.map(field)}</div>
              </div>
            ))}
          </Group>
        </div>
      )}
      <div className="edit-wide">
        <EntityPicker kind={RESOURCE_PICKER} target={target} />
      </div>
      {rows.some((row) => row.max !== null && row.amount > row.max) && (
        <EditNote>{t("entity.stored.over_limit")}</EditNote>
      )}
    </EditBlock>
  );
}

/** What an empire has stored of each resource; nothing for one that keeps none. */
export function StoredResourcesBlock({ country }: { country: number }) {
  const t = useT();
  const read = usePage("stored", country);
  if (read.kind === "failed") {
    return (
      <ReadLine
        read={read}
        waiting=""
        failed={(error) => t("entity.stored.unreadable", { error })}
        className="edit-note warn"
        onRetry={retryPage("stored", country)}
      />
    );
  }
  const held = valueOf(read);
  return held === null ? null : <Rows country={country} held={held} />;
}
