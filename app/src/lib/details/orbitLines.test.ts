import { describe, expect, it } from "vitest";
import type { PlanetClassView } from "../../generated/PlanetClassView";
import { planetSummary, saveBody, systemDetails } from "../../test/builders";
import { VANILLA_BODY_SCALES } from "./discs";
import { distinctOps, keptLineOp, keptSpread, strayLines } from "./orbitLines";
import { polar, systemLayout } from "./orbits";

const NO_CLASSES: ReadonlyMap<string, PlanetClassView> = new Map();
const GIANT_AT = polar(0, 0, 265, 30);

/** Helito (248) of the 4.6 sample, cut down: a habitat at 115 keeping line 9, a gas giant with a line about it, and a line at 150 no body keeps. */
function helito() {
  return systemDetails({
    id: 248,
    planets: [
      { ...saveBody(1, "pc_f_star", [0, 0], 0, 30), kept_line: null },
      { ...saveBody(2792, "pc_habitat", [115, 0], 115, 5), own_line: false, kept_line: 9 },
      { ...saveBody(2793, "pc_gas_giant", [GIANT_AT.x, GIANT_AT.y], 265, 20), kept_line: null },
    ],
    orbit_lines: [
      { id: 3, orbit: 15, around: 2793, at: [GIANT_AT.x, GIANT_AT.y] },
      { id: 9, orbit: 115, around: null, at: [0, 0] },
      { id: 10, orbit: 150, around: null, at: [0, 0] },
    ],
  });
}

describe("orbit lines", () => {
  it("lists the lines no body keeps", () => {
    expect(strayLines(helito()).map((l) => l.id)).toEqual([3, 10]);
  });

  it("keeps a line at a body's orbit about what it orbits, or drops the one it keeps", () => {
    const moon = planetSummary({ id: 5, orbit: 12, parent: 4, kept_line: null });
    expect(keptLineOp(217, moon, true)).toEqual({
      type: "AddOrbitalLine",
      system: 217,
      orbit: 12,
      around: 4,
    });
    expect(keptLineOp(217, moon, false)).toBeNull();
    const kept = { ...moon, kept_line: 7 };
    expect(keptLineOp(217, kept, false)).toEqual({
      type: "RemoveOrbitalLine",
      system: 217,
      line: 7,
    });
    expect(keptLineOp(217, kept, true)).toBeNull();
    expect(keptLineOp(217, planetSummary({ orbit: 0 }), true)).toBeNull();
  });

  it("adds or removes a line two bodies share once", () => {
    const stars = [
      planetSummary({ id: 795, orbit: 30, kept_line: 1 }),
      planetSummary({ id: 796, orbit: 30, kept_line: 1 }),
    ];
    expect(distinctOps(stars.map((s) => keptLineOp(45, s, false)))).toEqual([
      { type: "RemoveOrbitalLine", system: 45, line: 1 },
    ]);
    expect(keptSpread([...stars, planetSummary({ orbit: 0 })])).toEqual({ has: 2, of: 2 });
  });

  it("draws the system's lines about the centre or their body, and a body's own line only for its class", () => {
    const layout = systemLayout(helito(), null, NO_CLASSES, VANILLA_BODY_SCALES);
    expect(layout.lines).toEqual([
      { cx: GIANT_AT.x, cy: GIANT_AT.y, radius: 15 },
      { cx: 0, cy: 0, radius: 115 },
      { cx: 0, cy: 0, radius: 150 },
    ]);
    const own = new Map(layout.bodies.map((b) => [b.id, b.ownLine]));
    expect(own.get(2792)).toBe(false);
    expect(own.get(2793)).toBe(true);
  });

  it("draws a line about a body the system no longer lists about the point it was written at", () => {
    const details = systemDetails({
      orbit_lines: [{ id: 0, orbit: 12, around: 57, at: [58.3764, -104.88] }],
    });
    expect(systemLayout(details, null, NO_CLASSES, VANILLA_BODY_SCALES).lines).toEqual([
      { cx: 58.3764, cy: -104.88, radius: 12 },
    ]);
  });
});
