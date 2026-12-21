import type { HeaderField } from "../../../generated/HeaderField";
import type { Op } from "../../../generated/Op";
import type { MessageKey } from "../../../lib/i18n";

/** Why a repeated key carries no controls of its own, shown on hover. */
export const DUPLICATE_KEY_TITLE: MessageKey = "galaxy.header.duplicate_key_title";

/** Why the add row refuses a key the header already states. */
export const KEY_TAKEN: MessageKey = "galaxy.header.key_taken";

/** Writes `key`: the op rewrites the first statement the header holds under that name. */
export function setHeaderField(key: string, value: string): Op {
  return { type: "SetHeaderField", key, value: value.trim() };
}

export function removeHeaderField(key: string): Op {
  return { type: "SetHeaderField", key, value: null };
}

/** Whether `header` already states `key`, which the add row may not write a second time. */
export function hasHeaderKey(header: readonly HeaderField[], key: string): boolean {
  return header.some((field) => field.key === key.trim());
}

/** What the add row writes; `null` while it has no key, or while the header holds that key. */
export function addHeaderField(
  header: readonly HeaderField[],
  key: string,
  value: string,
): Op | null {
  const name = key.trim();
  if (name === "" || hasHeaderKey(header, name)) return null;
  return setHeaderField(name, value);
}

/** Whether an earlier statement carries this one's key: only the first of a key is editable. */
export function isRepeatedKey(header: readonly HeaderField[], index: number): boolean {
  return header.slice(0, index).some((field) => field.key === header[index].key);
}

/** A stable key for a statement the file may write more than once under the same name. */
export function headerRowKey(field: HeaderField, index: number): string {
  return `${field.key}-${field.line}-${index}`;
}

/** What the Name field at the top of a scenario's Galaxy page says under it. */
export const NAME_HINT: MessageKey = "galaxy.header.name_hint";

/** Writes the scenario's `name` without what would need an escape; null for an empty name. */
export function setScenarioName(name: string): Op | null {
  const text = name.replace(/["\\]/g, "").trim();
  return text === "" ? null : setHeaderField("name", `"${text}"`);
}

/** The line under each header key the game reads in a way its value does not show. */
export const HEADER_KEY_NOTES: Readonly<Record<string, MessageKey>> = {
  random_hyperlanes: "galaxy.header.note_random_hyperlanes",
  colonizable_planet_odds: "galaxy.header.note_colonizable_planet_odds",
  primitive_odds: "galaxy.header.note_primitive_odds",
  crisis_strength: "galaxy.header.note_crisis_strength",
  extra_crisis_strength: "galaxy.header.note_extra_crisis_strength",
  core_radius: "galaxy.header.note_core_radius",
};
