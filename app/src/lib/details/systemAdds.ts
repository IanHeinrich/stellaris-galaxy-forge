/** What a system's page and its Add menu add to the system, by what the open document takes. */
import type { Capabilities } from "../../generated/Capabilities";
import type { KnownProblem } from "../../generated/KnownProblem";
import type { Op } from "../../generated/Op";
import { messageText } from "../i18n";

export type SystemAdd = "planet" | "belt" | "megastructure" | "ambientObject" | "modifier" | "zone";

/**
 * What a document of `capabilities` adds to a system, in the order its Add menu lists it. `paint`
 * says the scenario is written for the mod that has fallen empire zones.
 */
export function systemAdds(capabilities: Capabilities, paint: boolean): SystemAdd[] {
  const takes: Readonly<Record<SystemAdd, boolean>> = {
    planet: capabilities.add_bodies,
    belt: capabilities.geometry,
    megastructure: capabilities.add_megastructures !== "none",
    ambientObject: capabilities.ambient_objects,
    modifier: capabilities.system_modifiers,
    zone: capabilities.create_systems && paint,
  };
  return (Object.keys(takes) as SystemAdd[]).filter((add) => takes[add]);
}

/** The edits each add makes, one or another of them by what is picked. */
const OPS: Readonly<Record<SystemAdd, readonly Op["type"][]>> = {
  planet: ["AddBody"],
  belt: ["AddBelt"],
  megastructure: ["AddMegastructure", "AddHabitat", "AddRingWorld"],
  ambientObject: ["AddAmbientObject"],
  modifier: ["AddSystemModifier"],
  zone: ["SetFeZone"],
};

/**
 * Why `problems` leave nothing of `add` to do: the reason every edit it could make is turned off.
 * Null while one of them is on. A problem with some content only leaves the rest of it on.
 */
export function turnedOffReason(
  add: SystemAdd,
  capabilities: Capabilities,
  problems: readonly KnownProblem[],
): string | null {
  // A ruin in a scenario is only ever the first of the megastructure edits.
  const ops =
    add === "megastructure" && capabilities.add_megastructures === "ruins"
      ? OPS.megastructure.slice(0, 1)
      : OPS[add];
  const off = ops.map((op) =>
    problems.find((p) => p.level === "off" && p.content === null && p.ops.includes(op)),
  );
  const [first] = off;
  return first !== undefined && !off.includes(undefined) ? messageText(first.message) : null;
}
