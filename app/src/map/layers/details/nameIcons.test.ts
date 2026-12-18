import { describe, expect, it } from "vitest";
import { planetSummary, systemDetails } from "../../../test/builders";
import { systemIcons } from "../../../lib/details/nameIcons";
import { mapContext } from "../contextFixture";
import type { Textures } from "./cell";
import { nameIcons } from "./nameIcons";

const BARE: Textures = { texture: () => null, resolve: () => null };

describe("the icons right of a name", () => {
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
