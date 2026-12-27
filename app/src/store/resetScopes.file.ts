import { useAmbientObjectAddStore } from "./megastructures/ambientObjectAdd";
import { useAnomalyPickerStore } from "./bodies/anomalyPickerStore";
import { useCivicPickerStore } from "./empires/civicPickerStore";
import { useDamagedSaveStore } from "./file/damagedSaveStore";
import { useDepositPickerStore } from "./bodies/depositPickerStore";
import { useDigSitePickerStore } from "./bodies/digSitePickerStore";
import { forgetReclassify } from "./editor/editorEdits";
import { useFeZoneFitStore } from "./editor/feZoneEdits";
import { useFlagPickerStore } from "./pickers/flagPickerStore";
import { useEmpirePrecursorStore } from "./empires/empirePrecursorStore";
import { useEthicPickerStore } from "./empires/ethicPickerStore";
import { useGeneratorStore } from "./gameData/generatorStore";
import { useHeightPreviewStore } from "./editor/heightPreviewStore";
import { forgetPlanetOpens } from "./inspectorStore";
import { useKnownProblemsStore } from "./file/knownProblemsStore";
import { useMegastructureAddStore } from "./megastructures/megastructureAdd";
import { useModifierPickerStore } from "./bodies/modifierPickerStore";
import { useOpCheckStore } from "./app/opCheckStore";
import { useLeaderEditsStore } from "./leaders/leaderEdits";
import { useLeaderPickerStore } from "./leaders/leaderPickerStore";
import { usePageStore } from "./pages/pageStore";
import { useEmpireLookStore } from "./pickers/empireLookStore";
import { usePlanetLookStore } from "./pickers/planetLookStore";
import { usePlanetMoveStore } from "./bodies/planetMoveStore";
import { useResourcePickerStore } from "./empires/resourcePickerStore";
import { useQuestionStore } from "./questionStore";
import { useSceneStore } from "./sceneStore";
import { useAddSystemStore } from "./pickers/addSystemStore";
import { useInitializerBrowserStore } from "./pickers/initializerBrowserStore";
import { useStarBuilderStore } from "./pickers/starBuilderStore";
import { useStarPickerStore } from "./pickers/starPickerStore";
import {
  forgetShownSystemModifiers,
  useSystemModifierPickerStore,
} from "./pickers/systemModifierPickerStore";
import { useSpeciesTraitPickerStore, useTraitPickerStore } from "./leaders/traitPickerStore";
import { useUnfamiliarSaveStore } from "./file/unfamiliarSaveStore";

/** The pages' pickers: what each read and where each is open. */
export const PICKERS: readonly (() => void)[] = [
  () => useAnomalyPickerStore.getState().reset(),
  () => useCivicPickerStore.getState().reset(),
  () => useDepositPickerStore.getState().reset(),
  () => useDigSitePickerStore.getState().reset(),
  () => useEthicPickerStore.getState().reset(),
  () => useFlagPickerStore.getState().reset(),
  () => useLeaderPickerStore.getState().reset(),
  () => useModifierPickerStore.getState().reset(),
  () => useResourcePickerStore.getState().reset(),
  () => useSpeciesTraitPickerStore.getState().reset(),
  () => useSystemModifierPickerStore.getState().reset(),
  () => useTraitPickerStore.getState().reset(),
];

/**
 * What was read from the open document's bytes, store or module counter alike. Reading its file
 * again in place runs each, and leaves the view as it was. Kept apart from `resetScopes.ts`, whose
 * Prepare reset reaches `prepareStore`, which reads the file session store as it is made.
 */
export const FILE_SCOPED: readonly (() => void)[] = [
  () => useHeightPreviewStore.getState().clear(),
  () => useSceneStore.getState().clearBodies(),
  () => usePlanetMoveStore.getState().reset(),
  () => useMegastructureAddStore.getState().cancel(),
  () => useAmbientObjectAddStore.getState().cancel(),
  () => useFeZoneFitStore.getState().cancel(),
  () => useQuestionStore.getState().forgetDocument(),
  () => usePageStore.getState().clear(),
  () => useEmpirePrecursorStore.getState().clear(),
  () => useLeaderEditsStore.getState().clear(),
  () => useGeneratorStore.getState().clearPicks(),
  () => usePlanetLookStore.getState().close(),
  () => useEmpireLookStore.getState().close(),
  () => useAddSystemStore.getState().close(),
  () => useInitializerBrowserStore.getState().close(),
  () => useStarBuilderStore.getState().close(),
  () => useStarPickerStore.getState().close(),
  () => useOpCheckStore.getState().reset(),
  () => useKnownProblemsStore.getState().reset(),
  () => useUnfamiliarSaveStore.getState().reset(),
  () => useDamagedSaveStore.getState().reset(),
  forgetReclassify,
  forgetPlanetOpens,
  forgetShownSystemModifiers,
  ...PICKERS,
];
