import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

// The row icons come from the map's texture cache, which no test renderer can fill.
vi.mock("../../useTextureUrl", () => ({ useTextureUrl: () => undefined }));
vi.mock("zustand", () => import("../../../test/zustandSnapshot"));

import type { AmbientObject } from "../../../generated/AmbientObject";
import type { CapabilityFlag } from "../../../lib/capabilities";
import { documentCapabilities } from "../../../lib/capabilities";
import {
  AT_A_RANDOM_SPOT,
  NO_AMBIENT_OBJECTS,
  NO_MEGASTRUCTURES,
  ORIGIN_MARK_TEXT,
} from "../../../lib/megastructures/placedRows";
import { t } from "../../../lib/i18n";
import { bindStores } from "../../../store/bindStores";
import { useFileSessionStore } from "../../../store/fileSessionStore";
import { useGameDataStore } from "../../../store/gameDataStore";
import { useInspectorStore } from "../../../store/inspectorStore";
import { megastructureSummary, rowOrigin, structureSpawn } from "../../../test/builders";
import { elements } from "../../../test/elements";
import { systemSpawn } from "../../../test/spawn";
import { details, land, open, overview, resetStores, sections } from "../inspectorFixture";
import { AmbientObjectSection } from "./sections/scenario/AmbientObjects";

bindStores();

afterEach(() => {
  vi.useRealTimers();
});

beforeEach(() => {
  vi.useFakeTimers();
  vi.clearAllMocks();
  resetStores();
});

/** The open document, with `flag` switched to `value` beside what it supports. */
function switchTo(flag: CapabilityFlag, value: boolean): void {
  const now = documentCapabilities(useFileSessionStore.getState());
  useFileSessionStore.setState({ capabilities: { ...now, [flag]: value } });
}

/** A ruin's spawn from the block's row `id`, or from the initializer for null. */
const spawnFrom = (id: number | null, editable = true) => structureSpawn(rowOrigin(id, editable));

function object(over: Partial<AmbientObject>): AmbientObject {
  return {
    kind: "derelict_ship_object",
    place: { place: "random" },
    origin: rowOrigin(null),
    ...over,
  };
}

/** The markup of the row whose name is `name`, up to the next row. */
function rowOf(html: string, name: string): string {
  const start = html.indexOf(name);
  expect(start, `a row for ${name}`).toBeGreaterThan(-1);
  const end = html.indexOf("ins-prow", start);
  return end === -1 ? html.slice(start) : html.slice(start, end);
}

describe("the Megastructures and Ambient objects sections", () => {
  it("show a save's Megastructures with none", async () => {
    await open("save");
    await land(details());
    const html = overview();
    expect(sections(html)).toContain("Megastructures · 0");
    expect(html).toContain(t(NO_MEGASTRUCTURES));
  });

  it("show a scenario's Megastructures and Ambient objects with none, and leave Ambient objects out where it can't add one", async () => {
    await open("scenario");
    await land(details({ spawn: systemSpawn() }));
    let html = overview();
    expect(sections(html)).toContain("Megastructures · 0");
    expect(sections(html)).toContain("Ambient objects · 0");
    expect(html).toContain(t(NO_MEGASTRUCTURES));
    expect(html).toContain(t(NO_AMBIENT_OBJECTS));

    switchTo("ambient_objects", false);
    html = overview();
    expect(sections(html)).toContain("Megastructures · 0");
    expect(sections(html)).not.toContain("Ambient objects · 0");
  });

  it("show a scenario's ambient objects without the empty line while it can't add one", async () => {
    await open("scenario");
    switchTo("ambient_objects", false);
    await land(details({ spawn: systemSpawn({ ambient_objects: [object({})] }) }));
    const html = overview();
    expect(sections(html)).toContain("Ambient objects · 1");
    const listed = html.slice(html.indexOf("Ambient objects · 1"), html.indexOf("Modifiers · 0"));
    expect(listed).not.toContain(t(NO_AMBIENT_OBJECTS));
    expect(rowOf(html, "Derelict Ship Object")).toContain(t(AT_A_RANDOM_SPOT));
  });

  it("mark each row the page can't edit with where it comes from", async () => {
    await open("scenario");
    switchTo("ambient_objects", false);
    useGameDataStore.setState({
      names: new Map([
        ["fx_sphere", "Fx Sphere"],
        ["fx_gate", "Fx Gate"],
        ["fx_yard", "Fx Yard"],
      ]),
    });
    await land(
      details({
        megastructures: [
          megastructureSummary({ id: 50, kind: "fx_sphere", spawn: spawnFrom(null) }),
          megastructureSummary({ id: 51, kind: "fx_gate", spawn: spawnFrom(51, false) }),
          megastructureSummary({ id: 52, kind: "fx_yard", spawn: spawnFrom(52) }),
        ],
        spawn: systemSpawn({
          ambient_objects: [
            object({ kind: "large_debris_object" }),
            object({
              kind: "abandoned_ship_object",
              place: { place: "point", x: 0, y: 30 },
              origin: rowOrigin(60),
            }),
          ],
        }),
      }),
    );
    let html = overview();
    const initializer = t(ORIGIN_MARK_TEXT.initializer);
    const file = t(ORIGIN_MARK_TEXT.file);
    expect(rowOf(html, "Fx Sphere")).toContain(initializer);
    expect(rowOf(html, "Fx Gate")).toContain(file);
    const own = rowOf(html, "Fx Yard");
    expect(own).not.toContain(initializer);
    expect(own).not.toContain(file);
    expect(rowOf(html, "Large Debris Object")).toContain(initializer);
    expect(rowOf(html, "Abandoned Ship Object"), "the scenario can't move it yet").toContain(file);

    switchTo("ambient_objects", true);
    html = overview();
    expect(rowOf(html, "Abandoned Ship Object")).not.toContain(file);
    expect(html, "its row opens its page").toMatch(
      /role="button"[^>]*>(?:(?!ins-prow).)*Abandoned Ship Object/,
    );
  });

  it("give ambient objects that read the same one row with their number", async () => {
    await open("scenario");
    const debris = (x: number) =>
      object({ kind: "large_debris_object", place: { place: "point", x, y: 0 } });
    const own = (id: number) => object({ kind: "abandoned_ship_object", origin: rowOrigin(id) });
    const objects = [debris(1), debris(2), own(60), debris(3), own(61)];
    await land(details({ spawn: systemSpawn({ ambient_objects: objects }) }));
    const html = overview();
    expect(sections(html)).toContain("Ambient objects · 5");
    expect(html.match(/Large Debris Object/g)).toHaveLength(1);
    expect(rowOf(html, "Large Debris Object")).toContain(">×3<");
    expect(html.match(/Abandoned Ship Object/g), "each opens its own page").toHaveLength(2);
  });

  it("mark no row of a save, which has one source", async () => {
    await open("save");
    await land(
      details({ megastructures: [megastructureSummary({ id: 6, kind: "think_tank_3" })] }),
    );
    const html = overview();
    expect(html).not.toContain(t(ORIGIN_MARK_TEXT.initializer));
    expect(html).not.toContain(t(ORIGIN_MARK_TEXT.file));
  });
});

it("opens the planet from its link on an ambient object's row, and not the object above it", async () => {
  await open("scenario");
  const placed = object({ place: { place: "body", body: 100 }, origin: rowOrigin(5) });
  const all = elements(<AmbientObjectSection system={0} objects={[placed]} />);
  type Click = { stopPropagation(): void };
  type Clicked = { props: { role?: string; onClick?(e: Click): void } };
  const tree = all as unknown as Clicked[];
  // The row, and what in it answers a click, down to the link.
  const row = tree.slice(tree.findIndex((e) => e.props.role === "button"));
  const answering = row.filter((e) => e.props.onClick !== undefined);
  expect(answering[answering.length - 1]).toMatchObject({ type: "button" });

  let stopped = false;
  for (const { props } of answering.reverse()) {
    if (!stopped) props.onClick?.({ stopPropagation: () => (stopped = true) });
  }
  const { stack } = useInspectorStore.getState();
  expect(stack[stack.length - 1].ref).toEqual({ kind: "body", system: 0, id: 100 });
});
