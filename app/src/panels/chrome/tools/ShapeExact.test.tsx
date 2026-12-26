import { renderToStaticMarkup } from "react-dom/server";
import { beforeEach, expect, it, vi } from "vitest";

vi.mock("zustand", () => import("../../../test/zustandSnapshot"));

import { SAVE_CAPABILITIES, SCENARIO_CAPABILITIES } from "../../../lib/capabilities";
import { PLACEMENT_RULES, type PlacementRules } from "../../../lib/placement/rules";
import { NO_EXTRAS } from "../../../lib/shapes/extras";
import { SHAPE_SPECS } from "../../../lib/shapes/specs";
import type { PendingShape } from "../../../lib/shapes/types";
import { drawnBy, lastDrawn } from "../../../test/drawn";
import { useFileSessionStore } from "../../../store/fileSessionStore";
import { useGalaxyStore } from "../../../store/galaxyStore";
import { useToolStore } from "../../../store/toolStore";
import { NumberField } from "./NumberField";
import { ExactValues } from "./ShapeExact";
import type { NumberRange } from "./typedInto";

/** Draws the exact values of a circle whose centre is `centre`. */
function draw(centre: { x: number; y: number }, rules: PlacementRules): string {
  const pendingShape: PendingShape = {
    purpose: { kind: "add" },
    shape: { ...SHAPE_SPECS.circle.initial, centre },
    fill: { kind: "outline", count: 24 },
    lanes: { follow: true, mode: "off", islands: false },
    extras: NO_EXTRAS,
    skipNear: true,
    stars: { kind: "random" },
    seed: 1,
  };
  useToolStore.setState({ pendingShape });
  return drawnBy(() =>
    renderToStaticMarkup(<ExactValues settings={pendingShape} rules={rules} arranging={false} />),
  );
}

/** What the Centre `axis` field takes; `NumberField` keeps its value and says so for anything else. */
function takes(axis: "x" | "y") {
  const label = `Centre ${axis} in game units`;
  const field = lastDrawn(
    ({ type, props }) => type === NumberField && props.label === label,
    label,
  );
  return (field as { range?: NumberRange }).range;
}

beforeEach(() => {
  useFileSessionStore.setState({
    ...useFileSessionStore.getInitialState(),
    status: "ready",
    kind: "scenario",
    capabilities: SCENARIO_CAPABILITIES,
  });
  useToolStore.setState({ ...useToolStore.getInitialState(), tool: "shape" });
});

it("takes a centre on a scenario's square", () => {
  draw({ x: 10, y: 20 }, PLACEMENT_RULES.statements);
  expect(takes("x")).toEqual({ min: -750, max: 750 });
  expect(takes("y")).toEqual({ min: -750, max: 750 });
});

it("takes a centre on a save's round galaxy, by where the other axis has it", () => {
  useFileSessionStore.setState({ kind: "save", capabilities: SAVE_CAPABILITIES });
  useGalaxyStore.setState({ galaxy: { galaxy_radius: 200 } as never });
  draw({ x: 0, y: 180 }, PLACEMENT_RULES.rolled);
  expect(takes("x")).toEqual({ min: -240, max: 240 });
  expect(takes("y")).toEqual({ min: -300, max: 300 });
});

it("takes any centre in a save that records no radius", () => {
  useFileSessionStore.setState({ kind: "save", capabilities: SAVE_CAPABILITIES });
  useGalaxyStore.setState({ galaxy: null });
  draw({ x: 0, y: 180 }, PLACEMENT_RULES.rolled);
  expect(takes("x")).toBeUndefined();
});
