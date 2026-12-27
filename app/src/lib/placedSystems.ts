import type { PlacedSystem } from "../generated/PlacedSystem";
import type { NewSystems } from "./specialPicks";

/** `systems`, as they would stand once added, as places and the lanes between them. */
export function placesOf(systems: readonly PlacedSystem[]): NewSystems {
  const index = new Map(systems.map(({ node }, i) => [node.id, i]));
  return {
    places: systems.map(({ node: { x, y, star_class } }) => ({ x, y, star_class, refused: null })),
    lanes: systems.flatMap(({ node }, i) =>
      node.lanes.flatMap(({ to }): [number, number][] => {
        const other = index.get(to);
        return other === undefined || other < i ? [] : [[i, other]];
      }),
    ),
  };
}
