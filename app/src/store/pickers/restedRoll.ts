import { latest } from "../reads";

/** How long a choice rests before it is rolled, so a held arrow rolls none on its way. */
export const REST_MS = 100;

/** What a window rolls of the choice made in it, one roll at a time. */
export interface RestedRoll {
  /** Drops the roll on its way or still to be asked for. */
  drop(): void;
  /** Rolls once the choice has rested, in place of any roll before it. */
  rest(): void;
  /** Rolls at once, in place of any roll before it. */
  now(): Promise<void>;
  /** Waits for what is asked for now, asking for it at once where it still rests. */
  land(): Promise<void>;
}

/**
 * Runs `roll` for the choice as it stands. It is handed whether it is still the roll asked for, to
 * ask after each answer, so one that a newer roll overtook changes nothing.
 */
export function restedRoll(roll: (asked: () => boolean) => Promise<void>): RestedRoll {
  const rolls = latest();
  let resting: ReturnType<typeof setTimeout> | undefined;
  /** The roll last asked for, until it has landed. */
  let rolling: { token: number; landed: Promise<void> } | null = null;

  function drop() {
    clearTimeout(resting);
    rolls.next();
  }

  function now(): Promise<void> {
    drop();
    const token = rolls.current();
    const landed = roll(() => rolls.is(token)).finally(() => {
      if (rolling?.token === token) rolling = null;
    });
    rolling = { token, landed };
    return landed;
  }

  return {
    drop,
    now,
    rest() {
      drop();
      resting = setTimeout(() => void now(), REST_MS);
    },
    async land() {
      if (rolling === null || !rolls.is(rolling.token)) void now();
      while (rolling !== null && rolls.is(rolling.token)) await rolling.landed;
    },
  };
}
