import { renderToStaticMarkup } from "react-dom/server";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { countryNode, OPEN_RESULT } from "../../../store/fixture";

vi.mock("../../../api/ipc");
vi.mock("../../../api/events");
vi.mock("../../useTextureUrl", () => ({ useTextureUrl: () => undefined }));
vi.mock("zustand", () => import("../../../test/zustandSnapshot"));

import type { ResourceAmount } from "../../../generated/ResourceAmount";
import type { StrategicResourceView } from "../../../generated/StrategicResourceView";
import { bindStores } from "../../../store/bindStores";
import { useEntityStore } from "../../../store/entityStore";
import { useGameDataStore } from "../../../store/gameDataStore";
import { useInspectorStore, type Entry } from "../../../store/inspectorStore";
import { useResourcePickerStore, type ResourceTarget } from "../../../store/resourcePickerStore";
import { armSession, resetStores } from "../../../store/storeFixture";
import { drawnBy, drawnButton, drawnField, lastDrawn } from "../../../test/drawn";
import { mockedIpc } from "../../../test/ipc";
import { openWith } from "../../../test/session";
import { until } from "../../../test/wait";
import { TextField } from "../../EditField";
import { CountryView } from "./CountryView";
import { RESOURCE_PICKER } from "./ResourcePicker";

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
  useEntityStore.getState().clear();
  useEntityStore.getState().requestStored(EMPIRE.id);
  await until(() => expect(useEntityStore.getState().pending.size).toBe(0));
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
  useEntityStore.getState().clear();
  useGameDataStore.setState({ status: "ready", strategicResources: DEFINED });
  await openWith(OPEN_RESULT, { galaxy: { countries: [EMPIRE] } });
});

describe("an empire's stored resources", () => {
  it("lists the usual resources the install defines after the name, 0 where it has none", async () => {
    const html = await pageWith(HELD);

    expect(html.indexOf("Empire name")).toBeLessThan(html.indexOf("Stored resources"));
    expect(html.indexOf("Stored resources")).toBeLessThan(html.indexOf('aria-label="Flag"'));
    expect(field("Energy Credits")).toMatchObject({ value: 1073.44898, display: "1073.4" });
    expect(field("Minerals")).toMatchObject({ value: 0, display: "0.0" });
    expect(field("Unity").value).toBe(0);
    expect(html).not.toContain('aria-label="Food"');
    expect(html).not.toContain('aria-label="Zro"');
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

    field("Energy Credits").onCommit(1073.44898);
    field("Minerals").onCommit(0);
    field("Unity").onCommit(-12.5);
    await until(() =>
      expect(mockedIpc.applyOp).toHaveBeenLastCalledWith({
        type: "SetStoredResource",
        country: EMPIRE.id,
        resource: "unity",
        amount: -12.5,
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

    expect(field("Energy").value).toBe(1073.44898);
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
    await until(() => expect(useResourcePickerStore.getState().choices).not.toBeNull());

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
