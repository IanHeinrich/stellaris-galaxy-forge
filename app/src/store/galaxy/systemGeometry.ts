/**
 * A system's geometry as the scene, the panels and the nudge read it, and the one way an intent to
 * change it reaches the editor.
 */
import { documentCapabilities } from "../../lib/capabilities";
import { geometryOf, type SystemGeometry } from "../../lib/details/geometry";
import {
  bodyOrbit,
  inspectedBody,
  nudged,
  type GeometryIntent,
} from "../../lib/details/orbitIntent";
import { geometryAdapterFor } from "../../lib/details/geometryAdapters";
import { shownRoll, useDetailsStore } from "../detailsStore";
import { applyOp } from "../editor/editorEdits";
import { useFileSessionStore } from "../fileSessionStore";
import { systemLabelOf } from "../galaxyStore";
import { bodyScalesOf, systemRadiiOf, useGameDataStore } from "../gameDataStore";
import { useInspectorStore } from "../inspectorStore";
import { useMapChromeStore } from "../mapChromeStore";
import { sceneSystem } from "../sceneStore";

export type { SystemGeometry };

/** System `system`'s layout, what of it may be edited, and the adapter that edits it. */
export function systemGeometry(system: number | null): SystemGeometry {
  const details = useDetailsStore.getState();
  const data = useGameDataStore.getState();
  const session = useFileSessionStore.getState();
  return geometryOf({
    details: system === null ? null : (details.details.get(system) ?? null),
    roll: shownRoll(details.rolls, system),
    planetClasses: data.planetClasses,
    scales: bodyScalesOf(data),
    radii: systemRadiiOf(data),
    megastructureTypes: data.megastructureTypes,
    adapter: geometryAdapterFor(documentCapabilities(session), system),
  });
}

/** `systemGeometry` as a panel reads it, following the stores. */
export function useSystemGeometry(system: number | null): SystemGeometry {
  const details = useDetailsStore((s) =>
    system === null ? null : (s.details.get(system) ?? null),
  );
  const roll = useDetailsStore((s) => shownRoll(s.rolls, system));
  const planetClasses = useGameDataStore((s) => s.planetClasses);
  const scales = useGameDataStore(bodyScalesOf);
  const radii = useGameDataStore(systemRadiiOf);
  const megastructureTypes = useGameDataStore((s) => s.megastructureTypes);
  const capabilities = useFileSessionStore(documentCapabilities);
  const adapter = geometryAdapterFor(capabilities, system);
  return geometryOf({ details, roll, planetClasses, scales, radii, megastructureTypes, adapter });
}

/** How long an edit waits for its system's fresh details before it builds anyway. */
const REFRESH_WAIT_MS = 3000;

/** Says why an intent was refused. */
export type RefusalSink = (reason: string) => void;

const inSceneHint: RefusalSink = (reason) => useMapChromeStore.getState().setSceneHint(reason);

/**
 * Resolves once system `system`'s details are as the last edit left them, or none are on their
 * way. It gives up after `REFRESH_WAIT_MS`, so a lost answer holds nothing up for long.
 */
function freshDetails(system: number): Promise<void> {
  const waits = () => useDetailsStore.getState().pending.has(system);
  useDetailsStore.getState().request([system]);
  if (!waits()) return Promise.resolve();
  return new Promise((resolve) => {
    const done = () => {
      clearTimeout(timer);
      unsubscribe();
      resolve();
    };
    const timer = setTimeout(done, REFRESH_WAIT_MS);
    const unsubscribe = useDetailsStore.subscribe(() => {
      if (!waits()) done();
    });
  });
}

/**
 * Sends the op `build` makes of system `system`'s geometry as the edits asked for before it left
 * it, read again in its turn when one of them changed it. Resolves as `applyGeometry` does.
 */
export function applyGeometryFrom(
  system: number,
  build: (geometry: SystemGeometry) => GeometryIntent | null,
  onRefused: RefusalSink = inSceneHint,
): Promise<boolean> {
  return applyOp(async () => {
    await freshDetails(system);
    const geometry = systemGeometry(system);
    const intent = build(geometry);
    if (intent === null) return null;
    const made = geometry.adapter.op(intent, {
      ...geometry.frame,
      systemLabel: systemLabelOf(system),
    });
    if (made === null) return null;
    if (!("refused" in made)) return made.op;
    onRefused(made.refused);
    return null;
  });
}

/**
 * Sends the op `intent` makes, after the edits asked for before it. Resolves true when it
 * applied; a refusal goes to `onRefused` (the status bar unless a caller says it itself), and it,
 * an intent that changes nothing and an op the editor refuses all resolve false.
 */
export function applyGeometry(
  intent: GeometryIntent,
  onRefused: RefusalSink = inSceneHint,
): Promise<boolean> {
  return applyGeometryFrom(intent.system, () => intent, onRefused);
}

/**
 * Turns the body the inspector shows in the system on screen `turn` degrees and steps it `out`
 * units, one op per press, each from where the press before left it. Resolves false when there is
 * no such body or it cannot move.
 */
export async function nudgeBody(step: { turn: number; out: number }): Promise<boolean> {
  const system = sceneSystem();
  if (system === null) return false;
  const stack = useInspectorStore.getState().stack;
  const ref = stack[stack.length - 1].ref;
  let moved = false;
  const applied = await applyGeometryFrom(system, ({ layout, editing }) => {
    const body = inspectedBody(layout, system, ref);
    if (body === null || !editing.bodies.get(body)?.move) return null;
    const orbit = bodyOrbit(layout, body);
    if (orbit === null) return null;
    moved = true;
    const { radius, angle } = nudged(orbit, step);
    return { kind: "move", system, body, radius, angle };
  });
  return applied && moved;
}
