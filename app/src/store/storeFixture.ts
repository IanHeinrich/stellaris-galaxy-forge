import { vi } from "vitest";
import type { StoreApi } from "zustand";

import { useDetailsStore } from "./detailsStore";
import { useEditorStore } from "./editorStore";
import { useEntityStore } from "./entityStore";
import { useFileSessionStore } from "./fileSessionStore";
import { OPEN_RESULT, detailOf, SYSTEMS } from "./fixture";
import { useGalaxyStore } from "./galaxyStore";
import { useGameDataStore } from "./gameDataStore";
import { useGeneratorStore } from "./generatorStore";
import { useInitializerBrowserStore } from "./initializerBrowserStore";
import { useInspectorStore } from "./inspectorStore";
import { useIssuesStore } from "./issuesStore";
import { useKnownProblemsStore } from "./knownProblemsStore";
import { useLayoutStore } from "./layoutStore";
import { useLGateStore } from "./lgateStore";
import { useMapChromeStore } from "./mapChromeStore";
import { useOpCheckStore } from "./opCheckStore";
import { resetOpenScreen } from "./openScreenStore";
import { usePaintModStore } from "./paintModStore";
import { usePlanetDataStore } from "./planetDataStore";
import { usePlanetMoveStore } from "./planetMoveStore";
import { useProblemReportStore } from "./problemReportStore";
import { useRecentsStore } from "./recentsStore";
import { DOCUMENT_SCOPED, GAME_DATA_SCOPED } from "./resetScopes";
import { useSceneStore } from "./sceneStore";
import { useSpecialPickerStore } from "./specialPickerStore";
import { useStarBuilderStore } from "./starBuilderStore";
import { useScriptsStore } from "./scriptsStore";
import { useToolStore } from "./toolStore";
import { useUpdateStore } from "./updateStore";
import { useWatchlistStore } from "./watchlistStore";
import { starClassesOf } from "../test/builders";
import { mockedIpc } from "../test/ipc";
import { detail } from "../test/builders";

const STORES: StoreApi<object>[] = [
  useEditorStore,
  useEntityStore,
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
  usePaintModStore,
  usePlanetDataStore,
  usePlanetMoveStore,
  useProblemReportStore,
  useRecentsStore,
  useSceneStore,
  useScriptsStore,
  useSpecialPickerStore,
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
  mockedIpc.confirm.mockResolvedValue(true);
  mockedIpc.checkOp.mockResolvedValue(null);
  mockedIpc.knownProblems.mockResolvedValue({ problems: [], unchecked_game: null });
  mockedIpc.turnedOffEdits.mockResolvedValue([]);
  mockedIpc.editCrashed.mockResolvedValue(false);
  mockedIpc.getSpecialSystems.mockResolvedValue({ systems: [], counts: [], with_game_data: false });
  mockedIpc.getScenarioOwners.mockResolvedValue(null);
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
