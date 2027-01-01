import { expect, it } from "vitest";
import { wikiPage } from "./wiki";

it("opens the page of a ship part's sort at its name", () => {
  expect(wikiPage("weapon", "Gamma Lasers")).toBe(
    "https://stellaris.paradoxwikis.com/Weapon_components#:~:text=Gamma%20Lasers",
  );
  expect(wikiPage("core", "Zero-Point Reactor")).toBe(
    "https://stellaris.paradoxwikis.com/Core_components#:~:text=Zero%2DPoint%20Reactor",
  );
});
