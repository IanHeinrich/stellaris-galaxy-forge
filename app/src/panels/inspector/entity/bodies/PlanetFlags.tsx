import { bodyName } from "../../../../lib/details/labels";
import { useGameDataStore } from "../../../../store/gameDataStore";
import { FlagsBlock } from "../../flags/FlagsBlock";
import type { PlanetSectionProps } from "./planetSection";

/** A save body's flags, to edit; a scenario body's are its initializer's, listed further down. */
export function PlanetFlags({ read }: PlanetSectionProps) {
  const names = useGameDataStore((s) => s.names);
  const { body } = read.target;
  if (read.summary.flags === undefined) return null;
  return (
    <FlagsBlock
      holder={{ kind: "body", body: read.summary.id }}
      name={body === undefined ? null : bodyName(body, names)}
      flags={read.summary.flags}
      system={read.details.id}
    />
  );
}
