import type { EntityKind } from "../generated/EntityKind";
import type { NameTemplate } from "../generated/NameTemplate";
import { hasGameData, useGameDataStore, type GameDataState } from "../store/gameDataStore";
import { ENTITY_MESSAGES } from "./entityMessages";
import { t } from "./i18n";

/** A name table: localisation keys to the text the game shows for them. */
export type Names = ReadonlyMap<string, string>;

/** Display form of a localisation key when no localised text is available. */
export function stripped(key: string): string {
  return key
    .replace(/^(NAME_|STAR_NAME_|SPEC_)/, "")
    .replace(/_/g, " ")
    .trim();
}

/** A key made readable for when no localised text is available: stripped, then capitalised. */
export function readableKey(key: string): string {
  const plain = stripped(key);
  return plain.charAt(0).toUpperCase() + plain.slice(1);
}

/** Localised text for `key` in `names`, else its stripped form. */
export function displayNameIn(names: Names, key: string): string {
  return names.get(key) ?? stripped(key);
}

/** A system's or nebula's name in `names`: literal names are shown as written, keys are localised. */
export function nodeNameIn(names: Names, name: NameTemplate): string {
  return name.literal ? name.key : displayNameIn(names, name.key);
}

/** A nebula's name in `names`, or its place in the file when there is no nebula there. */
export function nebulaNameIn(
  names: Names,
  nebula: { name: NameTemplate } | undefined,
  index: number,
): string {
  return nebula
    ? nodeNameIn(names, nebula.name)
    : t("edits.names.nebula", { index: String(index) });
}

/** `Sol — Alpha Centauri`: a lane by the names of its two ends. */
export function laneLabel(a: string, b: string): string {
  return `${a} — ${b}`;
}

/** A token the game would only ever show through localisation, never verbatim. */
const KEY_TOKEN = /^(NAME_|STAR_NAME_|SPEC_)|_/;

/**
 * Localises each whitespace-separated token of a templated name (`SPEC_Cyggan Protectors`,
 * `EMPIRE_DESIGN_humans1`) against `names`: every token is a candidate key, only key-shaped
 * ones are stripped.
 */
export function displayNameExprIn(names: Names, text: string): string {
  return text
    .split(/(\s+)/)
    .map((token) => names.get(token) ?? (KEY_TOKEN.test(token) ? stripped(token) : token))
    .join("");
}

interface Named {
  name: NameTemplate;
  name_key: string;
}

/** The game data names are read from. */
export type NameData = Pick<
  GameDataState,
  "status" | "summary" | "names" | "problems" | "requestName"
>;

/** Whether the read of the text of the template `key` failed, with none from before it. */
function unreadIn({ names, problems }: NameData, key: string): boolean {
  return !names.has(key) && problems.get("names")?.keys.has(key) === true;
}

/**
 * A templated name as `data` has it, asking for its text when it is not there yet; meanwhile, and
 * without game data, the save's stand-in localised token-wise. A stand-in that is only a format's
 * key, `PLANET_NAME_FORMAT`, is no name, so it is empty while the text is on its way, and
 * `otherwise` once it couldn't be read.
 */
export function templateNameIn(data: NameData, named: Named, otherwise = ""): string {
  const { names } = data;
  if (hasGameData(data)) {
    const key = templateKey(named.name);
    const text = names.get(key);
    if (text !== undefined) return text;
    data.requestName(named.name);
    if (named.name.variables.length > 0 && named.name_key === named.name.key) {
      return unreadIn(data, key) ? otherwise : "";
    }
  }
  return displayNameExprIn(names, named.name_key);
}

/** Localised text for `key` when game data is loaded, else its stripped form. */
export function displayName(key: string): string {
  return displayNameIn(useGameDataStore.getState().names, key);
}

/** A system's or nebula's name: literal names are shown as written, keys are localised. */
export function nodeName(name: NameTemplate): string {
  return nodeNameIn(useGameDataStore.getState().names, name);
}

/** Localises each whitespace-separated token of a templated name against the loaded game data. */
export function displayNameExpr(text: string): string {
  return displayNameExprIn(useGameDataStore.getState().names, text);
}

/**
 * A template's place in the name cache: its shape, with the braces no localisation
 * key has, so a template and a plain key never share an entry.
 */
export function templateKey(t: NameTemplate): string {
  const variables = t.variables.map((v) => `${v.name}=${templateKey(v.value)}`).join(",");
  return `${t.literal ? "!" : ""}${t.key}{${variables}}`;
}

/** The text the backend made of `t`: its name with game data, else the save's stand-in. */
function resolved(t: NameTemplate): string | undefined {
  const state = useGameDataStore.getState();
  const text = state.names.get(templateKey(t));
  if (text === undefined) state.requestName(t);
  return text;
}

/**
 * A templated name the save gives no stand-in of its own, the search hit's owner: the
 * backend's text, localised token-wise while that text is still a stand-in. Empty until
 * the backend answers.
 */
export function displayTemplate(t: NameTemplate): string {
  const text = resolved(t);
  if (text === undefined) return "";
  return hasGameData(useGameDataStore.getState()) ? text : displayNameExpr(text);
}

/** What comes before the name in a name list's key: the list, then that it names a character. */
const CHARACTER_KEY = /^[A-Z]+\d*_CH[AR]_/;
/** A word only a key has, such as `PRESCRIPTED`. */
const KEY_WORD = /^[A-Z][A-Z0-9]+$/;

/** The words of a leader's `name` that read as one without game data; empty when none do. */
function leaderStandIn(name: NameTemplate): string {
  if (name.literal) return name.key;
  if (name.variables.length === 0) {
    const words = stripped(name.key.replace(CHARACTER_KEY, ""));
    return words.split(" ").some((word) => KEY_WORD.test(word)) ? "" : words;
  }
  return name.variables
    .map((variable) => leaderStandIn(variable.value))
    .filter((part) => part !== "")
    .join(" ");
}

/** A leader's name: the backend's text with game data, else what their name list's keys say. */
export function leaderName({ id, name }: { id: number; name: NameTemplate }): string {
  const text = hasGameData(useGameDataStore.getState()) ? resolved(name) : undefined;
  return text || leaderStandIn(name) || t("entity.leader.unnamed", { id: String(id) });
}

/** A species' name, or its id where the save gives it none or it couldn't be read. */
export function speciesName({ id, name }: { id: number; name: NameTemplate }): string {
  const unnamed = t("entity.colony.species_fallback", { id: String(id) });
  return name.key === "" ? unnamed : templateName({ name, name_key: name.key }, unnamed);
}

/** The names that more than one species of `list` has, whose ids tell them apart. */
export function sharedNames(
  list: readonly { id: number; name: NameTemplate }[],
): ReadonlySet<string> {
  const names = list.map(speciesName);
  return new Set(names.filter((name, i) => name !== "" && names.indexOf(name) !== i));
}

/** The game's sequential name: `fmt` is the key of the number format, and localisation has it. */
const SEQUENTIAL_KEY = "%SEQ%";

/**
 * Every key to localise before showing the name, depth-first: each non-literal key and
 * each variable name, since a variable name is a localisation key of its own.
 */
export function templateKeys(t: NameTemplate): string[] {
  const keys: string[] = [];
  const walk = (node: NameTemplate): void => {
    if (node.key === SEQUENTIAL_KEY) {
      const fmt = node.variables.find((v) => v.name === "fmt")?.value.key;
      if (fmt) keys.push(fmt);
      return;
    }
    if (!node.literal) keys.push(node.key);
    for (const v of node.variables) {
      keys.push(v.name);
      walk(v.value);
    }
  };
  walk(t);
  return keys;
}

/** Whether the backend has still to say what `name` reads, and hasn't failed to. */
export function isAwaited(name: NameTemplate): boolean {
  const state = useGameDataStore.getState();
  const key = templateKey(name);
  return hasGameData(state) && name.key !== "" && !state.names.has(key) && !unreadIn(state, key);
}

/**
 * A templated name resolved with game data, else the save's stand-in localised token-wise;
 * `otherwise` where that is no name and the game data's couldn't be read.
 */
export function templateName(named: Named, otherwise?: string): string {
  return templateNameIn(useGameDataStore.getState(), named, otherwise);
}

/** What the page and the lists call `entity`, of `kind`: its name, or its kind and id once that couldn't be read. */
export function entityName(kind: EntityKind, entity: Named & { id: number }): string {
  return templateName(entity, kindAndId(kind, entity.id));
}

/** `fleet #12`: an entity whose name can't be told. */
export function kindAndId(kind: EntityKind, id: number): string {
  return t(ENTITY_MESSAGES.hash[kind], { id: String(id) });
}
