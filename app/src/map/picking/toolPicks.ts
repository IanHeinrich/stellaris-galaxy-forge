import type { Tool } from "../../lib/tools";

/**
 * What each tool reads under the pointer: Select everything the map shows, the Shape tool the
 * pending shape, the Territory tool the system, and a brush nothing, since it reads only where the
 * pointer is.
 */
type Picks = "map" | "shape" | "system" | "nothing";

export const PICKS: Record<Tool, Picks> = {
  select: "map",
  paint: "nothing",
  erase: "nothing",
  connect: "nothing",
  cut: "nothing",
  height: "nothing",
  spread: "nothing",
  flag: "nothing",
  shape: "shape",
  territory: "system",
};
