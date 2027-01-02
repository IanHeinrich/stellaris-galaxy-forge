import type { ComponentType } from "react";
import { useAddBodyStore } from "../../store/pickers/addBodyStore";
import { useAddSystemStore } from "../../store/pickers/addSystemStore";
import { useAmbientObjectAddStore } from "../../store/megastructures/ambientObjectAdd";
import { useFeZoneFitStore } from "../../store/editor/feZoneEdits";
import { useFileSessionStore } from "../../store/fileSessionStore";
import { useInitializerBrowserStore } from "../../store/pickers/initializerBrowserStore";
import { useKnownProblemsStore } from "../../store/file/knownProblemsStore";
import { useLayoutStore } from "../../store/app/layoutStore";
import { useMapChromeStore } from "../../store/mapChromeStore";
import { useMegastructureAddStore } from "../../store/megastructures/megastructureAdd";
import { useBugReportStore } from "../../store/app/bugReportStore";
import { useQuestionStore } from "../../store/questionStore";
import { useScriptEditorStore } from "../../store/scriptEditorStore";
import { useSavedSystemsStore } from "../../store/pickers/savedSystemsStore";
import { useSaveSystemStore } from "../../store/pickers/saveSystemStore";
import { useEmpireLookStore } from "../../store/pickers/empireLookStore";
import { usePlanetLookStore } from "../../store/pickers/planetLookStore";
import { useStarBuilderStore } from "../../store/pickers/starBuilderStore";
import { useStarPickerStore } from "../../store/pickers/starPickerStore";
import { useLeadersStore } from "../../store/leaders/leadersStore";
import { useRelicsStore } from "../../store/empires/relicsStore";
import { useDiplomacyStore } from "../../store/pickers/diplomacyStore";
import { useTechnologiesStore } from "../../store/pickers/technologiesStore";
import { useUpdateStore } from "../../store/app/updateStore";
import { AddSystemWindow } from "../addSystem/AddSystemWindow";
import { ExportDialog } from "../file/ExportDialog";
import { NewScenarioDialog } from "../file/NewScenarioDialog";
import { OpenModeDialog } from "../file/OpenModeDialog";
import { OpenSheet } from "../file/OpenSheet";
import { OpenScenarioDialog } from "../file/OpenScenarioDialog";
import { InitializerBrowser } from "../initializers/Browser";
import { RenameSystemDialog } from "../savedSystems/RenameSystemDialog";
import { SaveSystemDialog } from "../savedSystems/SaveSystemDialog";
import { PICKER_WINDOWS } from "../inspector/entity/picker/pickerWindows";
import { StarBuilder } from "../starBuilder/StarBuilder";
import { StarPicker } from "../starPicker/StarPicker";
import { LeadersWindow } from "../leaders/LeadersWindow";
import { RelicsWindow } from "../relics/RelicsWindow";
import { useDiplomacyMapStore } from "../../store/empires/diplomacyMapStore";
import { DiplomacyGrid } from "../diplomacyMap/DiplomacyGrid";
import { DiplomacyWindow } from "../diplomacy/DiplomacyWindow";
import { HeavenDialog } from "../diplomacy/HeavenDialog";
import { useHeavenStore } from "../../store/empires/heavenStore";
import { TechnologiesWindow } from "../technologies/TechnologiesWindow";
import { AddBodyWindow } from "./add/AddBodyWindow";
import { EmpireLookWindow } from "./builders/EmpireLookWindow";
import { LookWindow } from "./builders/LookWindow";
import { AddAmbientObjectDialog } from "./AddAmbientObjectDialog";
import { AddMegastructureDialog } from "./AddMegastructureDialog";
import { AskedDialog } from "./AskedDialog";
import { ChangedOnDiskDialog } from "./ChangedOnDiskDialog";
import { ContextMenu } from "./ContextMenu";
import { CrashDialog } from "./CrashDialog";
import { EditorChooser } from "./EditorChooser";
import { FeZoneFitDialog } from "./FeZoneFitDialog";
import { KnownProblemDialog } from "./KnownProblemDialog";
import { KnownProblemsDialog } from "./KnownProblemsDialog";
import { MapTooltip } from "./MapTooltip";
import { BugReportDialog } from "./BugReportDialog";
import { SaveAnywayDialog } from "./SaveAnywayDialog";
import { SaveIssuesDialog } from "./SaveIssuesDialog";
import { UpdateDialog } from "./UpdateDialog";

/** What opens over the window, with what it takes to close it when drawing it fails. */
export interface Overlay {
  Shown: ComponentType;
  /** What the overlay is open for; a new value has one that failed drawn again. */
  useOpen: () => unknown;
  /** Closes it as Cancel does, so whatever waits on its answer goes on. */
  close: () => void;
  /** A failure is only logged: the overlay tells of failures itself, or opens without being asked. */
  quiet?: true;
}

const file = () => useFileSessionStore.getState();
const layout = () => useLayoutStore.getState();
const report = () => useBugReportStore.getState();

/** Every dialog, menu and tooltip over the map, each above the ones before it. */
export const OVERLAYS: readonly Overlay[] = [
  {
    Shown: ContextMenu,
    useOpen: () => useMapChromeStore((s) => s.contextMenu),
    close: () => useMapChromeStore.getState().closeContextMenu(),
  },
  {
    Shown: MapTooltip,
    useOpen: () => useMapChromeStore((s) => s.tooltip),
    close: () => useMapChromeStore.getState().hideTooltip(),
    quiet: true,
  },
  {
    Shown: OpenSheet,
    useOpen: () => useLayoutStore((s) => s.openDialog),
    close: () => layout().hideOpenDialog(),
  },
  {
    Shown: NewScenarioDialog,
    useOpen: () => useLayoutStore((s) => s.scenarioDialog),
    close: () => layout().hideScenarioDialog(),
  },
  {
    Shown: FeZoneFitDialog,
    useOpen: () => useFeZoneFitStore((s) => s.prompt),
    close: () => useFeZoneFitStore.getState().cancel(),
  },
  {
    Shown: AddMegastructureDialog,
    useOpen: () => useMegastructureAddStore((s) => s.prompt),
    close: () => useMegastructureAddStore.getState().cancel(),
  },
  {
    Shown: AddAmbientObjectDialog,
    useOpen: () => useAmbientObjectAddStore((s) => s.prompt),
    close: () => useAmbientObjectAddStore.getState().cancel(),
  },
  {
    Shown: SaveIssuesDialog,
    useOpen: () => useFileSessionStore((s) => s.saveIssuesPrompt),
    close: () => file().answerSaveIssues("cancel"),
  },
  {
    Shown: ChangedOnDiskDialog,
    useOpen: () => useFileSessionStore((s) => s.changedOnDiskPrompt),
    close: () => file().answerChangedOnDisk("cancel"),
  },
  {
    Shown: SaveAnywayDialog,
    useOpen: () => useFileSessionStore((s) => s.saveAnywayPrompt),
    close: () => file().answerSaveAnyway(false),
  },
  {
    Shown: KnownProblemDialog,
    useOpen: () => useKnownProblemsStore((s) => s.told),
    close: () => useKnownProblemsStore.getState().closeTold(),
  },
  {
    Shown: KnownProblemsDialog,
    useOpen: () => useKnownProblemsStore((s) => s.listOpen),
    close: () => useKnownProblemsStore.getState().closeList(),
  },
  {
    Shown: OpenModeDialog,
    useOpen: () => useFileSessionStore((s) => s.pendingOpen),
    close: () => void file().chooseOpenMode(null),
  },
  {
    Shown: OpenScenarioDialog,
    useOpen: () => useFileSessionStore((s) => s.scenarioPrompt),
    close: () => file().answerScenarioPrompt(null),
  },
  {
    Shown: UpdateDialog,
    useOpen: () => useUpdateStore((s) => s.dialog),
    close: () => useUpdateStore.getState().dismissDialog(),
  },
  {
    Shown: ExportDialog,
    useOpen: () => useFileSessionStore((s) => s.pendingExport),
    close: () => void file().confirmExport(null),
  },
  {
    Shown: InitializerBrowser,
    useOpen: () => useInitializerBrowserStore((s) => s.open),
    close: () => useInitializerBrowserStore.getState().close(),
  },
  {
    Shown: LookWindow,
    useOpen: () => usePlanetLookStore((s) => s.planet),
    close: () => usePlanetLookStore.getState().close(),
  },
  {
    Shown: AddBodyWindow,
    useOpen: () => useAddBodyStore((s) => s.system),
    close: () => useAddBodyStore.getState().close(),
  },
  {
    Shown: EmpireLookWindow,
    useOpen: () => useEmpireLookStore((s) => s.country),
    close: () => useEmpireLookStore.getState().close(),
  },
  {
    Shown: TechnologiesWindow,
    useOpen: () => useTechnologiesStore((s) => s.country),
    close: () => useTechnologiesStore.getState().close(),
  },
  {
    Shown: RelicsWindow,
    useOpen: () => useRelicsStore((s) => s.country),
    close: () => useRelicsStore.getState().close(),
  },
  {
    Shown: LeadersWindow,
    useOpen: () => useLeadersStore((s) => s.country),
    close: () => useLeadersStore.getState().close(),
  },
  {
    Shown: DiplomacyGrid,
    useOpen: () => useDiplomacyMapStore((s) => s.grid),
    close: () => useDiplomacyMapStore.getState().closeGrid(),
  },
  {
    Shown: HeavenDialog,
    useOpen: () => useHeavenStore((s) => s.shown),
    close: () => useHeavenStore.getState().close(),
  },
  {
    Shown: DiplomacyWindow,
    useOpen: () => useDiplomacyStore((s) => s.country),
    close: () => useDiplomacyStore.getState().close(),
  },
  {
    Shown: AddSystemWindow,
    useOpen: () => useAddSystemStore((s) => s.point),
    close: () => useAddSystemStore.getState().close(),
  },
  {
    Shown: RenameSystemDialog,
    useOpen: () => useSavedSystemsStore((s) => s.renaming),
    close: () => useSavedSystemsStore.getState().cancelRename(),
  },
  {
    Shown: SaveSystemDialog,
    useOpen: () => useSaveSystemStore((s) => s.system),
    close: () => useSaveSystemStore.getState().cancel(),
  },
  {
    Shown: StarBuilder,
    useOpen: () => useStarBuilderStore((s) => s.point),
    close: () => useStarBuilderStore.getState().close(),
  },
  {
    Shown: StarPicker,
    useOpen: () => useStarPickerStore((s) => s.picking),
    close: () => useStarPickerStore.getState().close(),
  },
  ...PICKER_WINDOWS,
  {
    Shown: EditorChooser,
    useOpen: () => useScriptEditorStore((s) => s.chooser),
    close: () => useScriptEditorStore.getState().cancel(),
  },
  {
    Shown: CrashDialog,
    useOpen: () => useBugReportStore((s) => s.crash),
    close: () => report().closeCrash(),
    quiet: true,
  },
  {
    Shown: BugReportDialog,
    useOpen: () => useBugReportStore((s) => s.open),
    close: () => report().closeReport(),
    quiet: true,
  },
  {
    Shown: AskedDialog,
    useOpen: () => useQuestionStore((s) => s.asked),
    close: () => useQuestionStore.getState().answer(null),
  },
];

/** Closes `overlay`, which failed, so it can't block the app, and tells the player unless it is quiet. */
export function closeFailed({ close, quiet }: Overlay): void {
  close();
  if (quiet !== true) void report().noteCrash();
}
