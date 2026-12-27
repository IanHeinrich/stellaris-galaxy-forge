/**
 * A save's row of `PLANET_EDITS`: the save's own op for each field of a body, and its removals.
 * A save takes no ranges.
 */
import type { Op } from "../../generated/Op";
import type { PlanetFlag } from "../../generated/PlanetFlag";
import type { PlanetPageDeposit } from "../../generated/PlanetPageDeposit";
import * as ipc from "../../api/ipc";
import { removalFlags } from "../../lib/details/bodiesEdit";
import { classRule } from "../../lib/details/planetClass";
import { PERMANENT } from "../../lib/details/planetEdits";
import { DEFAULT_LANDSCAPE } from "../../lib/details/planetLandscape";
import { heldModifiers, type ModifierRow } from "../../lib/details/planetPage";
import { keptLineOp } from "../../lib/details/orbitLines";
import { classForBodies } from "../../lib/details/starBody";
import { msg } from "../../lib/i18n";
import { oneStep } from "../../lib/systemsBatch";
import type { BodyOps } from "./planetEditAdapter";
import { deletePlanet, removeColony } from "./planetRemoval";

/** What a save's rows give back to remove one: the deposit, the page's modifier row, the site's id. */
export interface SaveRowRefs {
  deposit: PlanetPageDeposit;
  modifier: ModifierRow;
  digSite: number;
}

/** The `flags` field of a modifier's op for planet flags `flags`, left out when there are none. */
function flagsField(flags: readonly string[]): { flags?: PlanetFlag[] } {
  return flags.length === 0 ? {} : { flags: flags.map((flag) => ({ flag })) };
}

export const SAVE_BODY_OPS: BodyOps<SaveRowRefs> = {
  ranges: false,
  timedModifiers: true,
  rename(body, text, current) {
    const name = text.trim();
    if (name === "" || name === current) return null;
    return { type: "RenameBody", body, name };
  },
  setSize(body, { min, max }, current) {
    if (min !== max || !Number.isInteger(min) || min < 1 || min === current) return null;
    return { type: "SetBodySize", body, size: min };
  },
  setClass(body, key, current, planetClasses) {
    const from = planetClasses.get(current);
    const to = planetClasses.get(key);
    if (from === undefined || to === undefined || key === current) return null;
    return { type: "SetBodyClass", body, from: classRule(from), to: classRule(to) };
  },
  setLook(body, name, { model, landscape, ring }, current) {
    const ops: Op[] = [];
    if (model !== undefined && model !== current.model) {
      ops.push({ type: "SetBodyModel", body, entity: model });
    }
    if (landscape !== undefined && landscape !== current.landscape) {
      ops.push({ type: "SetBodyLandscape", body, landscape });
    }
    if (ring !== undefined && ring !== current.ring) ops.push({ type: "SetBodyRing", body, ring });
    return ops.length === 0 ? null : oneStep(ops, msg("ops.changed_look", { body: name }));
  },
  setLandscape(body, key, current) {
    const landscape = key === DEFAULT_LANDSCAPE ? null : key;
    if (landscape === current) return null;
    return { type: "SetBodyLandscape", body, landscape };
  },
  setKeptLine: keptLineOp,
  setStarType(body, planetClass, system, starClasses) {
    const next = system.bodies.map((b) => (b.id === body ? planetClass : b.class));
    return {
      type: "SetStarClass",
      system: system.id,
      class: classForBodies(next, system.star_class, starClasses) ?? system.star_class,
      bodies: [{ body, class: planetClass }],
    };
  },
  addDeposit: (body, kind) => ({ type: "AddDeposit", body, kind }),
  removeDeposit: (deposit) => ({ type: "RemoveDeposit", deposit: deposit.id }),
  addModifier: (body, pick, days) => ({
    type: "AddBodyModifier",
    body,
    modifier: pick.modifier,
    days: [days ?? PERMANENT],
    ...(pick.feature === null ? {} : { feature: pick.feature }),
    ...flagsField(pick.flags),
  }),
  heldModifiers: async (body) => heldModifiers(await ipc.getPlanetPage(body)),
  removeModifier: (body, row, has, choices) => ({
    type: "RemoveBodyModifier",
    body,
    modifier: row.modifier,
    ...(row.feature ? { feature: row.key } : {}),
    ...flagsField(removalFlags(row, has, choices)),
  }),
  addAnomaly: (body, category) => ({ type: "AddAnomaly", body, category }),
  removeAnomaly: (body) => ({ type: "RemoveAnomaly", body }),
  addDigSite: (body, choice) => ({
    type: "AddDigSite",
    body,
    site_type: choice.key,
    difficulty: choice.difficulty,
  }),
  removeDigSite: (site) => ({ type: "RemoveDigSite", site }),
  remove: deletePlanet,
  removeColony,
};
