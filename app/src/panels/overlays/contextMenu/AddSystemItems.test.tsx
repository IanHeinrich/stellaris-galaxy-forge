import { renderToStaticMarkup } from "react-dom/server";
import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("zustand", () => import("../../../test/zustandSnapshot"));

import { COMMON_GROUP, SAVED_GROUP, SPECIAL_GROUP, STARS_GROUP } from "../../../lib/addSystemRows";
import { useGameDataStore } from "../../../store/gameDataStore";
import { useAddSystemStore } from "../../../store/pickers/addSystemStore";
import { useStarBuilderStore } from "../../../store/pickers/starBuilderStore";
import { drawnBy, lastDrawn } from "../../../test/drawn";
import { mockedIpc } from "../../../test/ipc";
import { stubPrefs } from "../../../test/prefs";
import { resetStores } from "../../../store/storeFixture";
import { regularStarView, starClassView } from "../../../test/builders";
import { MoreSystemsItems, StarClassItems } from "./AddSystemItems";

beforeEach(() => {
  resetStores();
  stubPrefs(new Map());
  mockedIpc.getSpecialLayouts.mockResolvedValue([]);
  mockedIpc.getSpecialClusters.mockResolvedValue([]);
  useGameDataStore.setState({
    starClasses: new Map(
      [
        regularStarView("sc_g", "pc_g_star"),
        regularStarView("sc_m", "pc_m_star"),
        starClassView("sc_o", "pc_o_star"),
        starClassView("sc_pair", "pc_b_star", "pc_neutron_star"),
        starClassView("sc_trinary_1", "pc_g_star", "pc_m_star", "pc_k_star"),
      ].map((c) => [c.key, c]),
    ),
  });
});

/** Each menu entry of `html`, as its text. */
function texts(html: string): string[] {
  return [...html.matchAll(/<button type="button" role="menuitem"[^>]*>(.*?)<\/button>/g)].map(
    (m) => m[1].replace(/<[^>]*>/g, ""),
  );
}

/** The menu's entries for `keys` offered, each as its text. */
function entries(...keys: string[]): string[] {
  const stars = keys.map((key) => ({ key, label: `Named ${key}` }));
  return texts(drawnBy(() => renderToStaticMarkup(<StarClassItems x={0} y={0} stars={stars} />)));
}

/** Presses the menu's entry that reads `label`. */
function pick(label: string) {
  drawnBy(() => renderToStaticMarkup(<MoreSystemsItems x={-50} y={-20} />));
  const entry = lastDrawn(
    ({ props }) => typeof props.run === "function" && props.children === label,
    label,
  ) as { run(): void };
  entry.run();
}

describe("the Add system menu", () => {
  it("lists the regular stars alone", () => {
    expect(entries("sc_g", "sc_o", "sc_pair", "sc_m", "sc_trinary_1")).toEqual([
      "Named sc_g",
      "Named sc_m",
    ]);
  });

  it("ends in the ways to every other system", () => {
    const html = renderToStaticMarkup(<MoreSystemsItems x={-50} y={-20} />);
    expect(texts(html)).toEqual([
      "More systems…",
      "Special systems…",
      "My systems…",
      "Build a multi-star system…",
    ]);
    expect(html).toContain("context-menu-separated");
  });

  it("opens the window at the common stars, then where it was left, and at the special systems", () => {
    const window = () => useAddSystemStore.getState();
    pick("More systems…");
    expect(window().point).toEqual({ x: -50, y: -20 });
    expect(window().group).toBe(COMMON_GROUP);

    window().setGroup(STARS_GROUP);
    window().close();
    pick("Special systems…");
    expect(window().group).toBe(SPECIAL_GROUP);
    window().close();
    pick("More systems…");
    expect(window().group).toBe(STARS_GROUP);
  });

  it("opens the window at My systems, with nothing saved too", () => {
    pick("My systems…");
    expect(useAddSystemStore.getState()).toMatchObject({
      point: { x: -50, y: -20 },
      group: SAVED_GROUP,
    });
  });

  it("opens the star builder at the spot", () => {
    pick("Build a multi-star system…");
    expect(useStarBuilderStore.getState().point).toEqual({ x: -50, y: -20 });
  });
});
