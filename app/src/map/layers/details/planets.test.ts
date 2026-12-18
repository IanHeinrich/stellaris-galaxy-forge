import { describe, expect, it } from "vitest";
import { planetClassView, planetSummary } from "../../../test/builders";
import { t } from "../../../lib/i18n";
import { mapContext } from "../contextFixture";
import type { Textures } from "./cell";
import { planetLines } from "./planets";

const LOADED: Textures = {
  texture: (key) => (key === "sprite:GFX_planet_type_pulsar" ? ({} as never) : null),
  resolve: () => null,
};

describe("a planet's tooltip line", () => {
  it("shows a scenario pulsar by the planet class its details give it, as a save's", () => {
    const ctx = mapContext([], {
      planetClasses: new Map([
        ["pc_pulsar", { ...planetClassView("pc_pulsar"), icon_sprite: "GFX_planet_type_pulsar" }],
      ]),
      names: new Map([["pc_pulsar", "Pulsar"]]),
    });
    const star = planetSummary({ class: "pc_pulsar", habitable: false, size: 30 });
    expect(planetLines(ctx, LOADED, [star])).toEqual([
      {
        label: [{ icon: "sprite:GFX_planet_type_pulsar" }, ` ${ctx.templateName(star)}`],
        value: "Pulsar · size 30",
        stacked: true,
      },
    ]);
  });

  it("names the class as the game does, and keeps its own words where the game's are empty", () => {
    const ctx = mapContext([], {
      names: new Map([
        ["pc_arid", "干旱星球"],
        ["random", ""],
      ]),
    });
    const values = planetLines(ctx, LOADED, [
      planetSummary({ class: "pc_arid", size: 16 }),
      planetSummary({ class: "random", size: 16 }),
    ]).map((line) => (line as { value: string }).value);
    expect(values[0]).toBe("干旱星球 · size 16");
    expect(values[1]).toBe(`${t("details.random_class.random")} · size 16`);
  });
});
