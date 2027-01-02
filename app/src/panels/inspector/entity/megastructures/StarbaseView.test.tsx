import { renderToStaticMarkup } from "react-dom/server";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../../../useTextureUrl", () => ({ useTextureUrl: () => undefined }));
vi.mock("zustand", () => import("../../../../test/zustandSnapshot"));

import type { Fact } from "../../../../generated/Fact";
import { bindStores } from "../../../../store/bindStores";
import { entityView, fact } from "../../../../store/fixture";
import { useGameDataStore } from "../../../../store/gameDataStore";
import { useInspectorStore } from "../../../../store/inspectorStore";
import { holdPage } from "../../../../store/pages/pageFixture";
import { usePageStore } from "../../../../store/pages/pageStore";
import { name, starbaseLevelView } from "../../../../test/builders";
import { shown } from "../../../../test/elements";
import { open, resetStores, SYSTEM } from "../../inspectorFixture";
import { INSPECTOR_VIEWS } from "../views";

bindStores();

const [STARBASE, STATION] = [94, 1207];

const said = (text: string) => fact("", text).value;

/** The fact the core sends under the message key `label`. */
const sent = (label: string, value: string, path: string[] | null = [label]): Fact => ({
  ...fact(label, value),
  label: { key: `core.field.${label}`, args: {} } as Fact["label"],
  path,
});

/** What the core reads of a starbase, the station's own name and hull with no path. */
const OVERVIEW: Fact[] = [
  sent("level", "starbase_level_starhold"),
  sent("type", "sshipyard"),
  sent("name", "STARBASE_STATION_NAME_FORMAT_NON_PRIMARY", null),
  sent("hull", "10000 / 25000", null),
  { ...sent("station", String(STATION)), link: { kind: "ship", id: STATION } },
  sent("shipyard", "yes", ["modules"]),
  sent("construction", "starbase_shipyard", ["construction_type"]),
  sent("build_queue", "94"),
  sent("shipyard_queue", "95", ["shipyard_build_queue"]),
];

function render(): string {
  const entry = {
    ref: { kind: "starbase" as const, system: SYSTEM, id: STARBASE },
    label: "Ossa Station",
  };
  useInspectorStore.setState({ stack: [entry], tab: "overview" });
  const Page = INSPECTOR_VIEWS.starbase.component;
  return renderToStaticMarkup(<Page entry={entry} />);
}

/** Lands the station ship's own page, which names it. */
function landStation(): void {
  const addr = { kind: "ship" as const, id: STATION };
  const view = entityView("ship", {
    addr,
    name: name("Ossa Station"),
    label: said("Ossa Station"),
  });
  holdPage("view", { addr, path: view.path }, view);
}

afterEach(() => {
  vi.useRealTimers();
});

beforeEach(async () => {
  vi.useFakeTimers();
  vi.clearAllMocks();
  resetStores();
  usePageStore.setState({ held: new Map() });
  await open("save");
  const addr = { kind: "starbase" as const, id: STARBASE };
  const view = entityView("starbase", { addr, overview: OVERVIEW });
  holdPage("view", { addr, path: view.path }, view);
});

describe("a starbase's page", () => {
  it("reads its level, type, hull and station in words, and leaves out what only holds an id", () => {
    landStation();
    const text = shown(render());
    expect(text).toContain("Level Starhold Type Shipyard");
    expect(text).toContain("Hull 10,000 / 25,000 Station Ossa Station ›");
    expect(text, "its type says so").not.toContain("Shipyard yes");
    expect(text).not.toMatch(/starbase_|sshipyard|STARBASE_|1207|95/);
    expect(text).not.toMatch(/queue|Construction/i);
  });

  it("says that a starbase of another type has a shipyard", () => {
    const addr = { kind: "starbase" as const, id: STARBASE };
    const overview = OVERVIEW.map((f) =>
      f.label.key === ("core.field.type" as string) ? sent("type", "strade_hub") : f,
    );
    const view = entityView("starbase", { addr, overview });
    holdPage("view", { addr, path: view.path }, view);
    expect(shown(render())).toMatch(/Type Trade Hub .*Shipyard yes/);
  });

  it("uses the game's own names where it has them", () => {
    const level = starbaseLevelView("starbase_level_starhold", { ship_size: "starbase_starhold" });
    useGameDataStore.setState({
      status: "ready",
      starbaseLevels: new Map([[level.key, level]]),
      names: new Map([
        ["starbase_starhold", "Sternenfeste"],
        ["sshipyard", "Werft"],
      ]),
    });
    expect(shown(render())).toContain("Level Sternenfeste Type Werft");
  });

  it("leaves the station's place empty until its name is read", () => {
    expect(shown(render())).toMatch(/Station$/);
    expect(render()).not.toContain(String(STATION));
  });
});
