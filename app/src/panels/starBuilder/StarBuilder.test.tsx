import { renderToStaticMarkup } from "react-dom/server";
import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../useTextureUrl", () => ({ useTextureUrl: () => undefined }));
vi.mock("zustand", () => import("../../test/zustandSnapshot"));

import { bindStores } from "../../store/bindStores";
import { editResult, OPEN_RESULT } from "../../store/fixture";
import { useGameDataStore } from "../../store/gameDataStore";
import { usualStarSet } from "../../lib/arrangements";
import { useGeneratorStore } from "../../store/gameData/generatorStore";
import { specialLinksNow } from "../../store/galaxy/specialLinks";
import { useAddSystemStore } from "../../store/pickers/addSystemStore";
import { useStarBuilderStore } from "../../store/pickers/starBuilderStore";
import { useStarPickerStore } from "../../store/pickers/starPickerStore";
import { armSession, resetStores } from "../../store/storeFixture";
import {
  arrangement,
  placedNode,
  starClassesOf,
  starClassView,
  starType,
  systemDetails,
} from "../../test/builders";
import { drawnBy, drawnButton, lastDrawn } from "../../test/drawn";
import { flush } from "../../test/flush";
import { mockedIpc } from "../../test/ipc";
import { stubPrefs } from "../../test/prefs";
import { openWith } from "../../test/session";
import { until } from "../../test/wait";
import { StarDiagram } from "../StarDiagram";
import { StarBuilder } from "./StarBuilder";
import { requestRegistry } from "../../store/gameData/registryReads";
import { useToolStore } from "../../store/toolStore";

bindStores();

const stored = new Map<string, string>();
const PAIR = arrangement("binary_1", 2, "Close pair", 0.6);
const COMPANION = arrangement("binary_2", 2, "Distant companion", 0.4, {
  shape: "distant_companion",
  diagram: {
    stars: [
      { x: 0, y: 0, orbit: 0, distant: false },
      { x: 120, y: 0, orbit: 120, distant: true },
    ],
  },
});
const TRIO = arrangement("trinary_1", 3, "Close trio", 1);
const TYPES = ["pc_a_star", "pc_black_hole", "pc_m_star", "pc_k_star"].map((key) => starType(key));

const builder = () => useStarBuilderStore.getState();
const slots = () => useStarBuilderStore.getState().stars;
const render = () => drawnBy(() => renderToStaticMarkup(<StarBuilder />));
/** The name and the planets of each arrangement listed. */
const tiles = (html: string) =>
  [
    ...html.matchAll(/class="sb-tile-name">([^<]+)<\/span><span class="muted">([^<]+)<\/span>/g),
  ].map(([, name, planets]) => [name, planets]);

/**
 * Submits the builder's form, as Place and Enter do: Place is its submit button, and the dialog
 * submits its form on Enter.
 */
function submit() {
  render();
  expect((drawnButton("Place") as { type?: string }).type).toBe("submit");
  const form = lastDrawn(({ type }) => type === "form", "the builder's form") as {
    onSubmit(e: { preventDefault(): void }): void;
  };
  form.onSubmit({ preventDefault: vi.fn() });
}

const linksAt = (x: number, y: number) =>
  specialLinksNow({ places: [{ x, y, star_class: null, refused: null }], lanes: [] }).map(
    ([, system]) => system,
  );

/** Opens the builder at the world point `at` once the arrangements and star types are read. */
async function openBuilder(at = { x: -50, y: -20 }) {
  builder().openAt(at);
  requestRegistry("arrangements");
  requestRegistry("starTypes");
  await until(() => expect(useGameDataStore.getState().starTypes.kind).toBe("ready"));
}

beforeEach(async () => {
  resetStores();
  stubPrefs(stored);
  armSession();
  await openWith(OPEN_RESULT);
  useGameDataStore.setState({
    status: "ready",
    ...starClassesOf({
      sc_a: ["pc_a_star"],
      sc_black_hole: ["pc_black_hole"],
      sc_pair_mk: ["pc_m_star", "pc_k_star"],
      sc_trio: ["pc_a_star", "pc_m_star", "pc_k_star"],
    }),
  });
  const { starClasses } = useGameDataStore.getState();
  useGameDataStore.setState({
    starClasses: new Map([...starClasses].map(([key, view]) => [key, { ...view, regular: true }])),
  });
  mockedIpc.getStarArrangements.mockResolvedValue([PAIR, COMPANION, TRIO]);
  mockedIpc.getStarTypes.mockResolvedValue(TYPES);
  mockedIpc.fileStarClass.mockResolvedValue("sc_a");
  mockedIpc.addBuiltSystem.mockResolvedValue(editResult({ delta: { systems: [] } }));
  mockedIpc.showNewSystems.mockResolvedValue([
    { node: placedNode(600, -50, -20), details: systemDetails({ id: 600 }), roll: null },
  ]);
});

describe("the builder", () => {
  it("draws nothing until Build a multi-star system… opens it, then fills the map over a scrim", async () => {
    expect(render()).toBe("");
    await openBuilder();
    const html = render();
    expect(html).toMatch(/role="dialog" aria-modal="true" aria-label="Build a multi-star system"/);
    expect(html).toContain('<div class="browse-scrim"><div class="browse browse-fill sb"');
    expect(html).toContain("New system at -50.00, -20.00");
    expect(html).toContain('aria-label="What Close pair looks like"');
    expect(html).toContain('aria-label="Where it goes on the galaxy map"');
  });

  it("asks how many stars first, and lists only that many's arrangements, each with its own name", async () => {
    mockedIpc.getStarArrangements.mockResolvedValue([
      arrangement("six_1", 6, "Other", 1, { shape: "other" }),
      ...[PAIR, COMPANION, TRIO],
    ]);
    await openBuilder();
    builder().setLayout(PAIR.layout);
    const html = render();
    const counts = [...html.matchAll(/aria-label="(\d) stars" aria-pressed="(\w+)">(\d)</g)];
    expect(counts.map(([, , pressed, n]) => [n, pressed])).toEqual([
      ["2", "true"],
      ["3", "false"],
      ["6", "false"],
    ]);
    expect(html.indexOf("How many stars")).toBeLessThan(html.indexOf(">Arrangement<"));
    expect(tiles(html)).toEqual([
      ["Close pair", "3 to 11 planets"],
      ["Distant companion", "3 to 11 planets"],
    ]);

    drawnButton("3").onClick();
    expect(tiles(render())).toEqual([["Close trio", "3 to 11 planets"]]);
    expect(builder().layout).toBe(TRIO.layout);
  });

  it("says how many systems symmetry adds", async () => {
    useToolStore.setState({ symmetry: { kind: "rotate", n: 2 } });
    await openBuilder();
    expect(render()).toContain("Symmetry places 2 systems in all, each rolled on its own.");
  });

  it("gives the arrangement as many slots as it has stars, keeping the first two from a trio", async () => {
    await openBuilder();
    builder().setLayout(TRIO.layout);
    expect(slots()).toHaveLength(3);
    builder().setStar(0, "pc_black_hole");
    builder().setStar(2, "pc_k_star");
    expect(slots()).toEqual(["pc_black_hole", "pc_m_star", "pc_k_star"]);

    builder().setLayout(COMPANION.layout);
    expect(slots().slice(0, 2)).toEqual(["pc_black_hole", "pc_m_star"]);
    expect(JSON.parse(stored.get("sgf.starBuilder.chosen") ?? "null")).toEqual({
      layout: COMPANION.layout,
      stars: ["pc_black_hole", "pc_m_star", "pc_k_star"],
    });
  });

  it("starts with different ordinary stars, and keeps the stars picked when their number changes", async () => {
    await openBuilder();
    builder().setCount(3);
    expect(slots()).toEqual(["pc_a_star", "pc_m_star", "pc_k_star"]);
    builder().setStar(2, "pc_black_hole");
    builder().setCount(2);
    expect(render()).not.toContain('aria-label="Star 3:');
    builder().setCount(3);
    expect(slots()).toEqual(["pc_a_star", "pc_m_star", "pc_black_hole"]);
  });

  it("sends only a pair's two stars on Place and to be filed", async () => {
    await openBuilder();
    builder().setLayout(TRIO.layout);
    builder().setStar(2, "pc_k_star");
    builder().setLayout(PAIR.layout);
    render();
    submit();
    await until(() => expect(builder().point).toBeNull());
    expect(mockedIpc.addBuiltSystem.mock.calls[0][3]).toMatchObject({
      layout: PAIR.layout,
      stars: ["pc_a_star", "pc_m_star"],
    });
    const asked = mockedIpc.fileStarClass.mock.calls.map(([stars]) => stars);
    expect(asked[asked.length - 1]).toEqual(["pc_a_star", "pc_m_star"]);
  });

  it("fills the slots from one of the game's own sets, offered for as many stars", async () => {
    await openBuilder();
    builder().setLayout(PAIR.layout);
    const html = render();
    expect(html).toContain("Or use one of the game&#x27;s");
    const chips = [...html.matchAll(/class="sb-chip"[^>]*>([^<]+)</g)].map((m) => m[1]);
    expect(chips).toEqual(["pc_m_star + pc_k_star"]);
    expect(html).toContain('title="Named pc_m_star + Named pc_k_star"');
    drawnButton(chips[0]).onClick();
    expect(slots()).toEqual(["pc_m_star", "pc_k_star"]);
  });

  it("lists the base game's sets as chips, and leaves a mod's to More sets…, which fills the slots", async () => {
    const { starClasses } = useGameDataStore.getState();
    const modded = starClassView("sc_modded_pair", "pc_a_star", "pc_black_hole");
    useGameDataStore.setState({ starClasses: new Map([...starClasses, [modded.key, modded]]) });
    await openBuilder();
    builder().setLayout(PAIR.layout);
    const chips = [...render().matchAll(/class="sb-chip[^"]*"[^>]*>([^<]+)</g)].map((m) => m[1]);
    expect(chips).toEqual(["pc_m_star + pc_k_star", "More sets… (1)"]);

    drawnButton("More sets… (1)").onClick();
    const { picking } = useStarPickerStore.getState();
    if (picking?.kind !== "one") throw new Error("the star picker is not open");
    expect(picking.offer).toEqual({ kind: "sets", keys: ["sc_pair_mk", "sc_modded_pair"] });
    picking.onPick("sc_modded_pair");
    expect(slots()).toEqual(["pc_a_star", "pc_black_hole"]);
  });

  it("says what the map shows by itself: its own stars where a class has them all, else the closest class", async () => {
    mockedIpc.fileStarClass.mockImplementation(([first]) =>
      Promise.resolve(first === "pc_m_star" ? "sc_pair_mk" : "sc_a"),
    );
    await openBuilder();
    const label = "Shows on the galaxy map as";
    const first = () => {
      render();
      const { items } = lastDrawn(({ props }) => props.label === label && "items" in props, label);
      return (items as { label: string }[])[0].label;
    };
    builder().fillStars(["pc_a_star", "pc_m_star"]);
    expect(first()).toBe("…");
    await until(() => expect(first()).toBe("Closest: pc_a_star"));
    builder().fillStars(["pc_m_star", "pc_k_star"]);
    await until(() => expect(first()).toBe("As its own stars"));

    // A class that lists the stars a system may have has none of them for certain.
    const { starClasses } = useGameDataStore.getState();
    const pair = { ...starClasses.get("sc_pair_mk")!, alternatives: true };
    useGameDataStore.setState({ starClasses: new Map([...starClasses, ["sc_pair_mk", pair]]) });
    expect(first()).toMatch(/^Closest: /);
  });

  it("lists the class the stars are filed under until one is chosen, their own class clearing the choice", async () => {
    const { starClasses } = useGameDataStore.getState();
    useGameDataStore.setState({
      starClasses: new Map(
        [...starClasses].map(([k, v]) => [
          k,
          {
            ...v,
            fileable: true,
            modifiers: k === "sc_a" ? [{ key: "slow", name: "Sublight Speed Reduction" }] : [],
          },
        ]),
      ),
    });
    await openBuilder();
    builder().setLayout(PAIR.layout);
    await until(() => expect(useGeneratorStore.getState().filed.size).toBeGreaterThan(0));
    const label = "Shows on the galaxy map as";
    const html = render();
    expect(html).not.toContain("(automatic)");
    expect(html).toMatch(new RegExp(`aria-label="${label}: [^"]*"`));
    const pick = lastDrawn(
      ({ props }) => props.label === label && typeof props.onPick === "function",
      label,
    ) as { items: { key: string }[]; current: { key: string }; onPick(key: string): void };
    expect(pick.items.map((i) => i.key)).toEqual([
      "__own_stars__",
      "sc_a",
      "sc_black_hole",
      "sc_pair_mk",
      "sc_trio",
    ]);
    // A and M are filed under A alone, the class nearest them.
    expect(pick.current).toMatchObject({
      key: "__own_stars__",
      label: "Closest: pc_a_star",
    });
    expect(html).not.toContain("Sublight Speed Reduction");
    expect(pick.items.find((i) => i.key === "sc_a")).toHaveProperty("note");

    pick.onPick("sc_black_hole");
    expect(builder().starClass).toBe("sc_black_hole");
    render();
    const again = lastDrawn(
      ({ props }) => props.label === label && typeof props.onPick === "function",
      label,
    ) as { current: { key: string }; onPick(key: string): void };
    expect(again.current.key).toBe("sc_black_hole");
    again.onPick("sc_a");
    expect(builder().starClass).toBeNull();
    again.onPick("sc_black_hole");
    again.onPick("__own_stars__");
    expect(builder().starClass).toBeNull();
  });

  it("names the map icon's classes by their stars less a shared leading word, the full name kept", async () => {
    const named: [string, string][] = [
      ["pc_a_star", "Class A Star"],
      ["pc_black_hole", "Black Hole"],
      ["pc_m_star", "Class M Star"],
      ["pc_k_star", "Class K Star"],
    ];
    mockedIpc.getStarTypes.mockResolvedValue(
      named.map(([key, name]) => ({ ...starType(key), name })),
    );
    const { starClasses } = useGameDataStore.getState();
    useGameDataStore.setState({
      starClasses: new Map([...starClasses].map(([k, v]) => [k, { ...v, fileable: true }])),
    });
    await openBuilder();
    builder().setLayout(PAIR.layout);
    await until(() => expect(useGeneratorStore.getState().filed.size).toBeGreaterThan(0));
    const label = "Shows on the galaxy map as";
    const html = render();
    const pick = lastDrawn(
      ({ props }) => props.label === label && typeof props.onPick === "function",
      label,
    ) as { items: { key: string; label: string; fullLabel?: string }[] };
    expect(pick.items.slice(1).map((i) => [i.key, i.label])).toEqual([
      ["sc_a", "A Star"],
      ["sc_black_hole", "Black Hole"],
      ["sc_pair_mk", "M Star + K Star"],
      ["sc_trio", "A Star + M Star + K Star"],
    ]);
    expect(pick.items[1].fullLabel).toBe("sc_a");
    expect(html).toContain('<span class="icon-picker-label">M Star</span>');
    expect(html).not.toMatch(/icon-picker-label">Class/);
    expect(html).toContain('aria-label="Star 1: Class M Star" title="Class M Star"');
    expect(html).toContain(
      '<span class="icon-picker-label">M Star</span></span><span class="icon-picker-caret">',
    );
  });

  it("starts a pair from the game's own pair a galaxy draws most", async () => {
    await openBuilder();
    expect(builder().stars).toEqual([]);
    const { starClasses } = useGameDataStore.getState();
    expect(usualStarSet(starClasses, 2)).toEqual(["pc_m_star", "pc_k_star"]);
    expect(render()).toMatch(/aria-label="Star 2: [^"]*(K Star|pc_k_star)"/);
  });

  it("asks which class the stars are filed under each time they change", async () => {
    await openBuilder();
    builder().setLayout(PAIR.layout);
    builder().setStar(1, "pc_black_hole");
    builder().fillStars(["pc_m_star", "pc_k_star"]);
    const asked = mockedIpc.fileStarClass.mock.calls.map(([stars]) => stars);
    expect(asked).toContainEqual(["pc_m_star", "pc_black_hole"]);
    expect(asked).toContainEqual(["pc_m_star", "pc_k_star"]);
    await flush();
    expect(useGeneratorStore.getState().filed.get("pc_m_star+pc_k_star")).toEqual({
      kind: "filed",
      starClass: "sc_a",
    });
  });

  it("adds the system it shows on Place, with no class of its own unless chosen, and planets", async () => {
    await openBuilder();
    builder().setLayout(COMPANION.layout);
    builder().fillStars(["pc_black_hole", "pc_k_star"]);
    submit();
    await until(() => expect(builder().point).toBeNull());

    const [seed, x, y, built, links] = mockedIpc.addBuiltSystem.mock.calls[0];
    expect(mockedIpc.showNewSystems).toHaveBeenCalledExactlyOnceWith(
      seed,
      -50,
      -20,
      {
        kind: "system",
        pick: {
          kind: "built",
          layout: COMPANION.layout,
          stars: ["pc_black_hole", "pc_k_star"],
          star_class: null,
          planets: true,
        },
      },
      false,
    );
    expect([x, y]).toEqual([-50, -20]);
    expect(built).toEqual({
      layout: COMPANION.layout,
      stars: ["pc_black_hole", "pc_k_star"],
      starClass: null,
      planets: true,
    });
    expect(links).toEqual([]);

    await openBuilder();
    builder().setStarClass("sc_black_hole");
    builder().setNoPlanets(true);
    expect(stored.get("sgf.starBuilder.noPlanets")).toBe("true");
    useAddSystemStore.getState().setJoin(true);
    submit();
    await until(() => expect(mockedIpc.addBuiltSystem).toHaveBeenCalledTimes(2));
    const [, , , second, joined] = mockedIpc.addBuiltSystem.mock.calls[1];
    expect(second).toMatchObject({ starClass: "sc_black_hole", planets: false });
    expect(joined).toEqual(linksAt(-50, -20));
    expect(joined.length).toBeGreaterThan(0);
  });

  it("places nothing where the spot is refused, with Place disabled and saying why", async () => {
    await openBuilder({ x: 0, y: 0 });
    render();
    const place = drawnButton("Place") as { disabled?: boolean; title?: string };
    expect(place.disabled).toBe(true);
    expect(place.title).toMatch(/^.+ is already at this point$/);
    submit();
    await flush();
    expect(mockedIpc.addBuiltSystem).not.toHaveBeenCalled();
    expect(builder().point).not.toBeNull();
  });

  it("leaves out a remembered star the install no longer offers", async () => {
    useStarBuilderStore.setState({ layout: PAIR.layout, stars: ["pc_mod_star", "pc_m_star"] });
    await openBuilder();
    const html = render();
    expect(html).toContain('aria-label="Star 1: Named pc_m_star"');
    expect(html).toContain('aria-label="Star 2: Named pc_a_star"');
  });

  it("stays open as it was while the game data is read again, less a map icon that is gone", async () => {
    await openBuilder();
    builder().setLayout(COMPANION.layout);
    builder().fillStars(["pc_black_hole", "pc_k_star"]);
    builder().setStarClass("sc_trio");
    useGameDataStore.setState({ version: 1 });
    expect(render()).toContain('aria-label="Star 1: Named pc_black_hole"');
    expect(render()).toContain('aria-label="Star 2: Named pc_k_star"');
    expect(builder()).toMatchObject({ layout: COMPANION.layout, starClass: "sc_trio" });

    const starClasses = new Map(useGameDataStore.getState().starClasses);
    starClasses.delete("sc_trio");
    useGameDataStore.setState({ version: 2, starClasses });
    submit();
    await until(() => expect(builder().point).toBeNull());
    expect(mockedIpc.addBuiltSystem.mock.calls[0][3]).toMatchObject({
      layout: COMPANION.layout,
      stars: ["pc_black_hole", "pc_k_star"],
      starClass: null,
    });
  });

  it("starts with Join unticked, shared with the Add a system window", async () => {
    expect(useAddSystemStore.getState().join).toBe(false);
    expect(builder().noPlanets).toBe(false);
    await openBuilder();
    useAddSystemStore.getState().setJoin(true);
    expect(stored.get("sgf.special.join")).toBe("true");
  });
});

describe("a stars-only diagram", () => {
  it("draws each star at its place, a distant companion with its path", () => {
    const html = renderToStaticMarkup(
      <StarDiagram
        diagram={COMPANION.diagram}
        stars={["pc_black_hole", "pc_k_star"]}
        size={100}
        starSize={20}
      />,
    );
    const lefts = [
      ...html.matchAll(/class="star-diagram-star" style="left:([\d.]+)px;top:([\d.]+)px/g),
    ];
    expect(lefts.map((m) => [Number(m[1]), Number(m[2])])).toEqual([
      [40, 40],
      [78, 40],
    ]);
    expect(html.match(/class="star-diagram-path"/g)).toHaveLength(1);
  });
});
