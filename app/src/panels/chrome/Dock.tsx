import { useLayoutEffect, useRef, useState, type CSSProperties, type RefObject } from "react";
import { documentCapabilities } from "../../lib/capabilities";
import { shortcutLabel } from "../../lib/keys";
import { useT } from "../../store/app/languageStore";
import { useEmpireCount, usePointCount } from "../../store/browserRows";
import { useEditorStore } from "../../store/editorStore";
import { useFileSessionStore } from "../../store/fileSessionStore";
import { useLayoutStore, type DockTab } from "../../store/app/layoutStore";
import { useFreshIssues } from "../../store/issuesStore";
import { useWatchlistStore } from "../../store/galaxy/watchlistStore";
import { AreaBoundary } from "../Boundary";
import { DOCK_TAB_REGISTRY, dockTabsFor } from "./dockTabs";

const PANEL_ID = "dock-panel";

const DOCK_KEY = shortcutLabel("toggleDock");

function tabId(tab: DockTab): string {
  return `dock-tab-${tab}`;
}

/** The chosen tab, or the first one listed when the open document cannot answer for it. */
function useShownTab(): DockTab {
  const tab = useLayoutStore((s) => s.tab);
  const tabs = dockTabsFor(useFileSessionStore(documentCapabilities));
  return tabs.includes(tab) ? tab : tabs[0];
}

function Body({ tab }: { tab: DockTab }) {
  const Panel = DOCK_TAB_REGISTRY[tab].component;
  return (
    <AreaBoundary place="panel" resetKey={tab}>
      <Panel />
    </AreaBoundary>
  );
}

function Resizer() {
  const t = useT();
  const setWidth = useLayoutStore((s) => s.setWidth);
  const dragging = useRef(false);
  return (
    <div
      className="dock-resizer"
      role="separator"
      aria-label={t("chrome.dock.resize")}
      aria-orientation="vertical"
      onPointerDown={(e) => {
        e.preventDefault();
        e.currentTarget.setPointerCapture(e.pointerId);
        dragging.current = true;
      }}
      onPointerMove={(e) => {
        if (dragging.current) setWidth(window.innerWidth - e.clientX);
      }}
      onPointerUp={(e) => {
        dragging.current = false;
        e.currentTarget.releasePointerCapture(e.pointerId);
      }}
      onPointerCancel={() => {
        dragging.current = false;
      }}
    />
  );
}

/** A tab's width before it stretches to fill the strip: its padding, contents and the gaps between them. */
function naturalWidth(tab: Element): number {
  const style = getComputedStyle(tab);
  const parts = [...tab.children].map((part) => part.getBoundingClientRect().width);
  const gaps = Math.max(0, parts.length - 1) * parseFloat(style.columnGap);
  return (
    parts.reduce((sum, width) => sum + width, 0) +
    gaps +
    parseFloat(style.paddingLeft) +
    parseFloat(style.paddingRight)
  );
}

/** Whether the tabs at their natural widths overflow the list, measured on resize and whenever `content` changes. */
function useTwoRows(list: RefObject<HTMLDivElement | null>, content: string): boolean {
  const [twoRows, setTwoRows] = useState(false);
  useLayoutEffect(() => {
    const el = list.current;
    if (!el) return;
    const measure = () => {
      const needed = [...el.children].reduce((sum, tab) => sum + naturalWidth(tab), 0);
      setTwoRows(needed > el.getBoundingClientRect().width);
    };
    measure();
    const observer = new ResizeObserver(measure);
    observer.observe(el);
    return () => observer.disconnect();
  }, [list, content]);
  return twoRows;
}

function TabStrip({ tab }: { tab: DockTab }) {
  const t = useT();
  const setTab = useLayoutStore((s) => s.setTab);
  const toggleDock = useLayoutStore((s) => s.toggleDock);
  const { fresh, errors } = useFreshIssues();
  const changes = useEditorStore((s) => s.history.undo.length);
  const capabilities = useFileSessionStore(documentCapabilities);
  const empires = useEmpireCount();
  const points = usePointCount();
  const watched = useWatchlistStore((s) => s.entries.length);
  const counts: Record<DockTab, number | null> = {
    inspector: null,
    empires,
    poi: points,
    watchlist: watched,
    issues: fresh.length,
    changes,
  };
  const tabs = dockTabsFor(capabilities);
  const list = useRef<HTMLDivElement>(null);
  const twoRows = useTwoRows(
    list,
    tabs.map((id) => `${t(DOCK_TAB_REGISTRY[id].short)}:${counts[id]}`).join(),
  );
  return (
    <div className="dock-tabs">
      <div
        ref={list}
        className={twoRows ? "dock-tablist two-rows" : "dock-tablist"}
        role="tablist"
        aria-label={t("chrome.dock.label")}
        style={{ "--dock-cols": Math.ceil(tabs.length / 2) } as CSSProperties}
      >
        {tabs.map((id) => {
          const count = counts[id];
          return (
            <button
              key={id}
              type="button"
              role="tab"
              id={tabId(id)}
              aria-controls={PANEL_ID}
              aria-selected={tab === id}
              className={tab === id ? "dock-tab on" : "dock-tab"}
              title={t(DOCK_TAB_REGISTRY[id].label)}
              onClick={() => setTab(id)}
            >
              <span className="label">{t(DOCK_TAB_REGISTRY[id].short)}</span>
              {count !== null && count > 0 && (
                <span className={id === "issues" && errors > 0 ? "count warn" : "count"}>
                  {count}
                </span>
              )}
            </button>
          );
        })}
      </div>
      <button
        type="button"
        className="dock-collapse icon"
        title={t("chrome.dock.collapse_titled", { key: DOCK_KEY })}
        aria-label={t("chrome.dock.collapse")}
        onClick={toggleDock}
      >
        ⇥
      </button>
    </div>
  );
}

/** The full-height right dock: one tab strip over the panel the tab selects. */
export function Dock() {
  const t = useT();
  const tab = useShownTab();
  const width = useLayoutStore((s) => s.width);
  const collapsed = useLayoutStore((s) => s.collapsed);
  const toggleDock = useLayoutStore((s) => s.toggleDock);

  if (collapsed) {
    return (
      <aside className="dock collapsed">
        <button
          type="button"
          className="dock-collapse icon"
          title={t("chrome.dock.show_titled", { key: DOCK_KEY })}
          aria-label={t("chrome.dock.show")}
          onClick={toggleDock}
        >
          ⇤
        </button>
      </aside>
    );
  }
  return (
    <aside className="dock" style={{ width }}>
      <Resizer />
      <TabStrip tab={tab} />
      <div className="dock-body" role="tabpanel" id={PANEL_ID} aria-labelledby={tabId(tab)}>
        <Body tab={tab} />
      </div>
    </aside>
  );
}
