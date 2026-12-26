/** Moving a save's pre-FTL civilisations to another age, and removing one once the user confirms. */
import * as ipc from "../../api/ipc";
import {
  civilisationWays,
  REMOVE_CIVILISATION,
  removeCivilisationOp,
  removeCivilisationQuestion,
  type CivilisationLeaves,
} from "../../lib/empires/preFtl";
import { msg, t } from "../../lib/i18n/index";
import { oneStep } from "../../lib/systemsBatch";
import { confirmDeletion } from "../confirmDeletion";
import { applyOp } from "../editor/editorEdits";
import { useGalaxyStore } from "../galaxyStore";
import { useGameDataStore } from "../gameDataStore";

/**
 * Moves each of `civilisations` to `age` as one undo step, passing over those already there. With
 * none left to move nothing is applied.
 */
export function setPreFtlAge(civilisations: readonly number[], age: string): Promise<boolean> {
  return applyOp(async () => {
    const { countries } = useGalaxyStore.getState();
    const due = civilisations.filter((id) => {
      const held = countries.get(id)?.preftl_age;
      return held !== undefined && held !== age;
    });
    if (due.length === 0) return null;
    const ops = await Promise.all(due.map((id) => ipc.preFtlAgeOp(id, age)));
    const name = ops.flatMap((op) => (op.type === "SetPreFtlAge" ? (op.name ?? []) : [])).at(0);
    return oneStep(
      ops,
      name === undefined
        ? msg("ops.set_pre_ftl_ages.key", { n: ops.length, age })
        : msg("ops.set_pre_ftl_ages.named", { n: ops.length, age: name }),
    );
  });
}

/** What removing `country` can leave: a tomb world is offered where the game would make one. */
async function leavesOf(country: number): Promise<CivilisationLeaves> {
  if (useGameDataStore.getState().status !== "ready") return "unread";
  const op = await ipc.nukePreFtlOp(country);
  const turns =
    op.type === "DeletePreFtl" && op.leave.kind === "tomb_world" && op.leave.class !== undefined;
  return turns ? "choice" : "planet";
}

/**
 * Removes pre-FTL civilisation `country`, named `name`, once the user confirms and says whether
 * its planet stays as it is or becomes a tomb world.
 */
export function removeCivilisation(country: number, name: string): Promise<boolean> {
  return confirmDeletion({
    name,
    unreadable: t("status.deletion.unreadable_colony", { name }),
    read: () => leavesOf(country),
    question: (leaves) => removeCivilisationQuestion(name, leaves),
    answers: (leaves) =>
      leaves === "choice"
        ? civilisationWays()
        : [{ answer: "planet", label: t(REMOVE_CIVILISATION) }],
    apply: (way) =>
      applyOp(way === "planet" ? removeCivilisationOp(country) : () => ipc.nukePreFtlOp(country)),
    gone: () => ({ countries: [country] }),
  });
}
