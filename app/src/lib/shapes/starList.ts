import type { StarChoice, StarClassOdds } from "./stars";

/** A star class a shape's Stars field offers. */
export interface ListedStar extends StarClassOdds {
  /** A single star the base game has, whatever mods are on. */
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

/** The classes the tool panel lists: the regular ones, then any other `choice` names. */
export function shortStarList<S extends ListedStar>(
  classes: readonly S[],
  choice: StarChoice,
): S[] {
  const chosen = new Set(chosenStars(choice));
  const others = classes.filter((c) => !c.regular && chosen.has(c.key));
  return [...classes.filter((c) => c.regular), ...others];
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
