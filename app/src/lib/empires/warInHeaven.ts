import type { FallenPower } from "../../generated/FallenPower";
import type { WarInHeaven } from "../../generated/WarInHeaven";

/** The one that is awake, which is then the first. */
export const awakeOne = ({ fallen }: WarInHeaven): FallenPower | undefined =>
  fallen.find((power) => power.awake);

/** Those that can wake first. */
export function firsts(save: WarInHeaven): FallenPower[] {
  const awake = awakeOne(save);
  return save.fallen.filter(
    (power) => power.unfit === null && (awake === undefined || power === awake),
  );
}

/** Those that can be the rival of `first`. A machine empire can only wake first. */
export const rivals = ({ fallen }: WarInHeaven, first: number): FallenPower[] =>
  fallen.filter(
    (power) =>
      power.unfit === null && !power.awake && power.kind !== "machine" && power.country !== first,
  );

/** Each empire that can wake first with somebody left to be its rival. */
export const starters = (save: WarInHeaven): FallenPower[] =>
  firsts(save).filter(({ country }) => rivals(save, country).length > 0);

/** What a War in Heaven asks of a save, each with whether the save has it. */
export interface Condition {
  key: "dlc" | "new" | "two" | "peace" | "power" | "rival";
  met: boolean;
}

export function conditions(save: WarInHeaven): Condition[] {
  // Those the strongest hive takes in are no empires of their own here.
  const whole = save.fallen.filter((power) => power.unfit !== "absorbed_hive");
  const without = (reason: FallenPower["unfit"]) =>
    whole.filter((power) => power.unfit !== reason).length >= 2;
  const two = whole.length >= 2;
  const found: Condition[] = [
    { key: "dlc", met: save.dlc },
    { key: "new", met: save.stage === "none" },
    { key: "two", met: two },
  ];
  if (!two) return found;
  const peace = without("at_war");
  const power = without("too_weak");
  found.push({ key: "peace", met: peace }, { key: "power", met: power });
  if (peace && power) found.push({ key: "rival", met: starters(save).length > 0 });
  return found;
}

/** Whether the save can be given one. */
export const canStart = (save: WarInHeaven): boolean =>
  save.dlc && save.stage === "none" && starters(save).length > 0;
