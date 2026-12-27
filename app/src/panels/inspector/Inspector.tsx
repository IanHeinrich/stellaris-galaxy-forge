import { useEffect, useMemo } from "react";
import { documentCapabilities, supports } from "../../lib/capabilities";
import type { MessageKey } from "../../lib/i18n";
import { shortcutLabel } from "../../lib/keys";
import { laneLabel, leaderName, nebulaNameIn } from "../../lib/names";
import { useEditorStore } from "../../store/editorStore";
import { useFileSessionStore } from "../../store/fileSessionStore";
import { systemNameOf, useGalaxyStore } from "../../store/galaxyStore";
import { hasGameData, useGameDataStore } from "../../store/gameDataStore";
import { useT, useTextMemo } from "../../store/app/languageStore";
import { lastAnswer, usePageStore } from "../../store/pages/pageStore";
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
import { useEntryName } from "./entryNames";
import { useKeptScroll } from "./useKeptScroll";

/** The label of each tab, by key. */
const TAB_LABELS: Record<InspectorTab, MessageKey> = {
  overview: "inspector.tabs.overview",
  scripts: "inspector.tabs.scripts",
  contents: "inspector.tabs.contents",
  lanes: "inspector.tabs.lanes",
  data: "inspector.tabs.data",
  source: "inspector.tabs.source",
};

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
  const leaders = usePageStore((s) =>
    ref.kind === "leader" ? lastAnswer(s.held, "leaders", ref.country) : undefined,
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
  const nameOf = useEntryName();
  const popTo = useInspectorStore((s) => s.popTo);
  const home = useInspectorStore((s) => s.home);
  const back = useInspectorStore((s) => s.back);
  const select = useEditorStore((s) => s.select);
  const t = useT();
  if (stack.length === 1 && stack[0].ref.kind === "galaxy") return null;
  const path = [
    t("inspector.crumbs.galaxy"),
    ...stack.filter(({ ref }) => ref.kind !== "galaxy").map(nameOf),
  ];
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
      <span className="ins-path" title={siblings === undefined ? undefined : path.join(" › ")}>
        <button type="button" className="link" onClick={() => home() || void select(null)}>
          {t("inspector.crumbs.galaxy")}
        </button>
        {stack.map((entry, i) =>
          entry.ref.kind === "galaxy" ? null : (
            <span key={`${entry.label}-${i}`} title={nameOf(entry)}>
              <span className="sep">›</span>
              {i === stack.length - 1 ? (
                <span className="here">{nameOf(entry)}</span>
              ) : (
                <button type="button" className="link" onClick={() => popTo(i)}>
                  {nameOf(entry)}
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
  const view = usePageStore((s) =>
    addr === null ? undefined : lastAnswer(s.held, "view", { addr, path: [] }),
  );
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
  const label = useEntryName()(entry);
  return <View entry={label === entry.label ? entry : { ...entry, label }} />;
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
  const page = useKeptScroll();
  const t = useT();
  const hasContents = useHasContents(entry.ref);
  const siblings = useSiblings(entry);
  const capabilities = useFileSessionStore(documentCapabilities);
  const gameData = useGameDataStore(hasGameData);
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
    <div className="inspector" ref={page}>
      <TabStrip tabs={tabs} />
      <div className="ins-body">
        <Breadcrumb siblings={siblings} />
        <Body entry={entry} />
      </div>
    </div>
  );
}
