import { renderToStaticMarkup } from "react-dom/server";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { EmpirePrecursors } from "../../../generated/EmpirePrecursors";
import type { HeldPrecursor } from "../../../generated/HeldPrecursor";
import type { PrecursorPlanetChoice } from "../../../generated/PrecursorPlanetChoice";
import type { TakenPrecursor } from "../../../generated/TakenPrecursor";
import type { SystemNode } from "../../../generated/SystemNode";
import { editResult, OPEN_RESULT, SYSTEMS } from "../../../store/fixture";
import { countryNode, name } from "../../../test/builders";

vi.mock("../../../api/ipc");
vi.mock("../../../api/events");
vi.mock("../../useTextureUrl", () => ({ useTextureUrl: () => undefined }));
vi.mock("zustand", () => import("../../../test/zustandSnapshot"));

import {
  OTHER_REASON,
  placeHint,
  PLANETS_FAILED,
  PROGRESSED_REASON,
  READING_PLANETS,
} from "../../../lib/empirePrecursors";
import { bindStores } from "../../../store/bindStores";
import { planetsKey, useEmpirePrecursorStore } from "../../../store/empirePrecursorStore";
import { useGameDataStore } from "../../../store/gameDataStore";
import { useInspectorStore, type Entry } from "../../../store/inspectorStore";
import { armSession, resetStores } from "../../../store/storeFixture";
import { drawnBy, drawnButton, drawnField } from "../../../test/drawn";
import { mockedIpc } from "../../../test/ipc";
import { openWith } from "../../../test/session";
import { until } from "../../../test/wait";
import { PickerField } from "../../EditField";
import { PrecursorRegionsBlock } from "../flags/PrecursorRegionsBlock";
import { CountryView } from "./CountryView";

bindStores();

const EMPIRE = countryNode();
const OTHER = countryNode({
  id: 8,
  name: name("NAME_Other_Empire"),
  name_key: "NAME_Other_Empire",
});
const PAGE: Entry = { ref: { kind: "country", id: EMPIRE.id }, label: "Test Empire" };

const flagged = (system: SystemNode, name: string): SystemNode => ({
  ...system,
  flags: [...system.flags, { name, value: { kind: "plain", date: 0 } }],
});

/** Vultaum's region near the empire's capital, Cybrex's on the isolated Deneb, Zroni's on Sirius. */
const REGIONS: Record<number, string> = {
  2: "precursor_1",
  5: "precursor_5",
  3: "precursor_zroni_1",
};
const MAPPED = SYSTEMS.map((s) => (REGIONS[s.id] === undefined ? s : flagged(s, REGIONS[s.id])));

const DEFS = [
  { key: "precursor_1", name: "Vultaum" },
  { key: "precursor_5", name: "Cybrex" },
  { key: "precursor_zroni_1", name: "Zroni" },
];

function readAs(held: HeldPrecursor, country = EMPIRE.id): EmpirePrecursors {
  return {
    empires: [{ country, held }],
    offers: [
      { key: "precursor_1" },
      { key: "precursor_5" },
      { key: "precursor_zroni_1", refused: "unwritable" },
    ],
    taken: [],
  };
}

/** Zroni given on a planet, as Galaxy Forge gives the four kept to one empire. */
function readZroni(held: HeldPrecursor, taken: TakenPrecursor[] = []): EmpirePrecursors {
  return {
    empires: [{ country: EMPIRE.id, held }],
    offers: [
      { key: "precursor_1" },
      { key: "precursor_5" },
      { key: "precursor_zroni_1", places: { kind: "dig_site", site_type: "site_zroni_1" } },
    ],
    taken,
  };
}

const planet = (body: number, system: number, more: Partial<PrecursorPlanetChoice> = {}) => ({
  body,
  system,
  name: `Planet ${body}`,
  class: "pc_barren",
  class_name: "Barren World",
  jumps: system,
  ...more,
});

function zroniPlanets(planets: PrecursorPlanetChoice[]): void {
  const key = planetsKey(EMPIRE.id, "precursor_zroni_1");
  useEmpirePrecursorStore.setState({ planets: new Map([[key, { kind: "read", planets }]]) });
}

function page(read: EmpirePrecursors): string {
  useEmpirePrecursorStore.setState({ read, stale: false });
  useInspectorStore.setState({
    stack: [{ ref: { kind: "system", id: 1 }, label: "Alpha Centauri" }, PAGE],
    tab: "overview",
  });
  return drawnBy(() => renderToStaticMarkup(<CountryView entry={PAGE} />));
}

beforeEach(async () => {
  resetStores();
  armSession();
  useGameDataStore.setState({ status: "ready", precursors: DEFS });
  await openWith(OPEN_RESULT, { galaxy: { systems: MAPPED, countries: [EMPIRE, OTHER] } });
});

describe("the empire page's Precursor block", () => {
  it("shows None as a field, first after the name, listing the regions with the refused disabled", () => {
    const html = page(readAs({ kind: "none" }));
    expect(html).toContain('aria-label="Precursor: None"');
    expect(html.indexOf('aria-label="Precursor"')).toBeLessThan(html.indexOf('aria-label="Flag"'));
    expect(html.indexOf('aria-label="Empire"')).toBeLessThan(
      html.indexOf('aria-label="Precursor"'),
    );
    const field = drawnField(PickerField, "Precursor");
    expect(field.items.map((item) => [item.label, item.disabledReason])).toEqual([
      ["None", undefined],
      ["Vultaum", undefined],
      ["Cybrex", undefined],
      ["Zroni", "Galaxy Forge can't give this precursor yet."],
    ]);
  });

  it("gives the chosen precursor, and takes it back with None", async () => {
    page(readAs({ kind: "none" }));
    const add = { type: "AddPrecursor", country: EMPIRE.id, precursor: "precursor_1" };
    mockedIpc.addPrecursorOp.mockResolvedValue(add as never);
    drawnField(PickerField, "Precursor").onPick("precursor_1");
    await until(() => expect(mockedIpc.applyOp).toHaveBeenLastCalledWith(add));
    expect(mockedIpc.addPrecursorOp).toHaveBeenCalledWith(EMPIRE.id, "precursor_1", null);

    const html = page(readAs({ kind: "given", precursor: "precursor_1" }));
    expect(html).toContain('aria-label="Precursor: Vultaum"');
    expect(html).not.toContain("near your space");
    const remove = { type: "RemovePrecursor", country: EMPIRE.id, precursor: "precursor_1" };
    mockedIpc.removePrecursorOp.mockResolvedValue(remove as never);
    drawnField(PickerField, "Precursor").onPick("");
    await until(() => expect(mockedIpc.applyOp).toHaveBeenLastCalledWith(remove));
  });

  it("says when the chosen precursor has no region near the empire's space", () => {
    const html = page(readAs({ kind: "given", precursor: "precursor_5" }));
    expect(html).toContain("No Cybrex systems near your space");
  });

  it("becomes a locked row once the chain has gone on", () => {
    const html = page(readAs({ kind: "progressed", precursor: "precursor_5" }));
    expect(html).not.toContain('aria-label="Precursor: ');
    expect(html).toContain('class="ins-locked"');
    expect(html).toContain(`title="${PROGRESSED_REASON.replace(/'/g, "&#x27;")}"`);
    expect(html).toContain("Cybrex");
  });

  it("shows a precursor that came another way read-only, saying why", () => {
    const html = page(readAs({ kind: "other", precursor: "precursor_zroni_1" }));
    expect(html).not.toContain('aria-label="Precursor: ');
    expect(html).toContain("Zroni");
    expect(html).toContain(OTHER_REASON.replace(/'/g, "&#x27;"));
  });

  it("is not offered for an AI empire", () => {
    const html = page(readAs({ kind: "none" }, EMPIRE.id + 1));
    expect(html).not.toContain('aria-label="Precursor"');
  });

  it("waits on one click for a precursor a link chose", async () => {
    useEmpirePrecursorStore.getState().openBlock(EMPIRE.id, "Test Empire", "precursor_1");
    const html = page(readAs({ kind: "none" }));
    expect(html).toContain('aria-label="Precursor: Vultaum"');
    expect(mockedIpc.applyOp).not.toHaveBeenCalled();
    mockedIpc.addPrecursorOp.mockResolvedValue({ type: "AddPrecursor" } as never);
    drawnButton("Give Vultaum").onClick();
    await until(() =>
      expect(mockedIpc.addPrecursorOp).toHaveBeenCalledWith(EMPIRE.id, "precursor_1", null),
    );
    expect(useEmpirePrecursorStore.getState().focus).toBeNull();
  });

  it("names the empire that has a precursor only one can have, and disables it", () => {
    const given: TakenPrecursor = { key: "precursor_zroni_1", by: { kind: "given", country: 8 } };
    page(readZroni({ kind: "none" }, [given]));
    const zroni = drawnField(PickerField, "Precursor").items.at(-1);
    expect(zroni?.label).toBe("Zroni — Other Empire");
    expect(zroni?.disabledReason).toBe("Only one empire can have Zroni, and Other Empire has it.");

    const reserved = { key: "precursor_zroni_1", by: { kind: "reserved" as const, country: 7 } };
    page(readZroni({ kind: "none" }, [reserved]));
    const mine = drawnField(PickerField, "Precursor").items.at(-1);
    expect(mine?.label).toBe("Zroni — reserved by Test Empire");
    expect(mine?.disabledReason).toBeUndefined();
  });

  it("waits on a planet for a precursor that needs one, nearest first, refused ones disabled", async () => {
    page(readZroni({ kind: "given", precursor: "precursor_1" }));
    drawnField(PickerField, "Precursor").onPick("precursor_zroni_1");
    expect(mockedIpc.applyOp).not.toHaveBeenCalled();
    expect(useEmpirePrecursorStore.getState().focus).toMatchObject({ chosen: "precursor_zroni_1" });

    zroniPlanets([
      planet(10, 1, { refused: { kind: "dig_site", site_type: "site_zroni_1" } }),
      planet(11, 2),
      planet(12, 3, { jumps: undefined }),
    ]);
    const html = page(readZroni({ kind: "given", precursor: "precursor_1" }));
    expect(html).toContain('aria-label="Precursor: Zroni"');
    const hint = placeHint("Zroni", { kind: "dig_site", site_type: "site_zroni_1" });
    expect(html).toContain(hint.replace(/'/g, "&#x27;"));
    expect(html).not.toContain("near your space");
    const field = drawnField(PickerField, "Dig site");
    expect(field.items.map((item) => [item.label, item.disabledReason])).toEqual([
      ["Planet 10 — Barren World, 1 jump", "Has a dig site already"],
      ["Planet 11 — Barren World, 2 jumps", undefined],
      ["Planet 12 — Barren World", undefined],
    ]);
    expect(field.current.label).toBe("Planet 11 — Barren World, 2 jumps");

    field.onPick("12");
    page(readZroni({ kind: "given", precursor: "precursor_1" }));
    expect(drawnField(PickerField, "Dig site").current.key).toBe("12");
    mockedIpc.removePrecursorOp.mockResolvedValue({ type: "RemovePrecursor" } as never);
    mockedIpc.addPrecursorOp.mockResolvedValue({ type: "AddPrecursor" } as never);
    mockedIpc.applyOp.mockResolvedValue(
      editResult({ touched_entities: [{ kind: "country", id: EMPIRE.id }] }),
    );
    drawnButton("Give Zroni").onClick();
    await until(() =>
      expect(mockedIpc.addPrecursorOp).toHaveBeenCalledWith(EMPIRE.id, "precursor_zroni_1", 12),
    );
    await until(() =>
      expect(mockedIpc.applyOp).toHaveBeenLastCalledWith(
        expect.objectContaining({ type: "Batch" }),
      ),
    );
    expect(useEmpirePrecursorStore.getState().focus).toBeNull();
    const sent = page(readZroni({ kind: "given", precursor: "precursor_1" }));
    expect(sent).toContain('aria-label="Precursor: Zroni"');
  });

  it("sends only a planet that is listed and free, and nothing while the list is read", async () => {
    useEmpirePrecursorStore.getState().wait(EMPIRE.id, "precursor_zroni_1");
    page(readZroni({ kind: "none" }));
    expect(drawnButton("Give Zroni")).toMatchObject({ disabled: true, title: READING_PLANETS });

    zroniPlanets([
      planet(10, 1, { refused: { kind: "dig_site", site_type: "site_zroni_1" } }),
      planet(11, 2),
    ]);
    for (const picked of [10, 99]) {
      useEmpirePrecursorStore.getState().pickPlanet(picked);
      page(readZroni({ kind: "none" }));
      expect(drawnField(PickerField, "Dig site").current.key).toBe("11");
    }
    mockedIpc.addPrecursorOp.mockResolvedValue({ type: "AddPrecursor" } as never);
    drawnButton("Give Zroni").onClick();
    await until(() =>
      expect(mockedIpc.addPrecursorOp).toHaveBeenCalledWith(EMPIRE.id, "precursor_zroni_1", 11),
    );
  });

  it("says why it can't be given when no planet can take it", () => {
    useEmpirePrecursorStore.getState().wait(EMPIRE.id, "precursor_zroni_1");
    zroniPlanets([planet(10, 1, { refused: { kind: "dig_site", site_type: "site_zroni_1" } })]);
    page(readZroni({ kind: "none" }));
    expect(drawnField(PickerField, "Dig site").current.label).toBe("Choose a planet");
    expect(drawnButton("Give Zroni")).toMatchObject({
      disabled: true,
      title: "Every planet in Zroni's systems has a dig site already",
    });
  });

  it("says a failed read of the planets failed, and reads them again", async () => {
    useEmpirePrecursorStore.getState().wait(EMPIRE.id, "precursor_zroni_1");
    const key = planetsKey(EMPIRE.id, "precursor_zroni_1");
    useEmpirePrecursorStore.setState({
      planets: new Map([[key, { kind: "failed", message: "no game data" }]]),
    });
    page(readZroni({ kind: "none" }));
    expect(drawnField(PickerField, "Dig site")).toMatchObject({
      disabledReason: `${PLANETS_FAILED}: no game data`,
    });
    expect(drawnButton("Give Zroni")).toMatchObject({ disabled: true, title: PLANETS_FAILED });
    mockedIpc.getPrecursorPlanets.mockResolvedValue([planet(11, 2)]);
    drawnButton("Try again").onClick();
    await until(() =>
      expect(useEmpirePrecursorStore.getState().planets.get(key)).toMatchObject({ kind: "read" }),
    );
  });
});

describe("the system page's Precursor regions block", () => {
  const regionsOf = (id: number) =>
    drawnBy(() =>
      renderToStaticMarkup(<PrecursorRegionsBlock systems={[MAPPED.find((s) => s.id === id)!]} />),
    );

  it("links to giving the player each precursor the system's regions offer", () => {
    useEmpirePrecursorStore.setState({ read: readAs({ kind: "none" }) });
    expect(regionsOf(3)).not.toContain("Give Test Empire");
    expect(regionsOf(2)).toContain("Give Test Empire Vultaum ✎");
    drawnButton("Give Test Empire Vultaum ✎").onClick();
    expect(useEmpirePrecursorStore.getState().focus).toMatchObject({
      country: EMPIRE.id,
      chosen: "precursor_1",
    });
    expect(useInspectorStore.getState().stack.at(-1)?.ref).toEqual({
      kind: "country",
      id: EMPIRE.id,
    });
  });

  it("starts the Planet row in the linked system for a precursor that needs a planet", () => {
    useEmpirePrecursorStore.setState({ read: readZroni({ kind: "none" }) });
    regionsOf(3);
    drawnButton("Give Test Empire Zroni ✎").onClick();
    expect(useEmpirePrecursorStore.getState().focus).toMatchObject({
      chosen: "precursor_zroni_1",
      system: 3,
    });
    zroniPlanets([planet(10, 1), planet(11, 3)]);
    page(readZroni({ kind: "none" }));
    expect(drawnField(PickerField, "Dig site").current.key).toBe("11");
  });

  it("drops the link once the player has a precursor", () => {
    useEmpirePrecursorStore.setState({
      read: readAs({ kind: "given", precursor: "precursor_5" }),
    });
    expect(regionsOf(2)).not.toContain("Give Test Empire");
  });
});
