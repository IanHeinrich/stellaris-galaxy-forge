import { useAmbientObjectAddStore } from "./ambientObjectAdd";
import { useAnomalyPickerStore } from "./anomalyPickerStore";
import { useCivicPickerStore } from "./civicPickerStore";
import { useDamagedSaveStore } from "./damagedSaveStore";
import { useDepositPickerStore } from "./depositPickerStore";
import { useDigSitePickerStore } from "./digSitePickerStore";
import { forgetReclassify } from "./editorEdits";
import { useFeZoneFitStore } from "./feZoneEdits";
import { useFlagPickerStore } from "./flagPickerStore";
import { useEmpirePrecursorStore } from "./empirePrecursorStore";
import { useEthicPickerStore } from "./ethicPickerStore";
import { useGeneratorStore } from "./generatorStore";
import { useHeightPreviewStore } from "./heightPreviewStore";
import { forgetPlanetOpens } from "./inspectorStore";
import { useKnownProblemsStore } from "./knownProblemsStore";
import { useMegastructureAddStore } from "./megastructureAdd";
import { useModifierPickerStore } from "./modifierPickerStore";
import { useOpCheckStore } from "./opCheckStore";
import { useLeaderEditsStore } from "./leaderEdits";
import { useLeaderPickerStore } from "./leaderPickerStore";
import { usePageStore } from "./pages/pageStore";
import { usePlanetMoveStore } from "./planetMoveStore";
import { useResourcePickerStore } from "./resourcePickerStore";
import { useSceneStore } from "./sceneStore";
import { useSpecialPickerStore } from "./specialPickerStore";
import { useStarBuilderStore } from "./starBuilderStore";
import { useStarPickerStore } from "./starPickerStore";
import {
  forgetShownSystemModifiers,
  useSystemModifierPickerStore,
} from "./systemModifierPickerStore";
import { useSpeciesTraitPickerStore, useTraitPickerStore } from "./traitPickerStore";
import { useUnfamiliarSaveStore } from "./unfamiliarSaveStore";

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
  () => usePageStore.getState().clear(),
  () => useEmpirePrecursorStore.getState().clear(),
  () => useLeaderEditsStore.getState().clear(),
  () => useGeneratorStore.getState().clearPicks(),
  () => useSpecialPickerStore.getState().close(),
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
