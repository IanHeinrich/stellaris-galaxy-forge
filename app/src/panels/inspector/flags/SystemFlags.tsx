import { useMemo } from "react";
import type { SystemNode } from "../../../generated/SystemNode";
import { regionIndex } from "../../../lib/empires/precursors";
import { useGalaxyStore } from "../../../store/galaxyStore";
import { useGameDataStore } from "../../../store/gameDataStore";
import { EditNote } from "../../EditField";
import { useHiddenContentLines } from "./flagLists";
import { FlagsBlock } from "./FlagsBlock";
import { PrecursorRegionsBlock } from "./PrecursorRegionsBlock";

/**
 * A save system's precursor regions, then its other flags, led by what galaxy generation hid
 * there. The region flags show only as checkboxes.
 */
export function SystemFlags({ system }: { system: SystemNode }) {
  const defs = useGameDataStore((s) => s.precursors);
  const regions = useMemo(() => regionIndex(defs), [defs]);
  const systemName = useGalaxyStore((s) => s.systemName);
  const hidden = useHiddenContentLines(system.id);
  return (
    <>
      <PrecursorRegionsBlock systems={[system]} />
      <FlagsBlock
        holder={{ kind: "system", system: system.id }}
        name={systemName(system.id)}
        flags={system.flags}
        system={system.id}
        hidden={(name) => regions.has(name)}
        notes={
          hidden.length === 0
            ? undefined
            : hidden.map((line) => <EditNote key={line}>{line}</EditNote>)
        }
      />
    </>
  );
}
