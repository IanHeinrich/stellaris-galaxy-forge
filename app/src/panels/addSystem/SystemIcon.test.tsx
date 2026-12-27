import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it, vi } from "vitest";

const MISSING = new Set<string>();
vi.mock("../useTextureUrl", () => ({
  useTextureUrl: ([key]: readonly string[]) => (MISSING.has(key) ? undefined : key),
  useFirstMakeable: (keys: readonly string[]) => keys.findIndex((key) => !MISSING.has(key)),
}));
vi.mock("zustand", () => import("../../test/zustandSnapshot"));

import { useGameDataStore } from "../../store/gameDataStore";
import { starClassView } from "../../test/builders";
import { StarsIcon } from "./SystemIcon";

const G = starClassView("sc_g", "pc_g_star");
const MODDED = { ...starClassView("sc_odd", "pc_g_star"), spawn_odds: 0 };
const EMPTY = { ...starClassView("sc_empty"), placeholder: true };

describe("the icon of one star", () => {
  useGameDataStore.setState({ starClasses: new Map([G, MODDED, EMPTY].map((v) => [v.key, v])) });
  const icon = (view: typeof G) => {
    const html = renderToStaticMarkup(<StarsIcon view={view} stars={[]} />);
    return /src="([^"]+)"/.exec(html)?.[1] ?? html.replace(/<[^>]+>/g, "");
  };

  it("is its class's own, or its star's usual one where the class has no picture", () => {
    expect(icon(MODDED)).toBe("star_class:sc_odd");
    MISSING.add("star_class:sc_odd");
    expect(icon(MODDED)).toBe("star_class:sc_g");
  });

  it("is a plain star where neither has one, and for a class that stands for none", () => {
    expect(icon(EMPTY)).toBe("★");
    MISSING.add("star_class:sc_odd").add("star_class:sc_g");
    expect(icon(MODDED)).toBe("★");
  });
});
