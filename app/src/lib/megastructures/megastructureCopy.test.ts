import { describe, expect, it } from "vitest";
import type { MegastructureView } from "../../generated/MegastructureView";
import { inRows, megastructureTypeView } from "../../test/builders";
import { typeChoices } from "./megastructureCopy";

const onStar = { place: "body", star_only: true } as const;

/** Types each built over the one before, the first over `first`. */
const chain = (keys: readonly string[], first: string[] = []) =>
  keys.map((key, i) =>
    megastructureTypeView(key, {
      upgrade_from: i === 0 ? first : [keys[i - 1]],
      placement: onStar,
    }),
  );

/** A swarm of three stages and a sphere of three, its last built over the finished swarm too. */
const TYPES: ReadonlyMap<string, MegastructureView> = inRows(
  new Map(
    [
      ...chain(["dyson_sphere_0", "dyson_sphere_1"]),
      megastructureTypeView("dyson_sphere_2", {
        upgrade_from: ["dyson_sphere_1", "dyson_swarm_3"],
        placement: onStar,
      }),
      ...chain(["dyson_swarm_1", "dyson_swarm_2", "dyson_swarm_3"]),
    ].map((type) => [type.key, type]),
  ),
  [
    [["build", "dyson_sphere_0", "dyson_sphere_1", "dyson_sphere_2"]],
    [["build", "dyson_swarm_1", "dyson_swarm_2", "dyson_swarm_3"]],
  ],
);

const NAMES = new Map([
  ["dyson_sphere_0", "Dyson Sphere Site"],
  ["dyson_sphere_1", "Dyson Sphere Frame"],
  ["dyson_sphere_2", "Dyson Sphere: Initial"],
  ["dyson_swarm_1", "Dyson Swarm: Constellation"],
  ["dyson_swarm_2", "Dyson Swarm: Array"],
  ["dyson_swarm_3", "Dyson Swarm"],
]);

const KINDS = [...TYPES.keys()];

describe("typeChoices", () => {
  it("lists the current megastructure's stages first, then the linked ones, each by stage", () => {
    const keys = (current: string) => typeChoices(KINDS, current, TYPES, NAMES).map((c) => c.key);
    expect(keys("dyson_swarm_3")).toEqual([
      "dyson_swarm_1",
      "dyson_swarm_2",
      "dyson_swarm_3",
      "dyson_sphere_0",
      "dyson_sphere_1",
      "dyson_sphere_2",
    ]);
    expect(keys("dyson_sphere_2").slice(0, 3)).toEqual([
      "dyson_sphere_0",
      "dyson_sphere_1",
      "dyson_sphere_2",
    ]);
  });

  it("names each stage as the Add megastructure dialog does", () => {
    const sphere = typeChoices(KINDS, "dyson_swarm_3", TYPES, NAMES).find(
      (c) => c.key === "dyson_sphere_2",
    );
    expect(sphere?.label).toMatch(/^Dyson Sphere.* — Stage 3 of 3: /);
  });
});
