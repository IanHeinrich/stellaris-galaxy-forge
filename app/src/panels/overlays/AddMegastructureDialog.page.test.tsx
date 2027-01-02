import { renderToStaticMarkup } from "react-dom/server";
import { beforeEach, expect, it, vi } from "vitest";

vi.mock("../useTextureUrl", () => ({ useTextureUrl: () => undefined }));
vi.mock("zustand", () => import("../../test/zustandSnapshot"));

import type { MegastructureSpot } from "../../lib/megastructures/megastructurePicks";
import { bindStores } from "../../store/bindStores";
import { useMegastructureAddStore } from "../../store/megastructures/megastructureAdd";
import { megastructureFits, planetSummary, systemDetails } from "../../test/builders";
import { drawnBy, drawnButton, drawnField } from "../../test/drawn";
import { inSystem } from "../../test/session";
import { PickerField } from "../EditField";
import { AddMegastructureDialog } from "./AddMegastructureDialog";
import { setUpDialog, space, star, SYSTEM } from "./addMegastructureFixture";

bindStores();

const planet: MegastructureSpot = { kind: "body", body: 2, star: false, class: "pc_desert" };
/** Where the prompt has no spot: the star, a planet and empty space, each with what goes there. */
const PLACES = [
  { spot: star, fits: megastructureFits(["dyson_sphere_5", "think_tank_0"]) },
  { spot: planet, fits: megastructureFits(["think_tank_0"]) },
  { spot: space, fits: megastructureFits(["hyper_relay"]) },
];

const draw = () => drawnBy(() => renderToStaticMarkup(<AddMegastructureDialog />));
const pick = (name: string) => {
  const html = draw();
  expect(html).toContain(name);
  return html;
};

beforeEach(async () => {
  await setUpDialog();
  inSystem(
    systemDetails({
      id: SYSTEM,
      planets: [
        planetSummary({ id: 1, class: "pc_g_star" }),
        planetSummary({ id: 2, class: "pc_desert" }),
      ],
    }),
  );
  useMegastructureAddStore.setState({
    prompt: { system: SYSTEM, spot: null },
    places: PLACES,
    chosen: null,
    last: "think_tank_0",
  });
});

it("groups what goes in the system by where it goes, and says so on each row", () => {
  const html = pick("Add a megastructure to ");
  const groups = ["Around a star", "Around a planet", "In empty space"];
  const at = groups.map((group) => html.indexOf(`>${group}<`));
  expect(at.every((i) => i >= 0)).toBe(true);
  expect([...at].sort((a, b) => a - b)).toEqual(at);
  expect(html).toContain('<span class="add-place muted">Around a star or planet</span>');
  expect(html).toContain('<span class="add-place muted">In empty space</span>');
  expect(html).not.toContain(">Ruins<");
});

it("chooses among the spots that take the pick, and adds it there at once", () => {
  draw();
  const where = drawnField(PickerField, "Where");
  expect(where.items.map(({ key }) => key)).toEqual(["body:1", "body:2"]);
  expect(where.current.key).toBe("body:1");
  where.onPick("body:2");
  draw();
  expect(drawnField(PickerField, "Where").current.key).toBe("body:2");
  expect(() => drawnButton("Place on the map")).toThrow();
});

it("places what goes in empty space with a click, and shows where in words alone", () => {
  useMegastructureAddStore.setState({ last: "hyper_relay" });
  const html = draw();
  expect(() => drawnField(PickerField, "Where")).toThrow();
  expect(html).toContain(">In empty space<");
  expect(drawnButton("Place on the map").disabled).toBeFalsy();
});
