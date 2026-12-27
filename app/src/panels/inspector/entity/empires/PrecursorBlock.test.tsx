import { renderToStaticMarkup } from "react-dom/server";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { EmpirePrecursors } from "../../../../generated/EmpirePrecursors";
import type { HeldPrecursor } from "../../../../generated/HeldPrecursor";
import type { PrecursorPlanetChoice } from "../../../../generated/PrecursorPlanetChoice";
import type { TakenPrecursor } from "../../../../generated/TakenPrecursor";
import type { SystemNode } from "../../../../generated/SystemNode";
import { editResult, OPEN_RESULT, SYSTEMS } from "../../../../store/fixture";
import { countryNode, name } from "../../../../test/builders";

vi.mock("../../../useTextureUrl", () => ({ useTextureUrl: () => undefined }));
vi.mock("zustand", () => import("../../../../test/zustandSnapshot"));

import {
  OTHER_REASON,
  placeHint,
  PLANETS_FAILED,
  PROGRESSED_REASON,
  READING_PLANETS,
} from "../../../../lib/empires/empirePrecursors";
import { t } from "../../../../lib/i18n";
import { bindStores } from "../../../../store/bindStores";
import {
  planetsKey,
  useEmpirePrecursorStore,
} from "../../../../store/empires/empirePrecursorStore";
import { useGameDataStore } from "../../../../store/gameDataStore";
import { useInspectorStore, type Entry } from "../../../../store/inspectorStore";
import { armSession, resetStores } from "../../../../store/storeFixture";
import { drawnBy, drawnButton, drawnField } from "../../../../test/drawn";
import { shown } from "../../../../test/elements";
import { mockedIpc } from "../../../../test/ipc";
import { openWith } from "../../../../test/session";
import { until } from "../../../../test/wait";
import { PickerField } from "../../../EditField";
import { PrecursorRegionsBlock } from "../../flags/PrecursorRegionsBlock";
import { openPageFold } from "../../usePageFold";
import { CountryView } from "./CountryView";
import { ready } from "../../../../lib/read";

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

function readAs(held: HeldPrecursor[], country = EMPIRE.id): EmpirePrecursors {
  return {
    empires: [{ country, held }],
    offers: [
      { key: "precursor_1", catch_up: true },
      { key: "precursor_5", catch_up: true },
      { key: "precursor_zroni_1", refused: "unwritable" },
    ],
    taken: [],
  };
}

/** Zroni given on a planet, as Galaxy Forge gives the four kept to one empire. */
function readZroni(held: HeldPrecursor[], taken: TakenPrecursor[] = []): EmpirePrecursors {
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

const given = (precursor: string): HeldPrecursor => ({ kind: "given", precursor });
const escaped = (text: string) => text.replace(/'/g, "&#x27;");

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
  useEmpirePrecursorStore.setState({ planets: new Map([[key, ready(planets)]]) });
}

function page(read: EmpirePrecursors): string {
  useEmpirePrecursorStore.setState({ read, stale: false });
  useInspectorStore.setState({
    stack: [{ ref: { kind: "system", id: 1 }, label: "Alpha Centauri" }, PAGE],
    tab: "overview",
  });
  openPageFold("country.precursors");
  return drawnBy(() => renderToStaticMarkup(<CountryView entry={PAGE} />));
}

beforeEach(async () => {
  resetStores();
  armSession();
  useGameDataStore.setState({ status: "ready", precursors: DEFS });
  await openWith(OPEN_RESULT, { galaxy: { systems: MAPPED, countries: [EMPIRE, OTHER] } });
});

describe("the empire page's Precursors block", () => {
  it("says why the precursors couldn't be read, and reads them again when asked", async () => {
    page(readAs([]));
    mockedIpc.getEmpirePrecursors.mockRejectedValueOnce(new Error("busy"));
    useEmpirePrecursorStore.setState({ read: null });
    useEmpirePrecursorStore.getState().request();
    await until(() => expect(useEmpirePrecursorStore.getState().unread).toBe("busy"));
    expect(drawnBy(() => renderToStaticMarkup(<CountryView entry={PAGE} />))).toContain(
      "Couldn&#x27;t read this list: busy",
    );
    mockedIpc.getEmpirePrecursors.mockResolvedValueOnce(readAs([]));
    drawnButton("Try again").onClick();
    await until(() => expect(useEmpirePrecursorStore.getState().read).not.toBeNull());
    expect(useEmpirePrecursorStore.getState().unread).toBeNull();
  });

  it("shows None and Add precursor, before the script flags, listing the regions with the refused disabled", () => {
    const html = page(readAs([]));
    expect(shown(html)).toMatch(/▾ Precursors None Add .*▸ Script flags/);
    expect(html).toContain('aria-label="Add precursor: Choose a precursor"');
    const field = drawnField(PickerField, "Add precursor");
    expect(field.items.map((item) => [item.label, item.disabledReason])).toEqual([
      ["Vultaum", undefined],
      ["Cybrex", undefined],
      ["Zroni", "Galaxy Forge can't give this precursor yet."],
    ]);
  });

  it("gives the picked precursor, and takes it back with Remove", async () => {
    page(readAs([]));
    const add = { type: "AddPrecursor", country: EMPIRE.id, precursor: "precursor_1" };
    mockedIpc.addPrecursorOp.mockResolvedValue(add as never);
    drawnField(PickerField, "Add precursor").onPick("precursor_1");
    await until(() => expect(mockedIpc.applyOp).toHaveBeenLastCalledWith(add));
    expect(mockedIpc.addPrecursorOp).toHaveBeenCalledWith(EMPIRE.id, "precursor_1", null);

    const html = page(readAs([given("precursor_1")]));
    expect(html).toContain("Vultaum");
    expect(html).not.toContain("near your space");
    expect(drawnField(PickerField, "Add precursor").items.map((item) => item.key)).toEqual([
      "precursor_5",
      "precursor_zroni_1",
    ]);
    const remove = { type: "RemovePrecursor", country: EMPIRE.id, precursor: "precursor_1" };
    mockedIpc.removePrecursorOp.mockResolvedValue(remove as never);
    drawnButton("Remove Vultaum").onClick();
    await until(() => expect(mockedIpc.applyOp).toHaveBeenLastCalledWith(remove));
  });

  it("gives a second precursor beside the first, and lists both", async () => {
    page(readAs([given("precursor_1")]));
    const add = { type: "AddPrecursor", country: EMPIRE.id, precursor: "precursor_5" };
    mockedIpc.addPrecursorOp.mockResolvedValue(add as never);
    drawnField(PickerField, "Add precursor").onPick("precursor_5");
    await until(() => expect(mockedIpc.applyOp).toHaveBeenLastCalledWith(add));
    expect(mockedIpc.removePrecursorOp).not.toHaveBeenCalled();

    const html = page(readAs([given("precursor_1"), given("precursor_5")]));
    expect(html).toContain('aria-label="Remove Vultaum"');
    expect(html).toContain('aria-label="Remove Cybrex"');
    expect(html).toContain(
      escaped(
        "The game's catch-up help reaches only one of Vultaum and Cybrex, so the other can take longer to finish.",
      ),
    );
    expect(drawnField(PickerField, "Add precursor").items.map((item) => item.key)).toEqual([
      "precursor_zroni_1",
    ]);
  });

  it("says under a precursor's own row when it has no region near the empire's space", () => {
    const html = page(readAs([given("precursor_5"), given("precursor_1")]));
    const note = html.indexOf("No Cybrex systems near your space");
    expect(note).toBeGreaterThan(html.indexOf('aria-label="Remove Cybrex"'));
    expect(note).toBeLessThan(html.indexOf('aria-label="Remove Vultaum"'));
    expect(html).not.toContain("No Vultaum systems");
  });

  it("starts folded, saying which it has", () => {
    useEmpirePrecursorStore.setState({
      read: readAs([given("precursor_5"), given("precursor_1")]),
      stale: false,
    });
    useInspectorStore.setState({ stack: [PAGE], tab: "overview" });
    const text = shown(renderToStaticMarkup(<CountryView entry={PAGE} />));
    expect(text).toContain("▸ Precursors Cybrex, Vultaum ▸ Script flags");
  });

  it("shows each held precursor's colour before its name", () => {
    const html = page(readAs([given("precursor_5")]));
    expect(html).toMatch(/class="precursor-held-name"><span class="swatch"[^>]*><\/span>Cybrex/);
  });

  it("locks a precursor whose chain has gone on, and leaves the others removable", () => {
    const html = page(
      readAs([given("precursor_1"), { kind: "progressed", precursor: "precursor_5" }]),
    );
    expect(html).toContain('class="ins-locked"');
    expect(html).toContain(`title="${escaped(t(PROGRESSED_REASON))}"`);
    expect(html).toContain("Cybrex");
    expect(html).not.toContain('aria-label="Remove Cybrex"');
    expect(html).toContain('aria-label="Remove Vultaum"');
  });

  it("shows a precursor that came another way locked, saying why, and offers the rest", () => {
    const html = page(readAs([{ kind: "other", precursor: "precursor_zroni_1" }]));
    expect(html).not.toContain('aria-label="Remove Zroni"');
    expect(html).toContain("Zroni");
    expect(html).toContain(escaped(t(OTHER_REASON)));
    expect(drawnField(PickerField, "Add precursor").items.map((item) => item.key)).toEqual([
      "precursor_1",
      "precursor_5",
    ]);
  });

  it("is not offered for an AI empire", () => {
    const html = page(readAs([], EMPIRE.id + 1));
    expect(html).not.toContain("Precursors");
  });

  it("waits on one click for a precursor a link chose", async () => {
    useEmpirePrecursorStore.getState().openBlock(EMPIRE.id, "Test Empire", "precursor_1");
    const html = page(readAs([]));
    expect(html).toContain('aria-label="Add precursor: Vultaum"');
    expect(mockedIpc.applyOp).not.toHaveBeenCalled();
    mockedIpc.addPrecursorOp.mockResolvedValue({ type: "AddPrecursor" } as never);
    drawnButton("Give Vultaum").onClick();
    await until(() =>
      expect(mockedIpc.addPrecursorOp).toHaveBeenCalledWith(EMPIRE.id, "precursor_1", null),
    );
    expect(useEmpirePrecursorStore.getState().focus).toBeNull();
  });

  it("names the empire that has a precursor only one can have, and disables it", () => {
    const taken: TakenPrecursor = { key: "precursor_zroni_1", by: { kind: "given", country: 8 } };
    page(readZroni([], [taken]));
    const zroni = drawnField(PickerField, "Add precursor").items.at(-1);
    expect(zroni?.label).toBe("Zroni — Other Empire");
    expect(zroni?.disabledReason).toBe("Only one empire can have Zroni, and Other Empire has it.");

    const reserved = { key: "precursor_zroni_1", by: { kind: "reserved" as const, country: 7 } };
    page(readZroni([], [reserved]));
    const mine = drawnField(PickerField, "Add precursor").items.at(-1);
    expect(mine?.label).toBe("Zroni — reserved by Test Empire");
    expect(mine?.disabledReason).toBeUndefined();
  });

  it("waits on a planet for a precursor that needs one, nearest first, refused ones disabled", async () => {
    page(readZroni([given("precursor_1")]));
    drawnField(PickerField, "Add precursor").onPick("precursor_zroni_1");
    expect(mockedIpc.applyOp).not.toHaveBeenCalled();
    expect(useEmpirePrecursorStore.getState().focus).toMatchObject({ chosen: "precursor_zroni_1" });

    zroniPlanets([
      planet(10, 1, { refused: { kind: "dig_site", site_type: "site_zroni_1" } }),
      planet(11, 2),
      planet(12, 3, { jumps: undefined }),
    ]);
    const html = page(readZroni([given("precursor_1")]));
    expect(html).toContain('aria-label="Add precursor: Zroni"');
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
    page(readZroni([given("precursor_1")]));
    expect(drawnField(PickerField, "Dig site").current.key).toBe("12");
    mockedIpc.addPrecursorOp.mockResolvedValue({ type: "AddPrecursor" } as never);
    mockedIpc.applyOp.mockResolvedValue(
      editResult({ touched_entities: [{ kind: "country", id: EMPIRE.id }] }),
    );
    drawnButton("Give Zroni").onClick();
    await until(() =>
      expect(mockedIpc.addPrecursorOp).toHaveBeenCalledWith(EMPIRE.id, "precursor_zroni_1", 12),
    );
    await until(() => expect(mockedIpc.applyOp).toHaveBeenLastCalledWith({ type: "AddPrecursor" }));
    expect(mockedIpc.removePrecursorOp).not.toHaveBeenCalled();
    expect(useEmpirePrecursorStore.getState().focus).toBeNull();
    const sent = page(readZroni([given("precursor_1")]));
    expect(sent).toContain('aria-label="Remove Vultaum"');
    expect(sent).toContain('aria-label="Remove Zroni"');
  });

  it("sends only a planet that is listed and free, and nothing while the list is read", async () => {
    useEmpirePrecursorStore.getState().wait(EMPIRE.id, "precursor_zroni_1");
    page(readZroni([]));
    expect(drawnButton("Give Zroni")).toMatchObject({ disabled: true, title: t(READING_PLANETS) });

    zroniPlanets([
      planet(10, 1, { refused: { kind: "dig_site", site_type: "site_zroni_1" } }),
      planet(11, 2),
    ]);
    for (const picked of [10, 99]) {
      useEmpirePrecursorStore.getState().pickPlanet(picked);
      page(readZroni([]));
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
    page(readZroni([]));
    expect(drawnField(PickerField, "Dig site").current.label).toBe("Choose a planet");
    expect(drawnButton("Give Zroni")).toMatchObject({
      disabled: true,
      title: "Every planet in the systems of Zroni has a dig site already",
    });
  });

  it("says a failed read of the planets failed, and reads them again", async () => {
    useEmpirePrecursorStore.getState().wait(EMPIRE.id, "precursor_zroni_1");
    const key = planetsKey(EMPIRE.id, "precursor_zroni_1");
    useEmpirePrecursorStore.setState({
      planets: new Map([[key, { kind: "failed", message: "no game data" }]]),
    });
    expect(page(readZroni([])), "under the box").toContain(
      `</span><div class="edit-note"><div class="muted" role="status">${t(PLANETS_FAILED).replace("'", "&#x27;")}: no game data `,
    );
    expect(drawnField(PickerField, "Dig site")).toMatchObject({
      disabledReason: `${t(PLANETS_FAILED)}: no game data`,
    });
    expect(drawnButton("Give Zroni")).toMatchObject({ disabled: true, title: t(PLANETS_FAILED) });
    mockedIpc.getPrecursorPlanets.mockResolvedValue([planet(11, 2)]);
    drawnButton("Try again").onClick();
    await until(() =>
      expect(useEmpirePrecursorStore.getState().planets.get(key)).toMatchObject({ kind: "ready" }),
    );
  });
});

describe("the system page's Precursor regions block", () => {
  const regionsOf = (id: number) =>
    drawnBy(() =>
      renderToStaticMarkup(<PrecursorRegionsBlock systems={[MAPPED.find((s) => s.id === id)!]} />),
    );

  it("links to giving the player each precursor the system's regions offer", () => {
    useEmpirePrecursorStore.setState({ read: readAs([]) });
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
    useEmpirePrecursorStore.setState({ read: readZroni([]) });
    regionsOf(3);
    drawnButton("Give Test Empire Zroni ✎").onClick();
    expect(useEmpirePrecursorStore.getState().focus).toMatchObject({
      chosen: "precursor_zroni_1",
      system: 3,
    });
    zroniPlanets([planet(10, 1), planet(11, 3)]);
    page(readZroni([]));
    expect(drawnField(PickerField, "Dig site").current.key).toBe("11");
  });

  it("drops the link for a precursor the player holds, and keeps it for the others", () => {
    useEmpirePrecursorStore.setState({ read: readAs([given("precursor_1")]) });
    expect(regionsOf(2)).not.toContain("Give Test Empire");
    useEmpirePrecursorStore.setState({ read: readAs([given("precursor_5")]) });
    expect(regionsOf(2)).toContain("Give Test Empire Vultaum ✎");
  });
});
