import type { StarChoice, StarClassOdds } from "./stars";

/** A star class a shape's Stars field offers. */
export interface ListedStar extends StarClassOdds {
  /** One of the base game's single stars, as `StarClassView.regular` marks them. */
  regular: boolean;
}

/** The classes `choice` names: its one class, or its ticked ones. */
export function chosenStars(choice: StarChoice): readonly string[] {
  switch (choice.kind) {
    case "random":
      return [];
    case "one":
      return [choice.class];
    case "mix":
      return choice.classes;
  }
}

/** The classes of a mix among `classes` that are not regular, which the tool panel only counts. */
export function otherTicked(classes: readonly ListedStar[], ticked: readonly string[]): number {
  return classes.filter((c) => !c.regular && ticked.includes(c.key)).length;
}

/** The mix that takes over from `choice`: its one class, else the regular classes Random rolls. */
export function firstMix(classes: readonly ListedStar[], choice: StarChoice): StarChoice {
  if (choice.kind === "mix") return choice;
  if (choice.kind === "one" && classes.some((c) => c.key === choice.class)) {
    return { kind: "mix", classes: [choice.class] };
  }
  const rolled = classes.filter((c) => c.regular && c.randomOdds > 0).map((c) => c.key);
  return { kind: "mix", classes: rolled };
}

/** `ticked` with `keys` ticked or unticked, the rest as they were. */
export function withTicks(
  ticked: readonly string[],
  keys: readonly string[],
  on: boolean,
): StarChoice {
  const changed = new Set(keys);
  const kept = ticked.filter((key) => !changed.has(key));
  return { kind: "mix", classes: on ? [...kept, ...keys] : kept };
}
