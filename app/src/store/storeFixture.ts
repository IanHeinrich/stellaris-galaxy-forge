import { vi } from "vitest";
import type { StoreApi } from "zustand";

import { useDetailsStore } from "./detailsStore";
import { useEditorStore } from "./editorStore";
import { useFileSessionStore } from "./fileSessionStore";
import { OPEN_RESULT, detailOf, SYSTEMS } from "./fixture";
import { useGalaxyStore } from "./galaxyStore";
import { useGameDataStore } from "./gameDataStore";
import { useGeneratorStore } from "./gameData/generatorStore";
import { useInitializerBrowserStore } from "./pickers/initializerBrowserStore";
import { useInspectorStore } from "./inspectorStore";
import { useIssuesStore } from "./issuesStore";
import { useKnownProblemsStore } from "./file/knownProblemsStore";
import { useLayoutStore } from "./app/layoutStore";
import { useLGateStore } from "./galaxy/lgateStore";
import { useMapChromeStore } from "./mapChromeStore";
import { useOpCheckStore } from "./app/opCheckStore";
import { resetOpenScreen } from "./file/openScreenStore";
import { usePaintModStore } from "./file/paintModStore";
import { usePageStore } from "./pages/pageStore";
import { usePlanetDataStore } from "./bodies/planetDataStore";
import { usePlanetMoveStore } from "./bodies/planetMoveStore";
import { useBugReportStore } from "./app/bugReportStore";
import { useQuestionStore } from "./questionStore";
import { useRecentsStore } from "./file/recentsStore";
import { DOCUMENT_SCOPED, GAME_DATA_SCOPED } from "./resetScopes";
import { useSceneStore } from "./sceneStore";
import { useAddBodyStore } from "./pickers/addBodyStore";
import { useMapPlacementStore } from "./pickers/mapPlacementStore";
import { useAddSystemStore } from "./pickers/addSystemStore";
import { useSavedSystemsStore } from "./pickers/savedSystemsStore";
import { useSaveSystemStore } from "./pickers/saveSystemStore";
import { useStarBuilderStore } from "./pickers/starBuilderStore";
import { useToolStore } from "./toolStore";
import { useUpdateStore } from "./app/updateStore";
import { useWatchlistStore } from "./galaxy/watchlistStore";
import { starClassesOf } from "../test/builders";
import { mockedIpc } from "../test/ipc";
import { goOn, questions } from "../test/questions";
import { detail, savedList } from "../test/builders";

const STORES: StoreApi<object>[] = [
  useEditorStore,
  useFileSessionStore,
  useGameDataStore,
  useGeneratorStore,
  useInitializerBrowserStore,
  useInspectorStore,
  useIssuesStore,
  useKnownProblemsStore,
  useLayoutStore,
  useLGateStore,
  useMapChromeStore,
  useOpCheckStore,
  usePageStore,
  usePaintModStore,
  usePlanetDataStore,
  usePlanetMoveStore,
  useBugReportStore,
  useQuestionStore,
  useRecentsStore,
  useSceneStore,
  useAddBodyStore,
  useMapPlacementStore,
  useAddSystemStore,
  useSavedSystemsStore,
  useSaveSystemStore,
  useStarBuilderStore,
  useToolStore,
  useUpdateStore,
  useWatchlistStore,
];

/** Every store back as it started, with no document open and nothing read; every spy reset. */
export function resetStores(): void {
  vi.resetAllMocks();
  useGalaxyStore.getState().clear();
  useDetailsStore.getState().clear();
  resetOpenScreen();
  for (const reset of [...DOCUMENT_SCOPED, ...GAME_DATA_SCOPED]) reset();
  for (const store of STORES) store.setState({ ...store.getInitialState() });
}

/**
 * The answers every session needs to open and edit: the sample save opens, a system reads back
 * as the galaxy store holds it, and every question is agreed to.
 */
export function armSession(): void {
  mockedIpc.onProgress.mockResolvedValue(() => undefined);
  mockedIpc.openDocument.mockResolvedValue(OPEN_RESULT);
  mockedIpc.getSystem.mockImplementation(async (id) => {
    const system = useGalaxyStore.getState().systems.get(id);
    if (!system) throw { kind: "not_found", message: detail(`no system ${id}`) };
    if (!SYSTEMS.some((s) => s.id === id)) return { system, neighbours: [], nebula: null };
    return { ...detailOf(id), system };
  });
  mockedIpc.closeDocument.mockResolvedValue();
  mockedIpc.warmDetails.mockResolvedValue([]);
  mockedIpc.saveIsUnfamiliar.mockResolvedValue(false);
  mockedIpc.getIssues.mockResolvedValue(OPEN_RESULT.issues);
  questions.mockImplementation(goOn);
  mockedIpc.checkOp.mockResolvedValue(null);
  mockedIpc.knownProblems.mockResolvedValue({ problems: [], unchecked_game: null });
  mockedIpc.turnedOffEdits.mockResolvedValue([]);
  mockedIpc.editCrashed.mockResolvedValue(false);
  mockedIpc.getSpecialSystems.mockResolvedValue({ systems: [], counts: [], with_game_data: false });
  mockedIpc.getScenarioOwners.mockResolvedValue(null);
  mockedIpc.getSavedSystems.mockResolvedValue(savedList([]));
}

/**
 * Lands the install's star classes (`class key -> its star bodies`), the planet classes of those
 * bodies and of any `worlds`, and the `names` the game localises them to.
 */
export function armStarClasses(
  stars: Record<string, string[]>,
  names: Record<string, string> = {},
  worlds: string[] = [],
): void {
  useGameDataStore.setState({
    names: new Map(Object.entries(names)),
    ...starClassesOf(stars, worlds),
  });
}
