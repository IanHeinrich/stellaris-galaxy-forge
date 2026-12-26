import { expect, it } from "vitest";
import { DRAG_HINTS } from "../../lib/details/orbitIntent";
import { polar } from "../../lib/details/orbits";
import type { Pt } from "../../lib/geometry/pt";
import { t, type MessageKey } from "../../lib/i18n";
import { mainStarPoint } from "../../lib/megastructures/ambientObjects";
import {
  fleetSummary,
  megastructureSummary,
  megastructureTypeView,
  rowOrigin,
} from "../../test/builders";
import { systemContext, type SystemContext } from "./context";
import { ambientScene, DERELICT, withStructures } from "./contextFixture";
import { lastStep, on, orbitFrame, ORBITS, start, without } from "./dragFixture";
import { NO_MARKS, type DragMarks } from "./drag";
import type { SceneTarget } from "./picking";

const WORMHOLE = 30;
const GATEWAY = 40;
const FLEET = 20;
const OBJECT = 0x6000_0000;

/** A save's system with a wormhole, a gateway and a fleet, each 100 out from the centre at 0°. */
function saveFrame(): SystemContext {
  const base = withStructures(
    orbitFrame(),
    [megastructureSummary({ id: GATEWAY, kind: "gateway_final", at: [100, 0] })],
    {
      types: [
        megastructureTypeView("gateway_final", {
          placement: { place: "free", outside_gravity_well: false },
        }),
      ],
    },
  );
  const details = {
    ...base.details!,
    wormholes: [{ id: WORMHOLE, bypass: 31, kind: "wormhole", partner: 8, x: 100, y: 0 }],
    fleets_present: [fleetSummary({ id: FLEET, at: [100, 0] })],
  };
  return systemContext({ ...base, details });
}

/** A scenario's system with an ambient object 100 out from its main star at 0°. */
const scenarioFrame = () =>
  ambientScene(
    [{ kind: DERELICT.key, place: { place: "point", x: 100, y: 0 }, origin: rowOrigin(OBJECT) }],
    {},
    ORBITS,
  );

interface FreeCase {
  target: SceneTarget;
  frame: () => SystemContext;
  /** What its radius and angle are measured about. */
  centre?: (frame: SystemContext) => Pt;
  hint: MessageKey;
  marks: Partial<DragMarks>;
  /** It is held by its own point, wherever it is pressed. */
  byPoint?: true;
  /** The call that opens its page as it is let go. */
  opens: unknown[];
  /** The edit that puts it `radius` out at `angle`, `at` that point. */
  op: (at: [number, number], radius: number, angle: number) => object;
}

/** `n`, but for what adding and taking away the main star's point loses. */
const near = (n: number) => expect.closeTo(n, 9);

const CASES: FreeCase[] = [
  {
    target: { kind: "wormhole", id: WORMHOLE },
    frame: saveFrame,
    hint: DRAG_HINTS.wormhole,
    marks: { wormhole: WORMHOLE },
    opens: ["openWormhole", ORBITS, WORMHOLE],
    op: (_at, radius, angle) => ({ type: "MoveWormhole", wormhole: WORMHOLE, radius, angle }),
  },
  {
    target: { kind: "megastructure", id: GATEWAY },
    frame: saveFrame,
    hint: DRAG_HINTS.megastructure,
    marks: { megastructure: GATEWAY },
    opens: ["openStructure", ORBITS, "megastructure", GATEWAY],
    op: ([x, y]) => ({
      type: "MoveMegastructure",
      megastructure: GATEWAY,
      at: { place: "free", x, y },
    }),
  },
  {
    target: { kind: "fleet", id: FLEET },
    frame: saveFrame,
    hint: DRAG_HINTS.fleet,
    marks: { fleet: FLEET },
    byPoint: true,
    opens: ["openStructure", ORBITS, "fleet", FLEET],
    op: ([x, y]) => ({ type: "MoveFleet", fleet: FLEET, system: ORBITS, at: [x, y] }),
  },
  {
    target: { kind: "ambient_object", id: OBJECT },
    frame: scenarioFrame,
    centre: (frame) => mainStarPoint(frame.layout, frame.details),
    hint: DRAG_HINTS.ambientObject,
    marks: {},
    opens: ["openStructure", ORBITS, "ambient_object", OBJECT],
    op: ([x, y]) => ({
      type: "MoveAmbientObject",
      ambient_object: OBJECT,
      x: near(x),
      y: near(y),
    }),
  },
];

it.each(CASES)(
  "drags $target.kind, pressed off its point, in whole units and degrees, Shift snapping to 15°",
  ({ target, frame: make, centre = () => ({ x: 0, y: 0 }), hint, marks, byPoint, opens, op }) => {
    for (const [shift, angle] of [
      [false, 16],
      [true, 15],
    ] as const) {
      const { model, intent } = start(make());
      const frame = intent.frame();
      const c = centre(frame);
      const off = { x: 5, y: -4 };
      const from = { x: c.x + 100 + off.x, y: c.y + off.y };
      const held = byPoint ? { x: 0, y: 0 } : off;
      const end = { x: c.x + 69.6 + held.x, y: c.y + 20.2 + held.y };
      model.handle(on("down", from, { target, draggable: true }), intent);
      model.handle(on("move", end, { shift }), intent);
      const step = lastStep(intent)!;
      expect(step.readout.text).toBe(`r 100 → 72 · ${angle}°`);
      expect(step.hint).toBe(t(hint));
      expect(step.marks).toEqual({ ...NO_MARKS, ...marks });
      model.handle(on("up", end, { shift }), intent);
      expect(without(without(intent.calls, "preview"), "hover")).toEqual([
        opens,
        ["commit", step.intent],
      ]);
      const at = polar(0, 0, 72, angle);
      expect(frame.geometry.op(step.intent, { ...frame, systemLabel: "Kel" })).toEqual({
        op: op([at.x, at.y], 72, angle),
      });
    }
  },
);
