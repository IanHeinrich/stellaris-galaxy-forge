/** The English a megastructure's key reads as, and which of them are the save's bypasses. */
import type { MegastructureSummary } from "../../generated/MegastructureSummary";
import type { MegastructureVariant } from "../../generated/MegastructureVariant";
import type { MegastructureView } from "../../generated/MegastructureView";
import { msg, t, type MessageKey } from "../i18n";
import { titleCase } from "../text";

const MEGASTRUCTURE_WORDS: Record<string, string> = { lgate: "L-Gate" };
/** The states a type name can end in, and whether the structure is a ruin rather than a working one. */
const MEGASTRUCTURE_STATES: Record<string, boolean> = {
  ruined: true,
  derelict: true,
  restored: false,
  intermediate: false,
};
const MEGASTRUCTURE_STATE_KEYS: Record<string, MessageKey> = {
  ruined: "details.megastructure.state.ruined",
  derelict: "details.megastructure.state.derelict",
  restored: "details.megastructure.state.restored",
  intermediate: "details.megastructure.state.intermediate",
};
/** Suffixes that say nothing at all, stripped from the name. */
const MEGASTRUCTURE_FILLER = /^(final|base)$/;

export interface MegastructureParts {
  name: string;
  /** What the type name says: `complete`, `under construction`, `stage 3`, or a state word. */
  state: string;
  /** Whether that state is a ruin rather than a working structure. */
  warn: boolean;
}

/** A state a type name says, as a message and its arguments. */
type StateMessage = { key: MessageKey; args?: { stage: string } };

type MegastructureTypes = ReadonlyMap<string, MegastructureView>;

/** What a variant's state is called, and whether the structure is a ruin rather than a working one. */
const VARIANT_STATES: Readonly<Record<MegastructureVariant, { key: MessageKey; warn: boolean }>> = {
  ruined: { key: "details.megastructure.state.ruined", warn: true },
  permanently_ruined: { key: "details.megastructure.state.ruined", warn: true },
  destroyed: { key: "details.megastructure.state.ruined", warn: true },
  derelict: { key: "details.megastructure.state.derelict", warn: true },
  restored: { key: "details.megastructure.state.restored", warn: false },
};

/** Whether `type` is a ruin, by the state the game data gives it. */
export function isRuin(type: MegastructureView): boolean {
  return type.variant !== null && VARIANT_STATES[type.variant].warn;
}

/** How far built a row of `type` is, and whether it is a ruin. */
function typeState(type: MegastructureView): { state: StateMessage; warn: boolean } {
  if (type.variant !== null) {
    const { key, warn } = VARIANT_STATES[type.variant];
    return { state: { key }, warn };
  }
  const { progress } = type;
  switch (progress.progress) {
    case "site":
      return { state: { key: "details.megastructure.state.under_construction" }, warn: false };
    case "stage":
      return {
        state: { key: "details.megastructure.state.stage", args: { stage: `${progress.stage}` } },
        warn: false,
      };
    case "finished":
      return { state: { key: "details.megastructure.state.complete" }, warn: false };
    default:
      return progress satisfies never;
  }
}

/**
 * A megastructure's name from its key, and its state as the game data says, else as its key does:
 * `ring_world_ruined` → Ring World, ruined; `dyson_sphere_2` → Dyson Sphere, stage 2.
 */
export function megastructureParts(kind: string, types: MegastructureTypes): MegastructureParts {
  const read = readMegastructure(kind);
  const type = types.get(kind);
  const { state, warn } = type === undefined ? read : typeState(type);
  return { name: read.name, state: t(state.key, state.args), warn };
}

function readMegastructure(kind: string): { name: string; state: StateMessage; warn: boolean } {
  const words = kind.split("_").filter(Boolean);
  let state: StateMessage = { key: "details.megastructure.state.complete" };
  let warn = false;
  while (words.length > 1) {
    const last = words[words.length - 1];
    const found = suffixState(last);
    if (found === null && !MEGASTRUCTURE_FILLER.test(last)) break;
    // The outermost suffix wins: `dyson_gun_0_restored` is restored, not under construction.
    if (found !== null && state.key === "details.megastructure.state.complete") {
      state = found;
      warn = MEGASTRUCTURE_STATES[last] ?? false;
    }
    words.pop();
  }
  return { name: titleCase(words, MEGASTRUCTURE_WORDS), state, warn };
}

function suffixState(word: string): StateMessage | null {
  const named = MEGASTRUCTURE_STATE_KEYS[word];
  if (named !== undefined) return { key: named };
  if (!/^\d+$/.test(word)) return null;
  return word === "0"
    ? { key: "details.megastructure.state.under_construction" }
    : { key: "details.megastructure.state.stage", args: { stage: word } };
}

/** `ring_world_ruined` → `Ring World (ruined)`, `dyson_sphere_3` → `Dyson Sphere (stage 3)`. */
export function megastructureLabel(kind: string): string {
  const { name, state } = readMegastructure(kind);
  const plain =
    state.key === "details.megastructure.state.complete" ||
    state.key === "details.megastructure.state.under_construction";
  return plain
    ? name
    : t("details.megastructure.with_state", { name, state: msg(state.key, state.args) });
}

/** A localised name without the zero-width spaces some mods pad it with. */
export const cleanName = (name: string) => name.replace(/\u200b/g, "").trim();

/** A megastructure of `kind`, named as the game localises it, else from its key. */
export function megastructureName(kind: string, names: ReadonlyMap<string, string>): string {
  return cleanName(names.get(kind) ?? "") || megastructureLabel(kind);
}

/** What a megastructure the game places at random is called where it stands in at a typical spot. */
export function randomlyPlacedLabel(name: string): string {
  return t("details.megastructure.placed_at_random", { name });
}

/**
 * Whether a megastructure is also one of the save's bypasses, as a gateway or a hyper relay is,
 * where its icon belongs.
 */
export function isBypassMegastructure(kind: string, types: MegastructureTypes): boolean {
  const type = types.get(kind);
  return type === undefined ? /^(gateway|lgate|hyper_relay)/.test(kind) : type.bypass_type !== null;
}

/** A gateway, whose open or closed state the save keeps in the bypass list. */
export function isGatewayMegastructure(kind: string, types: MegastructureTypes): boolean {
  const type = types.get(kind);
  return type === undefined ? kind.startsWith("gateway") : type.bypass_type === "gateway";
}

export function shownMegastructures(
  megastructures: readonly MegastructureSummary[],
  types: MegastructureTypes,
): MegastructureSummary[] {
  return megastructures.filter((m) => !isBypassMegastructure(m.kind, types));
}
