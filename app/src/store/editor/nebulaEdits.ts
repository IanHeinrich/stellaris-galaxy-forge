/** Adding, changing and removing nebulae. A nebula is named by its place in the file's order. */
import * as ipc from "../../api/ipc";
import type { Nebula } from "../../generated/Nebula";
import { t } from "../../lib/i18n/index";
import { nodeName } from "../../lib/names";
import { newSeed } from "../../lib/random";
import { applyOp, runEdit } from "./editorEdits";
import { editsSettled } from "./editQueue";
import { useGalaxyStore } from "../galaxyStore";
import { issuesDocument } from "../issuesStore";
import { askToGoOn } from "../questionStore";
import { PREF_KEYS } from "../app/prefKeys";
import { isFiniteNumber, prefField } from "../app/prefs";

/** The radius a new nebula gets on a profile that has never made one. */
export const DEFAULT_NEBULA_RADIUS = 30;

/** The radius a new nebula reaches for, kept across sessions on this machine. */
const NEBULA_RADIUS = prefField(PREF_KEYS.nebulaRadius, DEFAULT_NEBULA_RADIUS, isFiniteNumber);

/** Moves the nebula at `index` to a world position. Nothing else moves. */
export function moveNebula(index: number, x: number, y: number): Promise<boolean> {
  return applyOp({ type: "MoveNebula", index, x, y });
}

/**
 * Adds a nebula at a world point, named from the game's unused nebula names, remembers its
 * radius and selects it.
 */
export async function addNebulaAt(
  x: number,
  y: number,
  radius = NEBULA_RADIUS.read(),
): Promise<boolean> {
  const added = await runEdit(() => ipc.addNebula(newSeed(), x, y, radius), {
    // A cloud nobody can see is a cloud nobody can edit.
    layer: "nebulae",
    // A new nebula always lands last, so it is the last of the list its own edit left behind.
    select: ({ delta }) => ({
      nebula: (delta.nebulae ?? useGalaxyStore.getState().nebulae).length - 1,
    }),
  });
  if (added === null) return false;
  NEBULA_RADIUS.save(radius);
  return true;
}

/** Resizes the nebula at `index` about its centre; the members follow. */
export function setNebulaRadius(index: number, radius: number): Promise<boolean> {
  return applyOp({ type: "SetNebulaRadius", index, radius });
}

/** Renames the nebula at `index`; the text is written as the file's own literal. */
export function setNebulaName(index: number, name: string): Promise<boolean> {
  return applyOp({ type: "RenameNebula", index, name });
}

/** Makes every system of the nebula at `index` turbulent, or every one calm. */
export function setNebulaTurbulent(index: number, turbulent: boolean): Promise<boolean> {
  return applyOp({ type: "SetNebulaTurbulent", nebula: index, turbulent });
}

/**
 * Removes the nebula at `index` once the user has agreed to the systems that leave it,
 * renumbering the ones after it, and deselects. Does nothing when an edit asked for before this
 * one gave the place to another nebula, or the file was closed, replaced or read again first.
 */
export async function removeNebula(index: number): Promise<boolean> {
  const at = (): Nebula | undefined => useGalaxyStore.getState().nebulae[index];
  const meant = at();
  const pressedOn = issuesDocument();
  await editsSettled();
  if (pressedOn !== issuesDocument()) return false;
  const nebula = at();
  if (meant === undefined || nebula === undefined) return false;
  const name = nodeName(nebula.name);
  if (name !== nodeName(meant.name)) return false;
  const asking = {
    title: t("details.removal.ask.delete", { what: name }),
    text: [t("status.nebula.leave", { n: nebula.systems.length })],
  };
  return askToGoOn(asking, t("overlays.menu.delete_nebula"), () =>
    // Removing renumbers everything after `index`, so no selection survives it.
    applyOp({ type: "RemoveNebula", index }, { select: () => ({ gone: "selectedNebula" }) }),
  );
}
