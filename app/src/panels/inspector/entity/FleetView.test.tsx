import { renderToStaticMarkup } from "react-dom/server";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../../../api/ipc");
vi.mock("../../../api/events");
vi.mock("../../useTextureUrl", () => ({ useTextureUrl: () => undefined }));
vi.mock("zustand", () => import("../../../test/zustandSnapshot"));

import type { CountryTypeView } from "../../../generated/CountryTypeView";
import type { FleetSummary } from "../../../generated/FleetSummary";
import { bindStores } from "../../../store/bindStores";
import { useEntityStore, viewKey } from "../../../store/entityStore";
import { entityView, fact } from "../../../store/fixture";
import { useGalaxyStore } from "../../../store/galaxyStore";
import { useGameDataStore } from "../../../store/gameDataStore";
import { type InspectorTab, useInspectorStore } from "../../../store/inspectorStore";
import { countryNode, name } from "../../../test/builders";
import { details, fleet, land, open, planet, resetStores, SYSTEM } from "../inspectorFixture";
import { FleetView } from "./FleetView";

bindStores();

const DRAKE = 21;
const CREATURES = 9;

/** A fact as the core sends it, read from the fleet's `key`. */
const written = (label: string, value: string, key: string) => ({
  ...fact(label, value),
  path: [key],
});

/** Fleet `DRAKE`'s page on `tab`, the core giving `facts` beside where it is. */
function render(tab: InspectorTab, inSystem = true): string {
  const system = {
    ...fact("System", "Alpha Centauri"),
    link: { kind: "system" as const, id: SYSTEM },
    path: ["movement_manager", "coordinate", "origin"],
  };
  const view = entityView("fleet", {
    addr: { kind: "fleet", id: DRAKE },
    overview: [
      ...(inSystem ? [system] : []),
      written("Ship class", "shipclass_military", "ship_class"),
      written("Military power", "41494.89843", "military_power"),
      written("Hit points", "100000", "hit_points"),
      written("Order", "orbit_planet_order", "current_order"),
      written("Stance", "aggressive", "fleet_stance"),
    ],
  });
  useEntityStore.setState({ views: new Map([[viewKey(view.addr, view.path), view]]) });
  const entry = { ref: { kind: "fleet" as const, id: DRAKE }, label: "Ether Drake" };
  useInspectorStore.setState({ stack: [entry], tab });
  return renderToStaticMarkup(<FleetView entry={entry} />);
}

const landFleet = (over: Partial<FleetSummary>) =>
  land(
    details({
      planets: [planet(4, "Kepler")],
      fleets_present: [fleet(DRAKE, "Ether Drake", { owner: CREATURES, at: [0, 250], ...over })],
    }),
  );

afterEach(() => {
  vi.useRealTimers();
});

beforeEach(async () => {
  vi.useFakeTimers();
  vi.clearAllMocks();
  resetStores();
  await open("save");
  const creatures = countryNode({
    id: CREATURES,
    name: name("Space Creatures"),
    name_key: "Space Creatures",
    country_type: "mod_critters",
  });
  useGalaxyStore.setState({ countries: new Map([[CREATURES, creatures]]) });
});

describe("a fleet's page", () => {
  it("shows what it is, whose, where it stands and its ships, then its order and stance", async () => {
    await landFleet({
      boss: true,
      orbits: 4,
      ship_sizes: [{ key: "ether_drake", count: 1 }],
    });
    const html = render("overview");
    for (const text of ["Guardian", "Space Creatures", "Kepler", "250", "90°", "Orbit planet"]) {
      expect(html).toContain(text);
    }
    expect(html).toContain("1 × Ether Drake");
    expect(html).toContain("Aggressive");
    // The core's own System row gives way to the page's.
    expect(html.match(/>System</g)).toHaveLength(1);
    expect(html).not.toContain("<input");
  });

  it("reads its class, power and stance in words, the game's own where it has them", async () => {
    await landFleet({ boss: true });
    const plain = render("overview");
    for (const text of ["Military<", "41,495", "100,000", "Aggressive"]) {
      expect(plain).toContain(text);
    }
    expect(plain).not.toMatch(/shipclass_|_order|41494/);
    useGameDataStore.setState({
      names: new Map([
        ["shipclass_military", "Military Ship"],
        ["FLEET_STANCE_AGGRESSIVE", "Offensiv"],
      ]),
    });
    expect(render("overview")).toContain("Military Ship");
    expect(render("overview")).toContain("Offensiv");
    // A station's page, which the core gives no system, reads the same words.
    expect(render("overview", false)).toContain("Military Ship");
  });

  it("calls a fleet of a country of space creatures a monster, and an empire's neither", async () => {
    await landFleet({});
    expect(render("overview")).not.toMatch(/Monster|Guardian/);
    const critters: CountryTypeView = {
      name: "mod_critters",
      is_space_critter: true,
      space_creatures: true,
      generate_borders: false,
      is_enclave: false,
      fallen_empire: false,
      playable: false,
      leviathan: false,
    };
    useGameDataStore.setState({ countryTypes: new Map([[critters.name, critters]]) });
    expect(render("overview")).toContain("Monster");
  });

  it("keeps the generic page for a fleet the core places in no system, and off the Overview", async () => {
    await landFleet({ boss: true });
    expect(render("overview", false)).not.toContain("Guardian");
    expect(render("overview", false)).toContain("Aggressive");
    expect(render("data")).not.toContain("Guardian");
  });
});
