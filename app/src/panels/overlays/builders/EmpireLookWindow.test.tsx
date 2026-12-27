import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("react", async () => (await import("../../../test/hookHost")).hostedReact("place"));
vi.mock("zustand", () => import("../../../test/zustandSnapshot"));
vi.mock("../../useTextureUrl", () => ({
  useTextureUrl: (keys: readonly string[]) => (keys.length === 0 ? undefined : `tex:${keys[0]}`),
  useFirstMakeable: (keys: readonly string[]) => (keys.length === 0 ? -1 : 0),
}));
vi.mock("../../../map/still/StillCanvas", () => ({ StillCanvas: () => null }));

import { renderToStaticMarkup } from "react-dom/server";
import type { CountryNode } from "../../../generated/CountryNode";
import { bindStores } from "../../../store/bindStores";
import { countryNode, editResult, OPEN_RESULT } from "../../../store/fixture";
import { useFileSessionStore } from "../../../store/fileSessionStore";
import { useGalaxyStore } from "../../../store/galaxyStore";
import { useGameDataStore } from "../../../store/gameDataStore";
import { type Entry, useInspectorStore } from "../../../store/inspectorStore";
import { useEmpireLookStore } from "../../../store/pickers/empireLookStore";
import { templateKey } from "../../../lib/names";
import { armSession, resetStores } from "../../../store/storeFixture";
import type { GalaxySample } from "../../../map/still/SampleGalaxy";
import { StillCanvas } from "../../../map/still/StillCanvas";
import { drawnBy, drawnButton, drawnCheckbox, lastDrawn } from "../../../test/drawn";
import { flush } from "../../../test/flush";
import { hookHost } from "../../../test/hookHost";
import { mockedIpc } from "../../../test/ipc";
import { openWith } from "../../../test/session";
import { until } from "../../../test/wait";
import { CountryView } from "../../inspector/entity/empires/CountryView";
import { EmpireLookWindow } from "./EmpireLookWindow";

bindStores();

const colour = (name: string, map: string, flag: string) => ({ name, map, flag, ship: map });
const PALETTE = [
  colour("intense_red", "#e02020", "#c01010"),
  colour("light_pink", "#f0b0c0", "#d090a0"),
  colour("dark_teal", "#104848", "#0c3c3c"),
];
const FLAG_PARTS = {
  emblems: [
    {
      name: "pointy",
      files: [
        { file: "flag_pointy_2.dds", source: null },
        { file: "flag_pointy_03.dds", source: null },
      ],
    },
    { name: "extra_shapes", files: [{ file: "star.dds", source: "More Flags" }] },
    { name: "blocky", files: [{ file: "flag_blocky_1.dds", source: null }] },
  ],
  backgrounds: [
    { file: "00_solid.dds", source: null },
    { file: "flag_BG_12.dds", source: null },
  ],
};
/** An empire of a 4.5 save whose map uses the flag's two colours. */
const EMPIRE = countryNode({
  colors: ["intense_red", "light_pink", "intense_red", "light_pink"],
  painted_border: "intense_red",
  painted_fill: "light_pink",
  has_map_colors: true,
  flag_icon: { category: "pointy", file: "flag_pointy_2.dds" },
  flag_background: { category: "backgrounds", file: "00_solid.dds" },
});
/** The palette of an empire whose map fill is its flag's third colour. */
const THREE_COLOURS = new Map(
  [
    colour("dark_brown", "#6b4428", "#3a2617"),
    colour("green", "#2e6629", "#2e6629"),
    colour("black", "#1b1b1b", "#1b1b1b"),
  ].map((c) => [c.name, c]),
);
/** The same with a map border and fill of its own. */
const OWN_COLOURS: CountryNode = {
  ...EMPIRE,
  colors: ["intense_red", "light_pink", "light_pink", "dark_teal"],
  use_map_color: true,
  border_color: "light_pink",
  fill_color: "dark_teal",
  painted_border: "light_pink",
  painted_fill: "dark_teal",
};
const setFlag = (change: object) => ({
  type: "SetEmpireFlag",
  country: EMPIRE.id,
  flag: {
    icon_category: "pointy",
    icon_file: "flag_pointy_2.dds",
    background: "00_solid.dds",
    primary: "intense_red",
    secondary: "light_pink",
    ...change,
  },
});
const setMap = (colors: object | null) => ({
  type: "SetEmpireMapColors",
  country: EMPIRE.id,
  colors,
});

beforeEach(() => {
  vi.clearAllMocks();
  resetStores();
  vi.stubGlobal(
    "ResizeObserver",
    class {
      observe = () => undefined;
      disconnect = () => undefined;
    },
  );
  armSession();
  vi.stubGlobal("document", {
    getElementById: () => null,
    addEventListener: () => undefined,
    removeEventListener: () => undefined,
  });
  useGameDataStore.setState({
    status: "ready",
    mapColors: new Map(PALETTE.map((c) => [c.name, c])),
    mapColorSource: null,
    flagParts: FLAG_PARTS,
  });
  mockedIpc.applyOp.mockResolvedValue(editResult());
});

/** `country`'s page with the window opened from its button, drawn again with what was pressed since. */
async function opened(country: CountryNode = EMPIRE): Promise<() => string> {
  await openWith(OPEN_RESULT, { galaxy: { countries: [country] } });
  const entry: Entry = { ref: { kind: "country", id: country.id }, label: "Test Empire" };
  useInspectorStore.setState({ stack: [entry], tab: "overview" });
  const both = (
    <>
      <CountryView entry={entry} />
      <EmpireLookWindow />
    </>
  );
  const host = hookHost(() => drawnBy(() => renderToStaticMarkup(both)));
  host.render();
  drawnButton("Edit name, flag and colours").onClick();
  host.render();
  return () => host.render();
}

/** The page and window once a choice has rested. */
async function rested(draw: () => string): Promise<string> {
  draw();
  await new Promise((resolve) => setTimeout(resolve, 120));
  return draw();
}

const list = (label: string) =>
  lastDrawn(
    ({ props }) => props.role === "listbox" && props["aria-label"] === label,
    `the ${label} list`,
  ) as { onKeyDown(e: object): void };
const choose = (label: string) =>
  (
    lastDrawn(({ type, props }) => type === "li" && props.title === label, label) as {
      onClick(): void;
    }
  ).onClick();
const press = (title: string) =>
  (
    lastDrawn(({ props }) => props.role === "radio" && props.title === title, title) as {
      onClick(): void;
    }
  ).onClick();
const type = (name: string) =>
  (
    lastDrawn(({ props }) => props["aria-label"] === "Empire name", "the name") as {
      onChange(e: object): void;
    }
  ).onChange({ currentTarget: { value: name } });
const independent = (checked: boolean) =>
  (drawnCheckbox().onChange as (e: object) => void)({ currentTarget: { checked } });
const submit = () =>
  (
    lastDrawn(({ type: tag }) => tag === "form", "the window's form") as {
      onSubmit(e: object): void;
    }
  ).onSubmit({ preventDefault: () => undefined });
/** What the borders in the window are drawn from, near then far. */
const samples = () =>
  (["near", "far"] as const).map((_, i) => {
    const label = [
      "The empire's border on the map, zoomed in",
      "The empire's territory on the map, zoomed out",
    ][i];
    const drawn = lastDrawn(
      ({ type: tag, props }) => tag === StillCanvas && props.label === label,
      label,
    );
    return drawn.subject as GalaxySample;
  });
const tilesIn = (html: string, label: string) => {
  const from = html.indexOf(`role="listbox" aria-label="${label}"`);
  const to = html.indexOf('role="listbox"', from + 20);
  return [...html.slice(from, to < 0 ? undefined : to).matchAll(/<li [^>]*title="([^"]*)"/g)].map(
    ([, title]) => title,
  );
};
const headings = (html: string) => [...html.matchAll(/<h2>([^<]*)<\/h2>/g)].map(([, h]) => h);
/** The colours the map takes from the flag, each with its swatch. */
const painted = (html: string) =>
  [
    ...html.matchAll(
      /<span class="look-swatch" style="background:([^"]*)"><\/span>([^<]*: [^<]*)</g,
    ),
  ].map(([, color, said]) => `${said} ${color}`);
const flag = (html: string) => /class="empire-flag"><img src="tex:([^"]*)"/.exec(html)?.[1];

describe("the window for an empire's name, flag and colours", () => {
  it("shows every choice in words, with the flag and both borders beside them", async () => {
    const draw = await opened();
    const html = draw();
    expect(html).toMatch(
      /role="dialog" aria-modal="true" aria-label="Edit name, flag and colours · Test Empire"/,
    );
    expect(headings(html).slice(-3)).toEqual([
      "Emblem · Pointy 2",
      "Background · Solid",
      "Colours · Flag primary: Intense Red",
    ]);
    expect(tilesIn(html, "Emblem")).toEqual(["Blocky 1", "Pointy 2", "Pointy 3", "Star"]);
    expect(tilesIn(html, "Background")).toEqual(["Solid", "Background 12"]);
    expect(tilesIn(html, "Flag primary")).toEqual(["Intense Red", "Light Pink", "Dark Teal"]);
    expect(html).not.toContain(".dds<");
    expect(flag(html)).toBe(
      "empire_flag:00_solid.dds:pointy/flag_pointy_2.dds:intense_red,light_pink,intense_red,light_pink:px420",
    );
    expect(html).toContain("The map uses the flag&#x27;s colours.");
    for (const { over } of samples()) {
      expect(over?.table?.get(1)).toMatchObject({
        label: "Test Empire",
        colors: { outline: 0xe02020, fill: 0xf0b0c0 },
      });
    }
    expect(drawnButton("Save changes").disabled).toBe(true);
    submit();
    await flush();
    expect(mockedIpc.applyOp).not.toHaveBeenCalled();
  });

  it("shows the choices at once, and saves them as one edit", async () => {
    const draw = await opened();
    type(" Kel ");
    draw();
    choose("Star");
    draw();
    choose("Background 12");
    draw();
    choose("Dark Teal");
    const html = await rested(draw);
    expect(flag(html)).toBe(
      "empire_flag:flag_BG_12.dds:extra_shapes/star.dds:dark_teal,light_pink,dark_teal,light_pink:px420",
    );
    expect(html).toContain("The save needs More Flags to show this flag.");
    for (const { over } of samples()) {
      expect(over?.table?.get(1)).toMatchObject({
        label: "Kel",
        colors: { outline: 0x104848, fill: 0xf0b0c0 },
        country: { flag_icon: { category: "extra_shapes", file: "star.dds" } },
      });
    }
    expect(mockedIpc.applyOp).not.toHaveBeenCalled();

    submit();
    await until(() => expect(useEmpireLookStore.getState().country).toBeNull());
    expect(mockedIpc.applyOp.mock.calls).toEqual([
      [
        {
          type: "Batch",
          description: {
            key: "ops.renamed_empire_and_changed_look",
            args: { empire: "Test Empire", name: "Kel" },
          },
          ops: [
            { type: "RenameEmpire", country: EMPIRE.id, name: "Kel" },
            setFlag({
              icon_category: "extra_shapes",
              icon_file: "star.dds",
              background: "flag_BG_12.dds",
              primary: "dark_teal",
            }),
          ],
        },
      ],
    ]);
  });

  it("gives the map colours of its own, starting from those it shows", async () => {
    const draw = await opened();
    independent(true);
    expect(headings(draw()).at(-1)).toBe("Colours · Map border: Intense Red");
    press("The colour the empire's territory is filled with on the map");
    draw();
    choose("Dark Teal");
    draw();
    submit();
    await until(() =>
      expect(mockedIpc.applyOp).toHaveBeenLastCalledWith(
        setMap({ border: "intense_red", fill: "dark_teal" }),
      ),
    );
  });

  it("starts the map fill from the flag colour the map fills with", async () => {
    useGameDataStore.setState({ mapColors: THREE_COLOURS });
    const draw = await opened({
      ...EMPIRE,
      colors: ["dark_brown", "green", "black"],
      painted_border: "dark_brown",
      painted_fill: "green",
    });
    const before = samples()[0].over?.table?.get(1)?.colors;
    independent(true);
    draw();
    press("The colour the empire's territory is filled with on the map");
    expect(headings(await rested(draw)).at(-1)).toBe("Colours · Map fill: Black");
    expect(samples()[0].over?.table?.get(1)?.colors).toEqual(before);
    submit();
    await until(() =>
      expect(mockedIpc.applyOp).toHaveBeenLastCalledWith(
        setMap({ border: "dark_brown", fill: "black" }),
      ),
    );
  });

  it("says which of the flag's colours the map's border and fill take", async () => {
    useGameDataStore.setState({ mapColors: THREE_COLOURS });
    const draw = await opened({
      ...EMPIRE,
      colors: ["dark_brown", "green", "black"],
      painted_border: "dark_brown",
      painted_fill: "green",
      has_map_colors: false,
    });
    const html = draw();
    expect(html).toContain("The map uses the flag&#x27;s colours.");
    expect(painted(html)).toEqual(["Map border: Dark Brown #6b4428", "Map fill: Black #1b1b1b"]);
    choose("Black");
    expect(painted(draw())).toEqual(["Map border: Black #1b1b1b", "Map fill: Green #2e6629"]);
  });

  it("lists none of them while the map has colours of its own", async () => {
    const html = (await opened(OWN_COLOURS))();
    expect(html).not.toContain("The map uses the flag");
    expect(painted(html)).toEqual([]);
  });

  it("starts in the name, and keeps the saved name in its title", async () => {
    const draw = await opened();
    const field = lastDrawn(({ props }) => props["aria-label"] === "Empire name", "the name");
    expect(field.autoFocus).toBe(true);
    type("Kel");
    expect(draw()).toContain("<h1>Edit name, flag and colours · Test Empire</h1>");
  });

  it("names a colour as the game does, and in words of its own where the game has no name", async () => {
    const [red, ...rest] = PALETTE;
    const named = [{ ...red, label: "Contingency Red" }, ...rest];
    useGameDataStore.setState({ mapColors: new Map(named.map((c) => [c.name, c])) });
    const html = (await opened())();
    expect(headings(html).at(-1)).toBe("Colours · Flag primary: Contingency Red");
    expect(tilesIn(html, "Flag primary")).toEqual(["Contingency Red", "Light Pink", "Dark Teal"]);
  });

  it("goes back to the flag's colours on the map", async () => {
    const draw = await opened(OWN_COLOURS);
    independent(false);
    draw();
    submit();
    await until(() => expect(mockedIpc.applyOp).toHaveBeenLastCalledWith(setMap(null)));
  });

  it("won't save a blank name, or a choice put back", async () => {
    const draw = await opened();
    type("  ");
    draw();
    expect(drawnButton("Save changes")).toMatchObject({
      disabled: true,
      title: "Type a name for the empire",
    });
    type("Test Empire");
    draw();
    choose("Star");
    draw();
    expect(drawnButton("Save changes").disabled).toBe(false);
    choose("Pointy 2");
    draw();
    expect(drawnButton("Save changes")).toMatchObject({
      disabled: true,
      title: "Nothing has changed yet",
    });
  });

  it("shows an edit made meanwhile, and saves only what was chosen over it", async () => {
    const draw = await opened();
    choose("Star");
    draw();
    const edited = { ...EMPIRE, colors: ["dark_teal", "light_pink", "dark_teal", "light_pink"] };
    useGalaxyStore.setState({ countries: new Map([[EMPIRE.id, edited]]) });
    expect(headings(draw()).at(-1)).toBe("Colours · Flag primary: Dark Teal");
    submit();
    await until(() =>
      expect(mockedIpc.applyOp).toHaveBeenLastCalledWith(
        setFlag({ icon_category: "extra_shapes", icon_file: "star.dds", primary: "dark_teal" }),
      ),
    );
  });

  it("stays open with the choices where the edit is refused, and closes on Cancel", async () => {
    const draw = await opened();
    mockedIpc.applyOp.mockRejectedValue(new Error("refused"));
    choose("Star");
    draw();
    submit();
    await until(() => expect(useFileSessionStore.getState().error).not.toBeNull());
    await flush();
    expect(headings(draw())).toContain("Emblem · Star");
    expect(drawnButton("Save changes").disabled).toBe(false);
    drawnButton("Cancel").onClick();
    expect(draw()).not.toContain('role="dialog"');
  });

  it("closes once the empire or the document is gone", async () => {
    const draw = await opened();
    useGalaxyStore.setState({ countries: new Map() });
    draw();
    expect(useEmpireLookStore.getState().country).toBeNull();

    await opened();
    await openWith(OPEN_RESULT, { galaxy: { countries: [EMPIRE] } });
    expect(useEmpireLookStore.getState().country).toBeNull();
  });

  it("chooses with the arrow keys and saves with Enter", async () => {
    const draw = await opened();
    const key = (name: string, more = {}) => ({
      key: name,
      preventDefault: vi.fn(),
      stopPropagation: vi.fn(),
      ...more,
    });
    list("Emblem").onKeyDown(key("ArrowRight"));
    expect(headings(draw())).toContain("Emblem · Pointy 3");
    list("Flag primary").onKeyDown(key("End"));
    expect(headings(draw())).toContain("Colours · Flag primary: Dark Teal");
    const requestSubmit = vi.fn();
    list("Emblem").onKeyDown(
      key("Enter", { currentTarget: { closest: () => ({ requestSubmit }) } }),
    );
    expect(requestSubmit).toHaveBeenCalledOnce();
  });

  it("narrows the emblems to a category, and says which mod one is from", async () => {
    const draw = await opened();
    const { choices, onChange } = lastDrawn(
      ({ props }) => props.label === "Emblem category",
      "the category",
    ) as { choices: { value: string; text: string }[]; onChange(value: string): void };
    expect(choices.map(({ text }) => text)).toEqual([
      "All (4)",
      "Blocky (1)",
      "Pointy (2)",
      "Extra Shapes (1), from More Flags",
    ]);
    onChange("pointy");
    expect(tilesIn(draw(), "Emblem")).toEqual(["Pointy 2", "Pointy 3"]);
  });

  it("keeps an emblem and a colour the install lacks on offer", async () => {
    const draw = await opened({
      ...EMPIRE,
      colors: ["mod_red", "light_pink"],
      flag_icon: { category: "gone_mod", file: "odd.dds" },
    });
    choose("Star");
    draw();
    choose("Dark Teal");
    const html = draw();
    expect(tilesIn(html, "Emblem")[0]).toBe("Odd");
    expect(tilesIn(html, "Flag primary")[0]).toBe("unknown: mod_red");
  });
});

describe("an empire that can't take every change", () => {
  it("keeps its map colours off in a save older than 4.5", async () => {
    const draw = await opened({
      ...EMPIRE,
      colors: EMPIRE.colors.slice(0, 2),
      has_map_colors: false,
    });
    expect(draw()).toContain("Map colours need a Stellaris 4.5 save");
    expect(drawnCheckbox().disabled).toBe(true);
    choose("Dark Teal");
    draw();
    submit();
    await until(() =>
      expect(mockedIpc.applyOp).toHaveBeenLastCalledWith(setFlag({ primary: "dark_teal" })),
    );
  });

  it("changes the name and the map colours without a complete flag", async () => {
    const draw = await opened({ ...OWN_COLOURS, flag_icon: null });
    const html = draw();
    expect(html).toContain("The save has no complete flag for this empire");
    expect(headings(html).at(-1)).toBe("Colours · Map border: Light Pink");
    choose("Dark Teal");
    draw();
    submit();
    await until(() =>
      expect(mockedIpc.applyOp).toHaveBeenLastCalledWith(
        setMap({ border: "dark_teal", fill: "dark_teal" }),
      ),
    );
  });

  it("changes the name alone until game data is loaded", async () => {
    useGameDataStore.setState({
      flagParts: { emblems: [], backgrounds: [] },
      mapColors: new Map(),
    });
    const draw = await opened();
    expect(draw()).toContain("Load game data to change the flag.");
    type("Kel");
    draw();
    submit();
    await until(() =>
      expect(mockedIpc.applyOp).toHaveBeenLastCalledWith({
        type: "RenameEmpire",
        country: EMPIRE.id,
        name: "Kel",
      }),
    );
  });

  it("changes the flag of an empire whose name isn't here yet, or couldn't be read", async () => {
    const key = "EMPIRE_NAME_FORMAT";
    const name = {
      key,
      literal: false,
      variables: [{ name: "1", value: { key: "NAME_Kel", literal: false, variables: [] } }],
    };
    const unread = { ...EMPIRE, name, name_key: key };
    const draw = await opened(unread);
    useGameDataStore.setState({ requestName: vi.fn(), problems: new Map() });
    draw();
    const typed = () =>
      lastDrawn(({ props }) => props["aria-label"] === "Empire name", "the name") as {
        value: string;
        placeholder: string;
      };
    expect(typed()).toMatchObject({ value: "", placeholder: "" });
    choose("Star");
    draw();
    expect(drawnButton("Save changes").disabled).toBe(false);

    useGameDataStore.setState({
      names: new Map(),
      problems: new Map([["names", { message: "gone", keys: new Set([templateKey(name)]) }]]),
    });
    await rested(draw);
    expect(typed()).toMatchObject({ value: "", placeholder: `country #${EMPIRE.id}` });
    expect(samples()[0].over?.table?.get(1)?.label).toBe(`country #${EMPIRE.id}`);
    submit();
    await until(() =>
      expect(mockedIpc.applyOp).toHaveBeenLastCalledWith(
        setFlag({ icon_category: "extra_shapes", icon_file: "star.dds" }),
      ),
    );
  });

  it("shows the colours without letting them change until game data is loaded", async () => {
    useGameDataStore.setState({
      flagParts: { emblems: [], backgrounds: [] },
      mapColors: new Map(),
    });
    const html = (await opened(OWN_COLOURS))();
    expect(html).not.toContain("unknown:");
    expect(html).not.toContain('role="radio"');
    for (const said of [
      "Flag primary: Intense Red",
      "Flag secondary: Light Pink",
      "Map border: Light Pink",
      "Map fill: Dark Teal",
      "Load game data to pick from the game&#x27;s palette.",
    ]) {
      expect(html).toContain(said);
    }
    expect(drawnCheckbox().disabled).toBe(true);
  });

  it("opens for an empire with no systems", async () => {
    const draw = await opened({ ...EMPIRE, system_count: 0, capital_system: null });
    expect(headings(draw())).toContain("Emblem · Pointy 2");
    expect(samples()).toHaveLength(2);
  });

  it("names the mod the palette is from, and that the save needs it", async () => {
    useGameDataStore.setState({ mapColorSource: "More Colours" });
    const html = (await opened())();
    expect(html).toContain("Palette: More Colours");
    expect(html).toContain("The save needs this mod to show these colours.");
  });
});
