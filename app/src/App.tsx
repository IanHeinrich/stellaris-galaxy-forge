import { getCurrentWindow } from "@tauri-apps/api/window";
import { useEffect } from "react";
import "./App.css";
import { documentName } from "./lib/backups";
import { isEditableTarget } from "./lib/keys";
import { barShows } from "./lib/visual/barMode";
import { MapCanvas } from "./map/MapCanvas";
import { ContextMenu } from "./panels/overlays/ContextMenu";
import { LoadingOverlay } from "./panels/overlays/LoadingOverlay";
import { InitializerBrowser } from "./panels/initializers/Browser";
import { SpecialPicker } from "./panels/specialPicker/SpecialPicker";
import { StarBuilder } from "./panels/starBuilder/StarBuilder";
import { StarPicker } from "./panels/starPicker/StarPicker";
import { browseInitializers } from "./panels/initializerEntry";
import { CopyNotice } from "./panels/chrome/CopyNotice";
import { DiskChangeNotice } from "./panels/chrome/DiskChangeNotice";
import { Dock } from "./panels/chrome/Dock";
import { EditMenu } from "./panels/chrome/EditMenu";
import { FileMenu } from "./panels/chrome/FileMenu";
import { PaintBadge } from "./panels/chrome/PaintBadge";
import { KnownProblemsNotice } from "./panels/chrome/KnownProblemsNotice";
import { PaintNotice } from "./panels/chrome/PaintNotice";
import { SceneCrumb } from "./panels/chrome/SceneCrumb";
import { CutBar } from "./panels/chrome/CutBar";
import { PrepareLegend } from "./panels/chrome/PrepareLegend";
import { TiltControl } from "./panels/chrome/TiltControl";
import { HelpMenu } from "./panels/chrome/HelpMenu";
import { LayersMenu } from "./panels/chrome/LayersMenu";
import { LayerToggles } from "./panels/chrome/LayerToggles";
import { ExportDialog } from "./panels/file/ExportDialog";
import { Launch } from "./panels/file/Launch";
import { NewScenarioDialog } from "./panels/file/NewScenarioDialog";
import { OpenModeDialog } from "./panels/file/OpenModeDialog";
import { OpenScenarioDialog } from "./panels/file/OpenScenarioDialog";
import { MapTooltip } from "./panels/overlays/MapTooltip";
import { FeZoneFitDialog } from "./panels/overlays/FeZoneFitDialog";
import { AddMegastructureDialog } from "./panels/overlays/AddMegastructureDialog";
import { AddAmbientObjectDialog } from "./panels/overlays/AddAmbientObjectDialog";
import { SaveIssuesDialog } from "./panels/overlays/SaveIssuesDialog";
import { ChangedOnDiskDialog } from "./panels/overlays/ChangedOnDiskDialog";
import { KnownProblemDialog } from "./panels/overlays/KnownProblemDialog";
import { KnownProblemsDialog } from "./panels/overlays/KnownProblemsDialog";
import { SaveAnywayDialog } from "./panels/overlays/SaveAnywayDialog";
import { EditorChooser } from "./panels/overlays/EditorChooser";
import { UpdateBadge } from "./panels/chrome/UpdateBadge";
import { UpdateDialog } from "./panels/overlays/UpdateDialog";
import { OpenSave } from "./panels/file/OpenSave";
import { SEARCH_INPUT_ID, Search } from "./panels/search/Search";
import { StatusBar } from "./panels/chrome/StatusBar";
import { ToolOptions } from "./panels/chrome/ToolOptions";
import { ToolRail } from "./panels/chrome/ToolRail";
import { ViewMenu } from "./panels/chrome/ViewMenu";
import { TrafficLightInset, WindowControls } from "./panels/chrome/WindowControls";
import { pressKey, type CommandEffects } from "./store/commands";
import { useFileSessionStore } from "./store/fileSessionStore";
import { useGameDataStore } from "./store/gameDataStore";
import { useT } from "./store/languageStore";
import { useLayoutStore } from "./store/layoutStore";
import { usePaintModStore } from "./store/paintModStore";
import { useBarMode, useSceneSystem } from "./store/sceneStore";
import { useUpdateStore } from "./store/updateStore";

function FileState() {
  const t = useT();
  const path = useFileSessionStore((s) => s.path);
  const copy = useFileSessionStore((s) => s.copy);
  const title = useFileSessionStore((s) => s.title);
  const dirty = useFileSessionStore((s) => s.dirty);
  const saving = useFileSessionStore((s) => s.saving);
  const progress = useFileSessionStore((s) => s.progress);
  if (saving) {
    const percent = Math.round((progress?.fraction ?? 0) * 100);
    return (
      <div className="save-progress" title={t("chrome.top_bar.saving_title")}>
        <span>{t("chrome.top_bar.saving", { percent: String(percent) })}</span>
        <div className="progress-bar">
          <div className="progress-fill" style={{ width: `${percent}%` }} />
        </div>
      </div>
    );
  }
  const name = documentName({ path, title, copy });
  return (
    <>
      <span className="file-name" title={path ?? name} data-tauri-drag-region>
        {name}
        {dirty && (
          <span className="dirty-marker" title={t("chrome.top_bar.unsaved")}>
            {" "}
            ●
          </span>
        )}
      </span>
      <PaintBadge />
    </>
  );
}

function TopBar() {
  const t = useT();
  const ready = useFileSessionStore((s) => s.status === "ready");
  return (
    <header className="top-bar" data-tauri-drag-region>
      <TrafficLightInset />
      <img className="app-icon" src="/app-icon.png" alt="" data-tauri-drag-region />
      <nav className="menu-bar" aria-label={t("chrome.top_bar.menus")} data-tauri-drag-region>
        <FileMenu />
        <EditMenu />
        <ViewMenu />
        <HelpMenu />
      </nav>
      {ready && <FileState />}
      <Search />
      <span className="spacer" data-tauri-drag-region />
      <LayerToggles />
      <LayersMenu />
      <UpdateBadge />
      <WindowControls />
    </header>
  );
}

const EFFECTS: CommandEffects = {
  focusSearch: () => document.getElementById(SEARCH_INPUT_ID)?.focus(),
  browseInitializers,
};

function App() {
  const status = useFileSessionStore((s) => s.status);
  const shown = useSceneSystem();
  const barMode = useBarMode();
  const rail = barShows(barMode, "rail");
  const tools = barShows(barMode, "tools");
  const openDialog = useLayoutStore((s) => s.openDialog);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (pressKey(e, EFFECTS)) e.preventDefault();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, []);

  // The webview's own menu offers Back, Refresh and Print, none of which mean anything here,
  // and it covers the menus the map and the panels open on the same button.
  useEffect(() => {
    const onContextMenu = (e: MouseEvent) => {
      if (!isEditableTarget(e.target)) e.preventDefault();
    };
    window.addEventListener("contextmenu", onContextMenu);
    return () => window.removeEventListener("contextmenu", onContextMenu);
  }, []);

  useEffect(() => {
    const note = (e: Event) => {
      const target = e.target instanceof Element ? e.target : null;
      useLayoutStore.getState().noteEventSource(target?.closest(".dock") != null);
    };
    window.addEventListener("pointerdown", note, { capture: true });
    window.addEventListener("keydown", note, { capture: true });
    return () => {
      window.removeEventListener("pointerdown", note, { capture: true });
      window.removeEventListener("keydown", note, { capture: true });
    };
  }, []);

  useEffect(() => {
    void useGameDataStore.getState().start();
  }, []);

  useEffect(() => {
    void useUpdateStore.getState().start();
  }, []);

  useEffect(() => {
    void usePaintModStore.getState().refresh();
  }, []);

  useEffect(() => {
    const unlisten = getCurrentWindow().onFocusChanged(({ payload: focused }) => {
      if (!focused) return;
      void usePaintModStore.getState().refresh();
      void useFileSessionStore.getState().checkDisk();
    });
    return () => void unlisten.then((f) => f());
  }, []);

  useEffect(() => {
    const unlisten = getCurrentWindow().onCloseRequested(async (e) => {
      if (!(await useFileSessionStore.getState().confirmDiscard())) e.preventDefault();
    });
    return () => void unlisten.then((f) => f());
  }, []);

  return (
    <div className="app">
      <TopBar />
      <CopyNotice />
      <PaintNotice />
      <DiskChangeNotice />
      <KnownProblemsNotice />
      <div className="main">
        {status === "ready" && rail && <ToolRail />}
        <div className="map-area">
          <MapCanvas />
          {status === "ready" && tools && <ToolOptions />}
          {status === "ready" && shown !== null && <SceneCrumb system={shown} />}
          {status === "ready" && <CutBar />}
          {status === "ready" && <PrepareLegend />}
          <TiltControl />
          <ContextMenu />
          <MapTooltip />
          {status !== "ready" && <Launch />}
          {status === "ready" && openDialog && <OpenSave modal />}
          <NewScenarioDialog />
          <FeZoneFitDialog />
          <AddMegastructureDialog />
          <AddAmbientObjectDialog />
          <SaveIssuesDialog />
          <ChangedOnDiskDialog />
          <SaveAnywayDialog />
          <KnownProblemDialog />
          <KnownProblemsDialog />
          <OpenModeDialog />
          <OpenScenarioDialog />
          <UpdateDialog />
          <ExportDialog />
          <InitializerBrowser />
          <SpecialPicker />
          <StarBuilder />
          <StarPicker />
          <EditorChooser />
        </div>
        {status === "ready" && <Dock />}
      </div>
      <StatusBar />
      <LoadingOverlay />
    </div>
  );
}

export default App;
