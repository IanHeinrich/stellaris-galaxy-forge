import { useEffect, useMemo } from "react";
import { documentCapabilities, supports } from "../../lib/capabilities";
import { t, type MessageKey } from "../../lib/i18n";
import { shortcutLabel } from "../../lib/keys";
import type { CountryNode } from "../../generated/CountryNode";
import type { LeaderView } from "../../generated/LeaderView";
import type { PlanetPage } from "../../generated/PlanetPage";
import { bodyName } from "../../lib/details/labels";
import {
  laneLabel,
  leaderName,
  nebulaNameIn,
  speciesName,
  templateName,
  type Names,
} from "../../lib/names";
import { useEditorStore } from "../../store/editorStore";
import { useFileSessionStore } from "../../store/fileSessionStore";
import { systemNameOf, useGalaxyStore } from "../../store/galaxyStore";
import { useGameDataStore } from "../../store/gameDataStore";
import { useT, useTextMemo } from "../../store/languageStore";
import { useSceneStore } from "../../store/sceneStore";
import { useEntityStore, viewKey, type SpeciesRead } from "../../store/entityStore";
import {
  entityAddr,
  GALAXY_ENTRY,
  leaderEntry,
  systemTabsOf,
  tabsFor,
  useInspectorStore,
  type EntityRef,
  type Entry,
  type InspectorTab,
} from "../../store/inspectorStore";
import "./inspector.css";
import { Empty } from "./parts";
import { ChildView } from "./entity/ChildView";
import { INSPECTOR_VIEWS } from "./entity/views";

/** The label of each tab, by key. */
const TAB_LABELS: Record<InspectorTab, MessageKey> = {
  overview: "inspector.tabs.overview",
  scripts: "inspector.tabs.scripts",
  contents: "inspector.tabs.contents",
  lanes: "inspector.tabs.lanes",
  data: "inspector.tabs.data",
  source: "inspector.tabs.source",
};

/** What a crumb reads its name from: the galaxy's countries, the save bodies' pages, and the leaders and species as read. */
interface CrumbNames {
  selectedBodies: number;
  countries: ReadonlyMap<number, CountryNode>;
  pages: ReadonlyMap<number, PlanetPage>;
  leaders: ReadonlyMap<number, readonly LeaderView[]>;
  species: ReadonlyMap<number, SpeciesRead>;
  names: Names;
}

/**
 * What a crumb reads: a country's, a save body's, a leader's or a species' name as it stands now, since a
 * rename happens with its page open, how many bodies are selected, and any other page's label as it was opened.
 */
function crumbLabel(
  entry: Entry,
  { countries, pages, leaders, species, names, selectedBodies }: CrumbNames,
): string {
  if (entry.ref.kind === "bodies" && selectedBodies > 0) {
    return t("inspector.crumbs.n_selected", { n: selectedBodies });
  }
  if (entry.ref.kind === "country") {
    const country = countries.get(entry.ref.id);
    return country === undefined ? entry.label : templateName(country);
  }
  if (entry.ref.kind === "body") {
    const page = pages.get(entry.ref.id);
    return page === undefined ? entry.label : bodyName(page, names);
  }
  if (entry.ref.kind === "leader") {
    const { country, id } = entry.ref;
    const leader = leaders.get(country)?.find((each) => each.id === id);
    return leader === undefined ? entry.label : leaderName(leader);
  }
  if (entry.ref.kind === "species") {
    const read = species.get(entry.ref.id);
    return read === undefined ? entry.label : speciesName(read);
  }
  return entry.label;
}

/** The page before and after the one on top, in the order its list had when it was opened. */
interface Siblings {
  previous: { label: string; entry: Entry | undefined };
  next: { label: string; entry: Entry | undefined };
}

/**
 * The leaders before and after the one `entry` shows, passing over those gone since. The order
 * stays the one their empire's page had, since an edit to a level moves a leader in the list.
 */
function useSiblings({ ref, order }: Entry): Siblings | undefined {
  const t = useT();
  const leaders = useEntityStore((s) =>
    ref.kind === "leader" ? s.leaders.get(ref.country) : undefined,
  );
  if (ref.kind !== "leader" || leaders === undefined) return undefined;
  const byId = new Map(leaders.map((leader) => [leader.id, leader]));
  const listed = (order ?? [...byId.keys()]).flatMap((id) => byId.get(id) ?? []);
  const at = listed.findIndex((leader) => leader.id === ref.id);
  if (at < 0) return undefined;
  const entryAt = (i: number) =>
    i in listed ? leaderEntry(ref.country, listed[i].id, leaderName(listed[i])) : undefined;
  return {
    previous: { label: t("inspector.crumbs.previous_leader"), entry: entryAt(at - 1) },
    next: { label: t("inspector.crumbs.next_leader"), entry: entryAt(at + 1) },
  };
}

/** One of the breadcrumb's arrows. It keeps the focus at the end of the list, so it is never `disabled`. */
function StepButton({ to, glyph }: { to: Siblings["next"]; glyph: string }) {
  const step = useInspectorStore((s) => s.step);
  const { label, entry } = to;
  return (
    <button
      type="button"
      className="ins-step"
      aria-label={label}
      title={label}
      aria-disabled={entry === undefined}
      onClick={() => entry !== undefined && step(entry)}
    >
      {glyph}
    </button>
  );
}

export function Breadcrumb({ siblings }: { siblings?: Siblings }) {
  const stack = useInspectorStore((s) => s.stack);
  const countries = useGalaxyStore((s) => s.countries);
  const pages = useEntityStore((s) => s.pages);
  const leaders = useEntityStore((s) => s.leaders);
  const species = useEntityStore((s) => s.species);
  const names = useGameDataStore((s) => s.names);
  const selectedBodies = useSceneStore((s) => s.bodySelection?.ids.length ?? 0);
  const named: CrumbNames = { countries, pages, leaders, species, names, selectedBodies };
  const popTo = useInspectorStore((s) => s.popTo);
  const home = useInspectorStore((s) => s.home);
  const back = useInspectorStore((s) => s.back);
  const select = useEditorStore((s) => s.select);
  const t = useT();
  if (stack.length === 1 && stack[0].ref.kind === "galaxy") return null;
  return (
    <div className={siblings === undefined ? "ins-crumbs" : "ins-crumbs stepped"}>
      {stack.length > 1 && (
        <button
          type="button"
          className="ins-back"
          aria-label={t("inspector.crumbs.back")}
          title={t("inspector.crumbs.back_shortcut", { shortcut: shortcutLabel("inspectorBack") })}
          onClick={() => back()}
        >
          ‹
        </button>
      )}
      <span className="ins-path">
        <button type="button" className="link" onClick={() => home() || void select(null)}>
          {t("inspector.crumbs.galaxy")}
        </button>
        {stack.map((entry, i) =>
          entry.ref.kind === "galaxy" ? null : (
            <span key={`${entry.label}-${i}`}>
              <span className="sep">›</span>
              {i === stack.length - 1 ? (
                <span className="here">{crumbLabel(entry, named)}</span>
              ) : (
                <button type="button" className="link" onClick={() => popTo(i)}>
                  {crumbLabel(entry, named)}
                </button>
              )}
            </span>
          ),
        )}
      </span>
      {siblings !== undefined && (
        <span className="ins-steps">
          <StepButton to={siblings.previous} glyph="↑" />
          <StepButton to={siblings.next} glyph="↓" />
        </span>
      )}
    </div>
  );
}

/**
 * Whether the entity on top lists anything: a kind whose entity comes back with no contents
 * drops the tab. Unknown until the read lands, and a system always has one.
 */
function useHasContents(ref: EntityRef): boolean {
  const addr = entityAddr(ref);
  const view = useEntityStore((s) => (addr === null ? undefined : s.views.get(viewKey(addr))));
  if (addr === null || ref.kind === "system") return true;
  return view === undefined || view.contents.length > 0;
}

function TabStrip({ tabs }: { tabs: InspectorTab[] }) {
  const tab = useInspectorStore((s) => s.tab);
  const setTab = useInspectorStore((s) => s.setTab);
  const t = useT();
  if (tabs.length < 2) return null;
  return (
    <div className="ins-tabs" role="tablist" aria-label={t("inspector.tabs.label")}>
      {tabs.map((id) => (
        <button
          key={id}
          type="button"
          role="tab"
          aria-selected={tab === id}
          className={tab === id ? "ins-tab on" : "ins-tab"}
          onClick={() => setTab(id)}
        >
          {t(TAB_LABELS[id])}
        </button>
      ))}
    </div>
  );
}

/** The registered body for `entry`, or the placeholder when the document cannot answer for it. */
function Body({ entry }: { entry: Entry }) {
  const capabilities = useFileSessionStore(documentCapabilities);
  const view = INSPECTOR_VIEWS[entry.ref.kind];
  const View = supports(capabilities, view.requires) ? view.component : ChildView;
  return <View entry={entry} />;
}

/**
 * The navigator: one anatomy for every entity, with the map selection deciding the root of the
 * stack and drill-downs pushing onto it.
 */
export function Inspector() {
  const selection = useEditorStore((s) => s.selection);
  const selectedLane = useEditorStore((s) => s.selectedLane);
  const selectedNebula = useEditorStore((s) => s.selectedNebula);
  const status = useFileSessionStore((s) => s.status);
  const systems = useGalaxyStore((s) => s.systems);
  const nebulae = useGalaxyStore((s) => s.nebulae);
  const names = useGameDataStore((s) => s.names);
  const setRoot = useInspectorStore((s) => s.setRoot);
  const stack = useInspectorStore((s) => s.stack);
  const tab = useInspectorStore((s) => s.tab);
  const setTab = useInspectorStore((s) => s.setTab);
  const entry = stack[stack.length - 1];
  const t = useT();
  const hasContents = useHasContents(entry.ref);
  const siblings = useSiblings(entry);
  const capabilities = useFileSessionStore(documentCapabilities);
  const gameData = useGameDataStore((s) => s.status === "ready");
  const { scripts, data } = systemTabsOf(capabilities, gameData);
  const tabs = useMemo(
    () => tabsFor(entry.ref, hasContents, { scripts, data }),
    [entry.ref, hasContents, scripts, data],
  );

  const root = useTextMemo<Entry>(() => {
    const name = (id: number) => systemNameOf(systems, names, id);
    if (selectedNebula !== null) {
      return {
        ref: { kind: "nebula", index: selectedNebula },
        label: nebulaNameIn(names, nebulae[selectedNebula], selectedNebula),
      };
    }
    if (selectedLane) {
      const { a, b } = selectedLane;
      return { ref: { kind: "lane", a, b }, label: laneLabel(name(a), name(b)) };
    }
    if (selection.length > 1) {
      return { ref: { kind: "selection" }, label: t("counts.system", { n: selection.length }) };
    }
    if (selection.length === 1) {
      return { ref: { kind: "system", id: selection[0] }, label: name(selection[0]) };
    }
    return GALAXY_ENTRY;
  }, [selection, selectedLane, selectedNebula, systems, nebulae, names, t]);

  useEffect(() => setRoot(root), [root, setRoot]);

  // An entity that turns out to list nothing drops its Contents tab from under the reader.
  useEffect(() => {
    if (!tabs.includes(tab)) setTab(tabs[0]);
  }, [tabs, tab, setTab]);

  if (status !== "ready") return <Empty>{t("inspector.empty.open_a_save")}</Empty>;
  return (
    <div className="inspector">
      <TabStrip tabs={tabs} />
      <div className="ins-body">
        <Breadcrumb siblings={siblings} />
        <Body entry={entry} />
      </div>
    </div>
  );
}
