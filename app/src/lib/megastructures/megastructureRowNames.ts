import type { MegastructureVariant } from "../../generated/MegastructureVariant";
import { t, type MessageKey } from "../i18n";
import { capitalised } from "../text";
import { stemWords, type Row } from "./megastructureRows";

/**
 * What a variant's state is called, alone and after what tells its row apart: `Ruined` and
 * `A-class star, ruined`.
 */
const VARIANT_STATES: Readonly<
  Record<MegastructureVariant, { alone: MessageKey; tagged: MessageKey }>
> = {
  ruined: {
    alone: "megastructures.variant.ruined",
    tagged: "megastructures.variant_tagged.ruined",
  },
  permanently_ruined: {
    alone: "megastructures.variant.permanently_ruined",
    tagged: "megastructures.variant_tagged.permanently_ruined",
  },
  restored: {
    alone: "megastructures.variant.restored",
    tagged: "megastructures.variant_tagged.restored",
  },
  destroyed: {
    alone: "megastructures.variant.destroyed",
    tagged: "megastructures.variant_tagged.destroyed",
  },
  derelict: {
    alone: "megastructures.variant.derelict",
    tagged: "megastructures.variant_tagged.derelict",
  },
};

/** A name and what tells it apart, as `Dyson Sphere (Ruined)`. */
export function qualified(name: string, detail: string): string {
  return t("megastructures.qualified", { name, detail });
}

/** `slingshot` → `Slingshot`; `Standard` for no words. */
function keyWords(words: readonly string[]): string {
  return words.length === 0 ? t("megastructures.standard") : capitalised(words.join(" "));
}

/** `words` past the ones it shares, from the start, with `other`. */
function pastShared(words: readonly string[], other: readonly string[]): string[] {
  let shared = 0;
  while (shared < words.length && words[shared] === other[shared]) shared++;
  return words.slice(shared);
}

export const plainWords = (text: string) =>
  text
    .toLowerCase()
    .split(/\s+/)
    .map((word) => word.replace(/^[^\p{L}\p{N}]+|[^\p{L}\p{N}]+$/gu, ""))
    .filter((word) => word !== "");

/**
 * `name` without the megastructure's name `family`, when it holds all of its words or two of
 * them in a row: `Dyson Sphere Site` → `Site`, `Art Installation: Nascency` → `Nascency`.
 */
export function shortName(name: string, family: string): string {
  const own = name.split(/\s+/).filter((word) => word !== "");
  const theirs = plainWords(family);
  const holds = own.map((word) => theirs.includes(plainWords(word)[0] ?? ""));
  const run = holds.some((held, i) => held && holds[i + 1]);
  const all = theirs.every((word) => own.some((w) => plainWords(w)[0] === word));
  if (!run && !all) return name;
  const left = own
    .filter((_, i) => !holds[i])
    .join(" ")
    .replace(/^[\s:,–-]+|[\s:,–-]+$/g, "");
  return left === "" ? "" : left.charAt(0).toUpperCase() + left.slice(1);
}

/** The state a type is in, by its key; null for a working type. */
export type VariantOf = (key: string) => MegastructureVariant | null;

/** `words` without those of `variant` they end in, unless they have no others: `ness ruined` → ness. */
function withoutState(
  words: readonly string[],
  variant: MegastructureVariant | null,
): readonly string[] {
  const state = variant?.split("_") ?? [];
  const kept = words.slice(0, words.length - state.length);
  const ends = state.every((word, i) => words[kept.length + i] === word);
  return kept.length > 0 && ends ? kept : words;
}

/** A variant's state as the player says it: `Permanently ruined`. */
export function variantWords(variant: MegastructureVariant | null): string {
  return variant === null ? keyWords([]) : t(VARIANT_STATES[variant].alone);
}

/** `tag` with a variant's state after it: `A-class star, restored`. */
function taggedState(tag: string, variant: MegastructureVariant | null): string {
  return variant === null ? tag : t(VARIANT_STATES[variant].tagged, { tag });
}

/**
 * Labels `rows`, the rows of one megastructure named `family`, each told apart from the others:
 * by the localised name of its finished stage, else by the words of its keys that differ.
 */
export function labelRows(
  rows: Row[],
  family: string,
  nameOf: (key: string) => string,
  named: (key: string) => boolean,
  variantOf: VariantOf,
): void {
  if (rows.length < 2) return;
  const [main] = rows;
  const variants = rows.filter((row) => row.kind === "variant");
  const firsts = [main, ...variants].map((row) => stemWords(row.keys[0]));
  const shared = firsts[0].filter((word, i) => firsts.every((w) => w[i] === word)).length;
  const mainWords = stemWords(main.keys[0]);
  const leafName = (row: Row) => {
    const leaf = row.keys[row.keys.length - 1];
    return named(leaf) ? nameOf(leaf) : null;
  };
  const namesake = rows.find((row) => row !== main && leafName(row) === family);
  const mainOwn =
    namesake === undefined
      ? []
      : withoutState(pastShared(mainWords, stemWords(namesake.keys[0])), variantOf(main.keys[0]));
  main.label = mainOwn.length > 0 ? keyWords(mainOwn) : family;
  const leafNames = variants.map(leafName);
  for (const row of variants) {
    const keyed = withoutState(
      pastShared(stemWords(row.keys[0]), mainWords),
      variantOf(row.keys[0]),
    );
    const name = leafName(row);
    const unique = name !== null && leafNames.filter((n) => n === name).length === 1;
    if (unique && name !== family) row.label = name;
    else if (stemWords(row.keys[0]).length > shared) row.label = keyWords(keyed);
    else row.label = nameOf(row.keys[0]);
  }
  const ruins = rows.filter((row) => row.kind === "ruins");
  for (const row of ruins) row.label = variantWords(variantOf(row.keys[0]));
  const byLabel = new Map<string, Row[]>();
  for (const row of ruins) byLabel.set(row.label!, [...(byLabel.get(row.label!) ?? []), row]);
  for (const same of byLabel.values()) {
    if (same.length < 2) continue;
    const words = same.map((row) => stemWords(row.keys[0]));
    const common = words[0].filter((word) => words.every((w) => w.includes(word)));
    for (const row of same) {
      const part = stemWords(row.keys[0]).filter((word) => !common.includes(word));
      if (part.length === 0) continue;
      row.part = keyWords(part);
      row.label = qualified(row.label!, row.part);
    }
  }
  const seen = new Map<string, number>();
  for (const row of rows) {
    const label = row.label!;
    const count = (seen.get(label) ?? 0) + 1;
    seen.set(label, count);
    if (count > 1) row.label = qualified(label, String(count));
  }
}

/**
 * Each stage's title, unique in its megastructure: its name, then what tells it apart. A ruin
 * whose name no working stage has says its state already, so its title adds only its tag.
 */
export function stageTitles(
  rows: readonly Row[],
  family: string,
  nameOf: (key: string) => string,
  variantOf: VariantOf,
): Map<string, string> {
  const titles = new Map<string, string>();
  const working = new Set(
    rows.filter((row) => row.kind !== "ruins").flatMap((row) => row.keys.map(nameOf)),
  );
  const byName = new Map<string, { key: string; row: Row; index: number }[]>();
  for (const row of rows) {
    row.keys.forEach((key, index) => {
      const name = nameOf(key);
      titles.set(key, name);
      const same = byName.get(name);
      if (same) same.push({ key, row, index });
      else byName.set(name, [{ key, row, index }]);
    });
  }
  const told = rows[0].label !== null && rows[0].label !== family;
  for (const [name, same] of byName) {
    if (same.length < 2) continue;
    const keeper =
      same.find((s) => s.row === rows[0] && !told) ??
      (same.every((s) => s.row.kind === "variant")
        ? null
        : [...same].sort((a, b) => a.key.split("_").length - b.key.split("_").length)[0]);
    const words = same.map((s) => s.key.split("_"));
    const common = words[0].filter((word) => words.every((w) => w.includes(word)));
    const stated = !working.has(name);
    for (const s of same) {
      if (s === keeper) continue;
      const own = s.key.split("_").filter((word) => !common.includes(word));
      const tag = s.row.part;
      let part: string;
      if (s.row === keeper?.row) {
        part = own.every((word) => /^\d+$/.test(word))
          ? t("megastructures.stage_number", { n: s.index + 1 })
          : keyWords(own);
      } else if (s.row.kind === "variant" && s.row.label !== null && s.row.label !== name) {
        part = s.row.label;
      } else if (s.row.kind === "ruins") {
        const variant = variantOf(s.key);
        part = tag === undefined ? variantWords(variant) : stated ? tag : taggedState(tag, variant);
      } else {
        part = keyWords(own);
      }
      titles.set(s.key, qualified(name, part));
    }
  }
  const taken = new Map<string, number>();
  for (const [key, title] of titles) {
    const count = (taken.get(title) ?? 0) + 1;
    taken.set(title, count);
    if (count > 1) titles.set(key, qualified(title, key));
  }
  return titles;
}

/**
 * `4 stages · by star class`, `4 stages · 2 variants · ruins`. By star class when the main
 * chain's completion swaps by the star's class.
 */
export function summaryOf(rows: readonly Row[], swapsByClass: boolean): string {
  const stages = rows[0].keys.length;
  const parts = [t("counts.stage", { n: stages })];
  if (swapsByClass) parts.push(t("megastructures.summary_by_star_class"));
  const variants = rows.filter((row) => row.kind === "variant").length;
  if (variants > 0) parts.push(t("megastructures.summary_variants", { n: variants }));
  if (rows.some((row) => row.kind === "ruins")) parts.push(t("megastructures.summary_ruins"));
  return parts.join(" · ");
}
