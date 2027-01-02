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

  it("numbers a stage without a name of its own once, by its place", () => {
    const named = new Map([...NAMES].filter(([key]) => key !== "dyson_sphere_1"));
    const labels = (names: ReadonlyMap<string, string>) =>
      typeChoices(KINDS, "dyson_sphere_2", TYPES, names).map((choice) => choice.label);
    expect(labels(new Map())).toEqual([
      "Dyson Sphere — Stage 1 of 3",
      "Dyson Sphere — Stage 2 of 3",
      "Dyson Sphere — Stage 3 of 3: Finished",
      "Dyson Swarm — Stage 1 of 3",
      "Dyson Swarm — Stage 2 of 3",
      "Dyson Swarm — Stage 3 of 3: Finished",
    ]);
    expect(labels(named).slice(0, 2)).toEqual([
      "Dyson Sphere: Initial — Stage 1 of 3: Site",
      "Dyson Sphere: Initial — Stage 2 of 3",
    ]);
  });

  it("heads each megastructure's stages with its name, told by their place alone", () => {
    const rows = typeChoices(KINDS, "dyson_swarm_3", TYPES, NAMES).map((c) => [c.group, c.line]);
    expect(rows).toEqual([
      ["Dyson Swarm", "Stage 1 of 3: Constellation"],
      ["Dyson Swarm", "Stage 2 of 3: Array"],
      ["Dyson Swarm", "Stage 3 of 3: Finished"],
      ["Dyson Sphere: Initial", "Stage 1 of 3: Site"],
      ["Dyson Sphere: Initial", "Stage 2 of 3: Frame"],
      ["Dyson Sphere: Initial", "Stage 3 of 3: Finished"],
    ]);
  });

  it("lists a type the Add window leaves out last, under a heading only where the others have one", () => {
    const names = new Map([...NAMES, ["dyson_sphere_disco", "Dyson Sphere: Disco"]]);
    const last = (kinds: string[]) => {
      const choices = typeChoices(kinds, kinds[0], TYPES, names);
      return { ...choices[choices.length - 1], groups: new Set(choices.map((c) => c.group)).size };
    };
    const disco = {
      key: "dyson_sphere_disco",
      label: "Dyson Sphere: Disco",
      line: "Dyson Sphere: Disco",
    };
    expect(last([...KINDS, "dyson_sphere_disco"])).toEqual({ ...disco, group: "Other", groups: 3 });
    const swarm = KINDS.filter((key) => key.startsWith("dyson_swarm"));
    expect(last([...swarm, "dyson_sphere_disco"])).toEqual({
      ...disco,
      group: undefined,
      groups: 1,
    });
  });
});
