/** Adding to a system from its page: what the document takes, why one can't be used, and the adds. */
import { BODIES_NEED_GAME_DATA } from "../../lib/addBody";
import { documentCapabilities } from "../../lib/capabilities";
import { systemAdds, turnedOffReason, type SystemAdd } from "../../lib/details/systemAdds";
import { systemModifiersOf, systemModifierTarget } from "../../lib/details/systemModifiers";
import { AMBIENT_OBJECTS_NEED_GAME_DATA } from "../../lib/megastructures/ambientObjectAdd";
import { MEGASTRUCTURES_NEED_GAME_DATA } from "../../lib/megastructures/megastructureCopy";
import { placementAt } from "../../lib/planetMove";
import { keyWords } from "../../lib/text";
import { versionNumber } from "../../lib/version";
import { useT } from "../app/languageStore";
import { useDetailsStore } from "../detailsStore";
import { addFeZone } from "../editor/feZoneEdits";
import { useKnownProblemsStore } from "../file/knownProblemsStore";
import { useFileSessionStore, usePaintLayer } from "../fileSessionStore";
import { applyGeometry } from "../galaxy/systemGeometry";
import { useGalaxyStore } from "../galaxyStore";
import { hasGameData, useGameDataStore } from "../gameDataStore";
import { useInspectorStore } from "../inspectorStore";
import { useAmbientObjectAddStore } from "../megastructures/ambientObjectAdd";
import { useMegastructureAddStore } from "../megastructures/megastructureAdd";
import { useAddBodyStore } from "./addBodyStore";
import { useMapPlacementStore } from "./mapPlacementStore";
import { useSystemModifierPickerStore } from "./systemModifierPickerStore";

/** What the open document adds to a system. */
export function useSystemAdds(): SystemAdd[] {
  const capabilities = useFileSessionStore(documentCapabilities);
  return systemAdds(capabilities, usePaintLayer());
}

/** Why `add` can't be used now, as a sentence: its edit is turned off, or it needs game data. */
export function useAddRefusal(add: SystemAdd): string | null {
  const words = useT();
  const capabilities = useFileSessionStore(documentCapabilities);
  const problems = useKnownProblemsStore((s) => s.problems);
  const loaded = useGameDataStore(hasGameData);
  const ready = useGameDataStore((s) => s.status === "ready");
  const off = turnedOffReason(add, capabilities, problems);
  if (off !== null) return off;
  switch (add) {
    case "planet":
      return loaded ? null : words(BODIES_NEED_GAME_DATA);
    case "megastructure":
      return ready ? null : words(MEGASTRUCTURES_NEED_GAME_DATA);
    case "ambientObject":
      return ready ? null : words(AMBIENT_OBJECTS_NEED_GAME_DATA);
    case "modifier":
      return loaded ? null : words("entity.modifier_picker.opener_needs_game_data");
    case "belt":
    case "zone":
      return null;
    default:
      return add satisfies never;
  }
}

/** Why nothing can be added to a system of a save from before Stellaris 4.0; null in any other document. */
export function useTooOldToAdd(): string | null {
  const words = useT();
  return useFileSessionStore((s) => {
    const { add_bodies: adds, rolled_layout: rolled } = documentCapabilities(s);
    if (adds || rolled || s.meta === null) return null;
    const { version } = s.meta;
    return words("errors.op.version_too_old", { version: versionNumber(version) ?? version });
  });
}

/** Waits for a click in `system`'s view that says how far out a new belt of `beltKind` goes. */
export function waitForBelt(system: number, beltKind: string): void {
  useMapPlacementStore.getState().wait({
    system,
    name: () =>
      useGameDataStore.getState().summary?.belt_kinds.find(({ key }) => key === beltKind)?.name ??
      keyWords(beltKind),
    belt: beltKind,
    place: (x, y) =>
      applyGeometry({ kind: "addBelt", system, beltKind, radius: placementAt(x, y).radius }),
  });
}

/** Starts `add` in `system`, as its button does. A belt's kind is picked first, for `waitForBelt`. */
export function startAdd(add: Exclude<SystemAdd, "belt">, system: number): void {
  switch (add) {
    case "planet":
      useAddBodyStore.getState().openAt(system);
      return;
    case "megastructure":
      useMegastructureAddStore.getState().open(system, null);
      return;
    case "ambientObject":
      useAmbientObjectAddStore.getState().open(system, null);
      return;
    case "modifier": {
      // The section keeps the open window on what the system has.
      useInspectorStore.getState().showSystemSection("system.modifiers");
      const modifiers = systemModifiersOf(useDetailsStore.getState().details.get(system));
      const name = useGalaxyStore.getState().systemName(system);
      void useSystemModifierPickerStore
        .getState()
        .open(systemModifierTarget(system, name, modifiers));
      return;
    }
    case "zone":
      useInspectorStore.getState().showSystemSection("system.feZone");
      void addFeZone(system);
      return;
    default:
      add satisfies never;
  }
}
