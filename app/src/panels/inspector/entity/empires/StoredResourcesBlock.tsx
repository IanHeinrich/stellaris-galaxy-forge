import { useMemo, useState } from "react";
import type { ResourceAmount } from "../../../../generated/ResourceAmount";
import {
  fromMod,
  isOverLimit,
  matchesStored,
  storedRows,
  storedSections,
  type StoredRow,
} from "../../../../lib/empires/storedResources";
import { useGameDataStore } from "../../../../store/gameDataStore";
import { useT } from "../../../../store/app/languageStore";
import type { ResourceTarget } from "../../../../store/empires/resourcePickerStore";
import { EditNote, EditRow } from "../../../EditField";
import { FilterField } from "../../../parts";
import { PartPage } from "../../PartPage";
import { LIST_FILTER_FROM } from "../../InspectorList";
import { Empty, Group } from "../../parts";
import { openPageFold } from "../../usePageFold";
import { PageBlock } from "../PageBlock";
import { EntityPicker } from "../picker/EntityPicker";
import { ResourceIcon } from "../ResourceIcon";
import { AmountField } from "./AmountField";
import { AmountGrid } from "./AmountGrid";
import { RESOURCE_PICKER } from "./ResourcePicker";

const MOD_GROUP = "country.mod_resources";

/** The list a row stands in: the base game's, or its mod's. */
const listOf = (row: StoredRow) =>
  fromMod(row) ? `${MOD_GROUP}.${row.source ?? ""}` : "country.resources";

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
        if (added === undefined) return;
        openPageFold(`${listOf(added)}.rows`);
        if (fromMod(added)) {
          openPageFold(MOD_GROUP);
          setQuery((typed) => (matchesStored(added, typed) ? typed : ""));
        }
      },
    }),
    [country, rows, defs],
  );
  const field = (row: StoredRow) => (
    <EditRow label={row.name} lead={<ResourceIcon amount={row} />}>
      <AmountField
        country={country}
        row={row}
        autoFocus={row.resource === asked}
        onDone={() => setAsked(null)}
      />
    </EditRow>
  );
  return (
    <PartPage title={t("entity.stored.title")}>
      <div className="edit-wide">
        <AmountGrid id="country.resources" rows={base} limit={Infinity} row={field} />
      </div>
      {fromMods > 0 && (
        <div className="edit-wide">
          <Group id={MOD_GROUP} title={t("entity.stored.from_mods")} tail={String(fromMods)} folded>
            {(fromMods >= LIST_FILTER_FROM || query !== "") && (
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
                <AmountGrid id={listOf(section.rows[0])} rows={section.rows} row={field} />
              </div>
            ))}
          </Group>
        </div>
      )}
      <div className="edit-wide">
        <EntityPicker kind={RESOURCE_PICKER} target={target} />
      </div>
      {rows.some(isOverLimit) && <EditNote>{t("entity.stored.over_limit")}</EditNote>}
    </PartPage>
  );
}

/** What an empire has stored of each resource; nothing for one that keeps none. */
export function StoredResourcesBlock({ country }: { country: number }) {
  const t = useT();
  return (
    <PageBlock
      kind="stored"
      ask={country}
      title={t("entity.stored.title")}
      failed={(error) => t("entity.stored.unreadable", { error })}
    >
      {(held) => <Rows country={country} held={held} />}
    </PageBlock>
  );
}
