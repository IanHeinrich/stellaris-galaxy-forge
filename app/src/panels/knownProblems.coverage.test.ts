import { expect, it } from "vitest";

const SOURCES = import.meta.glob(
  ["./**/*.tsx", "./**/*.ts", "../lib/specialPicks.ts", "!./**/*.test.*"],
  { query: "?raw", import: "default", eager: true },
) as Record<string, string>;

const { default: OP_TYPE } = (await import("../generated/Op.ts?raw")) as { default: string };

const NEVER_SENT = "the app sends none";
const DRAG = "only a drag or a key on the map sends it, and the refusal shows in the status bar";
const PREPARED = "Prepare's Apply takes its ops from the preview of its batch";
const TAKEN_FROM_OP = "its delete control hands over the op itself (useDeletion)";

/** The ops no control names, each with why. */
const UNNAMED: Record<string, string> = {
  Batch: "a control names the ops it holds",
  RemoveBody: NEVER_SENT,
  SetHomeSystem: PREPARED,
  SetLaneLength: NEVER_SENT,
  SetLaneLengths: NEVER_SENT,
  SetNebulaFootprints: NEVER_SENT,
  SetWormholeEnds: PREPARED,
  AddLane: DRAG,
  MoveNebula: DRAG,
  DeleteFleet: TAKEN_FROM_OP,
  DeletePreFtl: TAKEN_FROM_OP,
  DeleteRingWorld: TAKEN_FROM_OP,
  RemoveAmbientObject: TAKEN_FROM_OP,
  RemoveColony: TAKEN_FROM_OP,
  RemoveLeader: TAKEN_FROM_OP,
  RemoveMegastructure: TAKEN_FROM_OP,
};

it("a control names every op, or it stands above with why none does", () => {
  const ops = new Set([...OP_TYPE.matchAll(/"type": "(\w+)"/g)].map(([, name]) => name));
  expect(ops.size).toBeGreaterThan(100);
  // `type: "X"` builds or narrows an op; a control names one in `sends`, by its bare name. This
  // counts the name wherever these files quote it, so it misses an op named away from `sends`,
  // and a control that names the wrong one.
  const quoted = new Set(
    Object.values(SOURCES).flatMap((text) =>
      [...text.matchAll(/(?<!type: )"(\w+)"/g)].map(([, name]) => name),
    ),
  );
  const unnamed = [...ops].filter((op) => !quoted.has(op));
  expect(unnamed.sort()).toEqual(Object.keys(UNNAMED).sort());
});
