import { FlagsBlock } from "../../flags/FlagsBlock";
import type { PlanetSectionProps } from "./planetSection";

/** A save body's flags, to edit; a scenario body's are its initializer's, listed further down. */
export function PlanetFlags({ read }: PlanetSectionProps) {
  if (read.summary.flags === undefined) return null;
  return (
    <FlagsBlock
      holder={{ kind: "body", body: read.summary.id }}
      flags={read.summary.flags}
      system={read.details.id}
    />
  );
}
