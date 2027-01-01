import { useMemo, useState } from "react";
import type { ResearchView } from "../../generated/ResearchView";
import type { TechnologyView } from "../../generated/TechnologyView";
import type { UnlockKind } from "../../generated/UnlockKind";
import { entityName } from "../../lib/names";
import { bothRead, valueOf } from "../../lib/read";
import { searchIndex } from "../../lib/technologies/search";
import {
  filteredRows,
  inGroup,
  NO_FILTER,
  rowHeading,
  technologyGroups,
  technologyRows,
  UNLOCK_NAMES,
  type TechnologyFilter,
} from "../../lib/technologies/technologies";
import { useT, useTextMemo } from "../../store/app/languageStore";
import { hasGameData, useGameDataStore } from "../../store/gameDataStore";
import { requestRegistry, useRegistry } from "../../store/gameData/registryReads";
import { useGalaxyStore } from "../../store/galaxyStore";
import { retryPage, usePage } from "../../store/pages/usePage";
import { useTechnologiesStore } from "../../store/pickers/technologiesStore";
import { BrowseDialog } from "../browseDialog/BrowseDialog";
import { HelpLink } from "../HelpLink";
import { ReadLine } from "../ReadLine";
import { Select, type SelectChoice } from "../Select";
import { CurrentResearch } from "./CurrentResearch";
import { EditFoot } from "../browseDialog/EditFoot";
import { TechnologyDetail } from "./TechnologyDetail";
import { Row } from "./Row";
import { CategoryIcon } from "./CategoryIcon";
import { GroupMark } from "./StandingMark";
import { TechnologyTree } from "./tree/TechnologyTree";
import "./technologies.css";

const NO_TECHNOLOGIES: readonly TechnologyView[] = [];
const ANY = "any";

/** What narrows the list beside the search: what a technology unlocks, and the mod it is from. */
function Filters({
  catalogue,
  filter,
  onFilter,
  onClear,
}: {
  catalogue: readonly TechnologyView[];
  filter: TechnologyFilter;
  onFilter: (part: Partial<TechnologyFilter>) => void;
  /** Clears a group that narrows the tree out of sight; left out where none does. */
  onClear?: () => void;
}) {
  const t = useT();
  const asTree = useTechnologiesStore((s) => s.asTree);
  const showAs = useTechnologiesStore((s) => s.showAs);
  const hidden = useTechnologiesStore((s) => s.filtersHidden);
  const hide = useTechnologiesStore((s) => s.hideFilters);
  const kinds = useTextMemo((): SelectChoice<string>[] => {
    const held = new Set(catalogue.flatMap((each) => each.unlocks.map(({ kind }) => kind)));
    return (Object.keys(UNLOCK_NAMES) as UnlockKind[])
      .filter((kind) => held.has(kind))
      .map((kind) => ({ value: kind, label: UNLOCK_NAMES[kind] }));
  }, [catalogue]);
  const mods = useMemo(
    () => [...new Set(catalogue.flatMap(({ source }) => source ?? []))].sort(),
    [catalogue],
  );
  return (
    <span className="tech-filters">
      <span className="tech-views" role="group" aria-label={t("technologies.view.label")}>
        <button type="button" aria-pressed={!asTree} onClick={() => showAs(false)}>
          {t("technologies.view.list")}
        </button>
        <button type="button" aria-pressed={asTree} onClick={() => showAs(true)}>
          {t("technologies.view.tree")}
        </button>
      </span>
      {asTree && (
        <button type="button" onClick={() => hide(!hidden)}>
          {t(hidden ? "technologies.view.show_filters" : "technologies.view.hide_filters")}
        </button>
      )}
      {onClear && (
        <button type="button" onClick={onClear}>
          {t("technologies.list.clear")}
        </button>
      )}
      <Select
        label={t("technologies.filter.unlocks")}
        value={filter.unlocks ?? ANY}
        choices={[{ value: ANY, label: "technologies.filter.any" }, ...kinds]}
        onChange={(kind) => onFilter({ unlocks: kind === ANY ? null : (kind as UnlockKind) })}
      />
      {mods.length > 0 && (
        <Select
          label={t("technologies.filter.source")}
          value={filter.source === null ? ANY : `=${filter.source}`}
          choices={[
            { value: ANY, label: "technologies.filter.all_sources" },
            { value: "=", label: "technologies.filter.base_game" },
            ...mods.map((mod) => ({ value: `=${mod}`, text: mod })),
          ]}
          onChange={(mod) => onFilter({ source: mod === ANY ? null : mod.slice(1) })}
        />
      )}
      <HelpLink place="technologies" topic={t("technologies.title_unnamed")} />
    </span>
  );
}

/** The window on what `country` has researched, which opens on the technology `first`. */
function Shown({ country, first }: { country: number; first: string | null }) {
  const t = useT();
  const close = useTechnologiesStore((s) => s.close);
  const asTree = useTechnologiesStore((s) => s.asTree);
  const filtersHidden = useTechnologiesStore((s) => s.asTree && s.filtersHidden);
  const node = useGalaxyStore((s) => s.countries.get(country));
  const technologies = useRegistry("technologies");
  const hasData = useGameDataStore(hasGameData);
  const page = usePage("research", country);
  const read = bothRead(technologies, page);
  const catalogue = valueOf(technologies) ?? NO_TECHNOLOGIES;
  const research: ResearchView | null = valueOf(page) ?? null;

  const [filter, setFilter] = useState(NO_FILTER);
  const [group, setGroup] = useState<string | null>(null);
  const [picked, setChosen] = useState(first);
  // The list always has a row lit. The tree opens whole, so there only the player or a search picks.
  const [firstListed, setFirstListed] = useState<string | null>(null);
  const chosen = picked ?? (asTree ? null : firstListed);

  const index = useMemo(() => searchIndex(catalogue), [catalogue]);
  const rows = useMemo(() => technologyRows(catalogue, research), [catalogue, research]);
  const byKey = useMemo(() => new Map(rows.map((row) => [row.def.key, row])), [rows]);
  const kept = useMemo(() => filteredRows(rows, index, filter), [rows, index, filter]);
  const groups = useTextMemo(() => technologyGroups(rows, kept), [rows, kept]);
  const listed = useMemo(() => kept.filter((row) => inGroup(row, group)), [kept, group]);
  const shown = useMemo(() => new Map(listed.map((row) => [row.def.key, row])), [listed]);
  const keys = useMemo(() => [...shown.keys()], [shown]);

  const lit = useMemo(() => (keys.length === rows.length ? null : new Set(keys)), [keys, rows]);

  const ready = read.kind === "ready";
  const searching = filter.query.trim() !== "";
  const narrowed = group !== null || filter.unlocks !== null || filter.source !== null;
  const row = chosen === null ? undefined : byKey.get(chosen);
  const name = node === undefined ? "" : entityName("country", node);
  const clear = () => {
    setGroup(null);
    setFilter(({ query }) => ({ ...NO_FILTER, query }));
  };
  const light = (key: string | null) => {
    setFirstListed(key);
    if (searching) setChosen(key);
    else if (!asTree) setChosen(null);
  };
  const retry = () => {
    if (technologies.kind === "failed") requestRegistry("technologies");
    if (page.kind === "failed") retryPage("research", country)();
  };

  return (
    <BrowseDialog
      title={
        name === "" ? t("technologies.title_unnamed") : t("technologies.title", { empire: name })
      }
      className={["tech", asTree && "as-tree", filtersHidden && "no-filters"]
        .filter(Boolean)
        .join(" ")}
      onClose={close}
      searchLabel={t("technologies.search")}
      searchPlaceholder={t("technologies.search_hint")}
      query={filter.query}
      onQuery={(query) => setFilter((held) => ({ ...held, query }))}
      hint={
        <Filters
          catalogue={catalogue}
          filter={filter}
          onFilter={(part) => setFilter((held) => ({ ...held, ...part }))}
          onClear={filtersHidden && group !== null ? clear : undefined}
        />
      }
      tree={{
        label: t("technologies.list.groups"),
        groups: groups.map(({ standing, icon, ...group }) => ({
          ...group,
          icon: standing ? <GroupMark group={standing} /> : icon && <CategoryIcon icon={icon} />,
        })),
        total: kept.length,
        selected: group,
        onSelect: setGroup,
        under:
          research === null ? undefined : (
            <CurrentResearch
              country={country}
              areas={research.held.areas}
              byKey={byKey}
              onShow={setChosen}
            />
          ),
      }}
      keys={keys}
      found={searching ? keys.slice(0, 1) : keys}
      rows={{
        label: t("technologies.list.label"),
        idPrefix: "tech-row-",
        rowClassName: "tech-row",
        heading: (key) => {
          const listedRow = shown.get(key);
          return listedRow === undefined ? "" : rowHeading(listedRow);
        },
        none: t(narrowed ? "technologies.list.none_filtered" : "technologies.list.none"),
        after: keys.length === 0 && narrowed && (
          <button type="button" className="tech-clear" onClick={clear}>
            {t("technologies.list.clear")}
          </button>
        ),
        renderRow: (key) => {
          const listedRow = shown.get(key);
          return listedRow === undefined ? null : <Row row={listedRow} />;
        },
      }}
      canvas={
        asTree && research !== null ? (
          <TechnologyTree
            rows={rows}
            byKey={byKey}
            tiers={research.tiers}
            chosen={chosen}
            lit={lit}
            onChoose={setChosen}
          />
        ) : undefined
      }
      unread={
        !hasData ? (
          t("technologies.block.needs_game_data")
        ) : ready ? (
          research === null && t("technologies.none_held")
        ) : (
          <ReadLine
            read={read}
            waiting={t("technologies.reading")}
            failed={(error) => t("technologies.unreadable", { error })}
            onRetry={retry}
          />
        )
      }
      highlighted={chosen !== null && shown.has(chosen) ? chosen : null}
      onHighlight={setChosen}
      onFound={light}
      onChoose={() => undefined}
      detail={
        ready && research !== null && row !== undefined ? (
          <TechnologyDetail
            key={row.def.key}
            country={country}
            row={row}
            rows={rows}
            byKey={byKey}
            research={research}
            onShow={setChosen}
            onClose={asTree ? () => setChosen(null) : undefined}
          />
        ) : undefined
      }
      foot={<EditFoot onDone={close} />}
    />
  );
}

/** An empire's technologies, over the map. */
export function TechnologiesWindow() {
  const country = useTechnologiesStore((s) => s.country);
  const technology = useTechnologiesStore((s) => s.technology);
  return country === null ? null : <Shown key={country} country={country} first={technology} />;
}
