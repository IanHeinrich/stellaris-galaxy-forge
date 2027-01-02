import { useEffect, useRef, type KeyboardEvent, type MouseEvent, type ReactNode } from "react";
import { useShallow } from "zustand/react/shallow";
import { useFileSessionStore } from "../../store/fileSessionStore";
import { openRoute } from "./openRoute";
import { useT } from "../../store/app/languageStore";
import { useLayoutStore } from "../../store/app/layoutStore";
import {
  OPEN_TABS,
  navigableRows,
  nothingMatches,
  openSections,
  openTabs,
  pressRow,
  selectedRow,
  steppedKey,
  type Row,
  type Tab,
} from "../../lib/openRows";
import {
  useOpenScreenStore,
  watchWindowFocus,
  type OpenScreenState,
} from "../../store/file/openScreenStore";
import { useRecentsStore } from "../../store/file/recentsStore";
import { Dialog } from "../Dialog";
import { OpenDetails } from "./OpenDetails";
import { OpenFooter } from "./OpenFooter";
import { SectionRows } from "./OpenRows";
import { TabPanel, TabRail } from "./OpenTabs";
import { useDetailsFor } from "./useDetailsFor";
import "./open.css";
import { OPEN_KEYS, tabOfKey } from "./openKeys";

/** What the screen lists and whether it is opening one: everything but the details pane's reads. */
function screenLists(s: OpenScreenState) {
  return {
    filter: s.filter,
    tab: s.tab,
    campaigns: s.campaigns,
    campaignsError: s.campaignsError,
    scenarios: s.scenarios,
    scenariosError: s.scenariosError,
    scenarioNotices: s.scenarioNotices,
    files: s.files,
    fileErrors: s.fileErrors,
    expanded: s.expanded,
    loadingDirs: s.loadingDirs,
    missing: s.missing,
    busy: s.busy,
    rowError: s.rowError,
    selected: s.selected,
    sheet: s.sheet,
  };
}

/**
 * Everything on this machine worth opening: inline while nothing is open, a dialog over the map.
 * `footnote` goes under the buttons.
 */
export function OpenSave({ modal = false, footnote }: { modal?: boolean; footnote?: ReactNode }) {
  const t = useT();
  const pickAndOpen = useFileSessionStore((s) => s.pickAndOpen);
  const requestOpen = useFileSessionStore((s) => s.requestOpen);
  const hide = useLayoutStore((s) => s.hideOpenDialog);
  const showScenarioDialog = useLayoutStore((s) => s.showScenarioDialog);
  const recents = useRecentsStore((s) => s.recents);
  const lists = useOpenScreenStore(useShallow(screenLists));
  const actions = useOpenScreenStore.getState();
  const field = useRef<HTMLInputElement>(null);
  const rows = useRef(new Map<string, HTMLDivElement>());
  const firstPress = useRef<string | null>(null);
  const focusWithin = useRef(false);
  const closeSheet = useRef<HTMLButtonElement>(null);

  useEffect(() => {
    void useOpenScreenStore.getState().load();
    return watchWindowFocus();
  }, []);

  useEffect(() => {
    field.current?.focus();
  }, []);

  useEffect(() => {
    if (focusWithin.current && document.activeElement === document.body) field.current?.focus();
  });

  const sections = openSections(lists, recents);
  const tabs = openTabs(lists, recents);
  const walk = navigableRows(sections);
  const current = selectedRow(walk, lists.selected);
  const activeKey = current?.key;
  useDetailsFor(current, lists);

  useEffect(() => {
    if (activeKey !== undefined) rows.current.get(activeKey)?.scrollIntoView({ block: "nearest" });
  }, [activeKey]);

  const open = (path: string, asScenario: boolean) => {
    const route = openRoute(path, asScenario);
    if (route === "save") {
      void actions.open(path, route);
      return;
    }
    if (modal) hide();
    void requestOpen(path, { asScenario: route === "scenario", listings: lists.scenarios });
  };

  const browse = () => {
    if (modal) hide();
    void pickAndOpen(undefined, undefined, lists.scenarios);
  };

  const newScenario = () => {
    if (modal) hide();
    showScenarioDialog();
  };

  const pickTab = (tab: Tab["id"]) => {
    actions.setTab(tab);
    actions.select(null);
  };

  const activate = (row: Row | undefined, shift: boolean) => {
    if (!row || lists.busy !== null) return;
    switch (row.kind) {
      case "recent":
        open(row.doc.path, shift && row.doc.kind === "save");
        break;
      case "campaign":
        void actions.toggle(row.campaign.dir);
        break;
      case "save":
        open(row.file.path, shift);
        break;
      case "latest":
        open(row.path, shift);
        break;
      case "scenario":
        if (!row.disabled) open(row.listing.path, false);
        break;
    }
  };

  const idle = lists.busy === null;

  const onKeyDown = (e: KeyboardEvent<HTMLDivElement>) => {
    const tab = tabOfKey(e);
    const onControl = e.target !== field.current && e.target !== e.currentTarget;
    const editing = e.target === field.current && lists.filter !== "";
    const enter = OPEN_KEYS.open.matches(e) || OPEN_KEYS.asScenario.matches(e);
    // Only a window too narrow for the pane draws the sheet's button, so elsewhere Esc closes the screen.
    if (OPEN_KEYS.close.matches(e) && lists.sheet && closeSheet.current?.offsetParent) {
      e.stopPropagation();
      actions.setSheet(false);
    } else if (tab !== null && tab <= OPEN_TABS.length) {
      e.preventDefault();
      pickTab(OPEN_TABS[tab - 1]);
    } else if (e.key === "ArrowDown" || e.key === "ArrowUp") {
      e.preventDefault();
      actions.select(steppedKey(walk, current?.key ?? null, e.key === "ArrowDown" ? 1 : -1));
    } else if (enter && !onControl) {
      e.preventDefault();
      activate(current, OPEN_KEYS.asScenario.matches(e));
    } else if (
      (e.key === "ArrowRight" || e.key === "ArrowLeft") &&
      current?.kind === "campaign" &&
      !editing
    ) {
      e.preventDefault();
      if (e.key === "ArrowLeft" && current.expanded) actions.collapse();
      if (e.key === "ArrowRight" && !current.expanded) void actions.expand(current.campaign.dir);
    }
  };

  const press = (row: Row, e: MouseEvent) => {
    const result = pressRow(walk, row, e.detail, firstPress.current);
    if (result.select !== null) {
      firstPress.current = result.select;
      actions.select(result.select);
    }
    if (result.toggle !== null && idle) void actions.toggle(result.toggle);
    if (result.activate) activate(result.activate, e.shiftKey);
  };

  const body = (
    <>
      <div className="dialog-head">
        <h1>{t("file.open_screen.title")}</h1>
        {modal && (
          <button
            type="button"
            className="link"
            title={t("file.open_screen.close", { key: OPEN_KEYS.close.label })}
            aria-label={t("file.open_screen.close", { key: OPEN_KEYS.close.label })}
            onClick={hide}
          >
            ✕
          </button>
        )}
      </div>
      <div className="open-filter">
        <input
          ref={field}
          type="search"
          className="open-field"
          placeholder={t("file.open_screen.filter")}
          value={lists.filter}
          autoComplete="off"
          role="combobox"
          aria-expanded="true"
          aria-controls="open-list"
          aria-activedescendant={current ? `open-row-${current.key}` : undefined}
          onChange={(e) => {
            actions.setFilter(e.currentTarget.value);
            actions.select(null);
          }}
        />
      </div>
      <div className="open-body">
        <TabRail tabs={tabs} onPick={pickTab} />
        <TabPanel tab={lists.tab}>
          <div
            className={idle ? "open-list" : "open-list busy"}
            id="open-list"
            role="listbox"
            aria-label={t("file.open_screen.documents")}
            aria-busy={!idle}
          >
            {nothingMatches(lists, sections) && (
              <div className="open-note">{t("browser.dialog.no_matches")}</div>
            )}
            {sections.map((s) => (
              <SectionRows
                key={s.id}
                section={s}
                current={current}
                busy={lists.busy}
                rowError={lists.rowError}
                rows={rows}
                onPress={press}
                onForget={(path) => actions.forget(path)}
                onOpen={(path) => {
                  if (idle) open(path, false);
                }}
                onClear={() => actions.clear()}
                onShowAll={() => pickTab("recent")}
              />
            ))}
          </div>
        </TabPanel>
        <OpenDetails row={current} sheet={lists.sheet} closeSheet={closeSheet} />
      </div>
      <OpenFooter
        row={current}
        lists={lists}
        idle={idle}
        primary={current?.kind !== "latest"}
        onNewScenario={newScenario}
        onBrowse={browse}
        onAsScenario={(path) => open(path, true)}
      >
        {footnote}
      </OpenFooter>
    </>
  );

  const frame = (
    <div
      className="open-frame"
      tabIndex={-1}
      onKeyDown={onKeyDown}
      onFocus={() => (focusWithin.current = true)}
      onBlur={(e) => {
        if (e.relatedTarget !== null && !e.currentTarget.contains(e.relatedTarget)) {
          focusWithin.current = false;
        }
      }}
    >
      {body}
    </div>
  );

  if (modal) {
    return (
      <Dialog
        className="dialog open-screen"
        label={t("file.open_screen.title")}
        onClose={hide}
        onDismiss={hide}
      >
        {frame}
      </Dialog>
    );
  }
  return (
    <div className="launch">
      <div className="dialog open-screen">{frame}</div>
    </div>
  );
}
