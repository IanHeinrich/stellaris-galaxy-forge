import type { MegastructureFit } from "../../generated/MegastructureFit";
import type { MegastructurePlace } from "../../generated/MegastructurePlace";
import { refusalSentence } from "./megastructureCopy";

/** The fits the shell answered for a spot, by the type offered. */
export type MegastructureFits = ReadonlyMap<string, MegastructureFit>;

/** The fits of `answer`, by the type offered. */
export function fitsByKind(answer: readonly MegastructureFit[]): MegastructureFits {
  return new Map(answer.map((fit) => [fit.kind, fit]));
}

/** The fit of `kind`, the type a stage writes, at the spot `fits` were read for. */
export function fitOf(fits: MegastructureFits | null, kind: string): MegastructureFit | undefined {
  return fits === null ? undefined : [...fits.values()].find((fit) => fit.variant === kind);
}

/** Where a row of `kind`, the type a stage writes, stands at the spot `fits` were read for. */
export function placeOf(fits: MegastructureFits, kind: string): MegastructurePlace | null {
  return fitOf(fits, kind)?.place ?? null;
}

/** Whether the habitat `kind`, the type a stage writes, makes at the spot comes with its orbital. */
export function orbitalComes(fits: MegastructureFits | null, kind: string): boolean {
  return fitOf(fits, kind)?.with_orbital === true;
}

/** What the list needs of each type it offers: the type its stage writes, and why it is refused. */
export type Offered = ReadonlyMap<string, Pick<MegastructureFit, "variant" | "refusal">>;

/** Why the save would refuse `kind` at the spot, as a sentence; null when it goes. */
export function refusalOf(fits: Offered, kind: string): string | null {
  const refusal = fits.get(kind)?.refusal ?? null;
  return refusal === null ? null : refusalSentence(refusal);
}
