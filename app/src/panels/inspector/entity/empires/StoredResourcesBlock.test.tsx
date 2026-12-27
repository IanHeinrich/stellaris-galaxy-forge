import type { ComponentProps } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { countryNode, OPEN_RESULT } from "../../../../store/fixture";

vi.mock("../../../useTextureUrl", () => ({ useTextureUrl: () => undefined }));
vi.mock("zustand", () => import("../../../../test/zustandSnapshot"));
vi.mock("react", async () => (await import("../../../../test/hookHost")).hostedReact("place"));
vi.mock("./amountColumns", () => ({ useAmountColumns: () => [{ current: null }, 1] }));

import type { ResourceAmount } from "../../../../generated/ResourceAmount";
import type { StrategicResourceView } from "../../../../generated/StrategicResourceView";
import { bindStores } from "../../../../store/bindStores";
import { pagesSettled } from "../../../../store/pages/pageFixture";
import { usePageStore } from "../../../../store/pages/pageStore";
import { useGameDataStore } from "../../../../store/gameDataStore";
import { useInspectorStore, type Entry } from "../../../../store/inspectorStore";
import {
  useResourcePickerStore,
  type ResourceTarget,
} from "../../../../store/empires/resourcePickerStore";
import { armSession, resetStores } from "../../../../store/storeFixture";
import { drawnBy, drawnButton, drawnField, lastDrawn } from "../../../../test/drawn";
import { toggleGroup } from "../../../../test/groups";
import { hookHost } from "../../../../test/hookHost";
import { mockedIpc } from "../../../../test/ipc";
import { openWith } from "../../../../test/session";
import { until } from "../../../../test/wait";
import { TextField } from "../../../EditField";
import { FilterField } from "../../../parts";
import { CountryView } from "./CountryView";
import { RESOURCE_PICKER } from "./ResourcePicker";
import { StoredResourcesBlock } from "./StoredResourcesBlock";

bindStores();

const EMPIRE = countryNode();
const PAGE: Entry = { ref: { kind: "country", id: EMPIRE.id }, label: "Test Empire" };

const define = (
  key: string,
  name: string,
  max: number | null = null,
  source: string | null = null,
): StrategicResourceView => ({ key, name, icon: null, max, source });

/** An install that defines no food, one resource of its own past the eight, and one from a mod. */
const DEFINED = [
  define("energy", "Energy Credits", 25000),
  define("minerals", "Minerals", 15000),
  define("unity", "Unity"),
  define("alloys", "Alloys", 15000),
  define("sr_zro", "Zro", 15000),
  define("dilithium", "Dilithium", 10, "More Resources"),
];

const HELD: ResourceAmount[] = [
  { resource: "energy", amount: 1073.44898 },
  { resource: "alloys", amount: 60000 },
];

function page(): string {
  useInspectorStore.setState({ stack: [PAGE], tab: "overview" });
  return drawnBy(() => renderToStaticMarkup(<CountryView entry={PAGE} />));
}

/** Lands `held` as the read the page asks for when it opens, and draws the page. */
async function pageWith(held: ResourceAmount[] | null): Promise<string> {
  mockedIpc.getStoredResources.mockResolvedValueOnce(held);
  usePageStore.getState().clear();
  usePageStore.getState().request("stored", EMPIRE.id);
  await pagesSettled();
  return page();
}

function field(name: string) {
  const props = drawnField(TextField, name);
  if (props.kind !== "number") throw new Error("a number field");
  return props;
}

/** The target the block hands its picker. */
function pickerTarget(): ResourceTarget {
  const isPicker = (props: Record<string, unknown>) => props.kind === RESOURCE_PICKER;
  return lastDrawn(({ props }) => isPicker(props), "the resource picker").target as ResourceTarget;
}

beforeEach(async () => {
  resetStores();
  armSession();
  usePageStore.getState().clear();
  useGameDataStore.setState({ status: "ready", strategicResources: DEFINED });
  await openWith(OPEN_RESULT, { galaxy: { countries: [EMPIRE] } });
});

describe("an empire's stored resources", () => {
  it("lists the usual resources the install defines after the name, 0 where it has none", async () => {
    const html = await pageWith(HELD);

    expect(html.indexOf("Edit name")).toBeLessThan(html.indexOf("Stored resources"));
    expect(html.indexOf("Stored resources")).toBeLessThan(html.indexOf("Script flags"));
    expect(field("Energy Credits")).toMatchObject({ value: 1073 });
    expect(field("Minerals")).toMatchObject({ value: 0 });
    expect(field("Unity").value).toBe(0);
    expect(html).not.toContain('aria-label="Food"');
    expect(html).not.toContain('aria-label="Zro"');
  });

  it("shows eight in one column, the rest behind a button, and one added past them", async () => {
    const ten = Array.from({ length: 10 }, (_, i) => define(`sr_${i}`, `Crystal ${i}`));
    useGameDataStore.setState({ strategicResources: [...ten, define("sr_x", "Zro")] });
    const draw = await blockWith(ten.map((def) => ({ resource: def.key, amount: 1 })));
    let html = draw();
    expect(html).toContain("Show 2 more");
    expect(html).toContain('aria-label="Crystal 7"');
    expect(html).not.toContain('aria-label="Crystal 8"');

    pickerTarget().choose("sr_x");
    html = draw();
    expect(html).toContain('aria-label="Crystal 8"');
    expect(field("Zro").autoFocus).toBe(true);
    expect(html).toContain("Show fewer");
  });

  it("says once, at its foot, what the game does with amounts over the base limit", async () => {
    const over = /Some amounts are over the base limit/g;
    const html = await pageWith([
      { resource: "energy", amount: 25001 },
      { resource: "alloys", amount: 60000 },
    ]);
    expect(html.match(over)).toHaveLength(1);
    expect(html.indexOf("Add resource")).toBeLessThan(html.search(over));

    const within = await pageWith([
      { resource: "energy", amount: 25000 },
      { resource: "unity", amount: 900000 },
    ]);
    expect(within).not.toMatch(over);
  });

  it("sends the amount typed with the resources defined before it, and nothing unchanged", async () => {
    await pageWith(HELD);

    field("Energy Credits").onCommit(1073);
    field("Minerals").onCommit(0);
    field("Unity").onCommit(-12.6);
    await until(() =>
      expect(mockedIpc.applyOp).toHaveBeenLastCalledWith({
        type: "SetStoredResource",
        country: EMPIRE.id,
        resource: "unity",
        amount: -13,
        after: ["energy", "minerals"],
      }),
    );
    expect(mockedIpc.applyOp).toHaveBeenCalledTimes(1);
  });

  it("has no block for a country that keeps none", async () => {
    expect(await pageWith(null)).not.toContain("Stored resources");
  });

  it("names what the empire holds by its key without game data", async () => {
    useGameDataStore.setState({ status: "idle", strategicResources: [] });
    const html = await pageWith([...HELD, { resource: "sr_dark_matter", amount: 3 }]);

    expect(field("Energy").value).toBe(1073);
    expect(field("Dark Matter").value).toBe(3);
    expect(html).not.toContain('aria-label="Minerals"');
    expect(html).not.toContain("over the base limit");
    expect(drawnButton("+ Add resource…").disabled).toBe(true);
  });
});

describe("the Add resource picker", () => {
  it("offers the resources without a row, a mod's under its name, and writes nothing", async () => {
    mockedIpc.getStrategicResources.mockResolvedValue(DEFINED);
    await pageWith(HELD);
    const choose = vi.fn<(resource: string) => void>();
    useResourcePickerStore.getState().open({ ...pickerTarget(), choose });
    await until(() => expect(useResourcePickerStore.getState().choices.kind).toBe("ready"));

    const html = page();
    expect(html).toContain("Stellaris · 1");
    expect(html).toContain("More Resources · 1");
    expect(html.indexOf('aria-label="Add Zro"')).toBeLessThan(
      html.indexOf('aria-label="Add Dilithium"'),
    );
    expect(html).not.toContain('aria-label="Add Minerals"');
    expect(html).not.toContain("No effect");

    drawnButton("Add Zro").onClick();
    expect(useResourcePickerStore.getState().target).toBeNull();
    expect(choose).toHaveBeenCalledWith("sr_zro");
    expect(mockedIpc.applyOp).not.toHaveBeenCalled();
  });
});

const MODDED = [...DEFINED, define("aether", "Aether", null, "Arcana")];

/** The block alone, keeping its state from one draw to the next, with `held` already read. */
async function blockWith(held: ResourceAmount[]) {
  await pageWith(held);
  const host = hookHost(() =>
    drawnBy(() => renderToStaticMarkup(<StoredResourcesBlock country={EMPIRE.id} />)),
  );
  return host.render;
}

function filterBy(query: string) {
  const filter = lastDrawn((el) => el.type === FilterField, "the filter");
  (filter as ComponentProps<typeof FilterField>).onChange(query);
}

const many = Array.from({ length: 10 }, (_, i) => define(`ore_${i}`, `Ore ${i}`, null, "Ores"));
const manyHeld = many.map((def) => ({ resource: def.key, amount: 1 }));

describe("resources from mods", () => {
  beforeEach(() => useGameDataStore.setState({ strategicResources: MODDED }));

  it("are folded under the base game's", async () => {
    const draw = await blockWith([...HELD, { resource: "dilithium", amount: 2 }]);
    const html = draw();
    expect(html).toContain('aria-label="Minerals"');
    expect(html).toContain("From mods");
    expect(html).not.toContain('aria-label="Dilithium"');
    expect(html.indexOf('aria-label="Alloys"')).toBeLessThan(html.indexOf("From mods"));
    expect(html.indexOf("From mods")).toBeLessThan(html.indexOf("Add resource"));
  });

  it("stand under each mod's name, unknown ones last, with no filter for a few", async () => {
    const draw = await blockWith([
      { resource: "dilithium", amount: 11 },
      { resource: "aether", amount: 1 },
      { resource: "sr_gone", amount: 1 },
    ]);
    expect(draw()).toContain("over the base limit");
    toggleGroup("country.mod_resources");
    const html = draw();
    const order = ["Arcana · 1", "More Resources · 1", "Not in your game data · 1"].map((title) =>
      html.indexOf(title),
    );
    expect(order).not.toContain(-1);
    expect(order).toEqual([...order].sort((a, b) => a - b));
    expect(html).not.toContain('type="search"');
  });

  it("have no fold where the empire has none", async () => {
    expect((await blockWith(HELD))()).not.toContain("From mods");
  });

  it("open the fold when one is added, its field focused", async () => {
    const draw = await blockWith(HELD);
    draw();
    pickerTarget().choose("dilithium");
    expect(draw()).toContain("More Resources · 1");
    expect(field("Dilithium").autoFocus).toBe(true);

    field("Dilithium").onDone?.();
    draw();
    expect(field("Dilithium").autoFocus).toBe(false);
  });

  it("leave the fold shut when a base resource is added", async () => {
    const draw = await blockWith([...HELD, { resource: "dilithium", amount: 2 }]);
    draw();
    pickerTarget().choose("sr_zro");
    const html = draw();
    expect(html).toContain('aria-label="Zro"');
    expect(html).not.toContain('aria-label="Dilithium"');
  });

  it("have no filter below ten", async () => {
    useGameDataStore.setState({ strategicResources: many });
    const draw = await blockWith(manyHeld.slice(1));
    draw();
    toggleGroup("country.mod_resources");
    const html = draw();
    expect(html).toContain('aria-label="Ore 8"');
    expect(html).toContain("Show 1 more");
    expect(html).not.toContain('type="search"');
  });

  it("narrow to the filter when there are many, and clear it for an added one", async () => {
    useGameDataStore.setState({ strategicResources: [...MODDED, ...many] });
    const draw = await blockWith(manyHeld);
    draw();
    toggleGroup("country.mod_resources");
    draw();
    filterBy("ore 7");
    let html = draw();
    expect(html).toContain('aria-label="Ore 7"');
    expect(html).not.toContain('aria-label="Ore 8"');

    filterBy("nothing");
    expect(draw()).toContain("No resource matches");

    pickerTarget().choose("dilithium");
    html = draw();
    expect(html).toContain('aria-label="Dilithium"');
    expect(html).toContain('aria-label="Ore 6"');
  });
});
