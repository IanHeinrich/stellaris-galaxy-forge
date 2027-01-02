import { describe, expect, it } from "vitest";
import { fleetSummary, planetSummary, shipSizeView, systemDetails } from "../../../test/builders";
import { systemIcons } from "../../../lib/details/nameIcons";
import { mapContext } from "../contextFixture";
import type { Textures } from "./cell";
import { nameIcons } from "./nameIcons";

const BARE: Textures = { texture: () => null, resolve: () => null };

describe("the icons right of a name", () => {
  it("start with one for a system's guardians, by the first one's ship size and naming each", () => {
    const boss = (id: number, name_key: string) =>
      fleetSummary({ id, name_key, boss: true, ship_sizes: [{ key: "ether_drake", count: 1 }] });
    const details = systemDetails({
      fleets_present: [fleetSummary({ id: 1 }), boss(2, "Ether Drake"), boss(3, "Hatchling")],
      sites: [{ id: 1, kind: "site_fumongus_dig", planet: 4 }],
    });
    const sizes = new Map([
      ["ether_drake", shipSizeView("ether_drake", { icon: "ship_size_space_monster" })],
    ]);
    const icons = (d: typeof details) =>
      nameIcons(mapContext([], {}), BARE, systemIcons(d, new Map(), [], sizes));
    const [first, second] = icons(details);
    expect(first).toMatchObject({
      kind: "guardians",
      count: 2,
      icon: { keys: ["sprite:GFX_ship_size_space_monster"], label: "Guardian" },
      lines: ["Ether Drake", "Hatchling"],
    });
    expect(second.kind).toBe("sites");
    expect(icons(systemDetails({ fleets_present: [fleetSummary({ id: 1 })] }))).toEqual([]);
  });

  it("name their dig sites and pre-FTL classes as the game does", () => {
    const ctx = mapContext([], {
      names: new Map([
        ["site_tiyanki_graveyard", "Tiyanki Grave Mound"],
        ["pc_arid", "干旱星球"],
      ]),
    });
    const world = planetSummary({ id: 4, class: "pc_arid", size: 16, pre_ftl: true });
    const icons = nameIcons(
      ctx,
      BARE,
      systemIcons(
        systemDetails({
          planets: [world],
          sites: [
            { id: 1, kind: "site_tiyanki_graveyard", planet: 4 },
            { id: 2, kind: "site_fumongus_dig", planet: 4 },
          ],
        }),
        new Map(),
      ),
    );
    const value = ctx.templateName(world);
    expect(icons.find((i) => i.kind === "sites")?.lines).toEqual([
      { label: "Tiyanki Grave Mound", value },
      { label: "Fumongus Dig", value },
    ]);
    expect(icons.find((i) => i.kind === "preFtl")?.lines).toEqual([
      expect.objectContaining({ value: "干旱星球 · size 16 · pre-FTL" }),
    ]);
  });
});
