import { renderToStaticMarkup } from "react-dom/server";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { EmpirePrecursors } from "../../../generated/EmpirePrecursors";
import type { HeldPrecursor } from "../../../generated/HeldPrecursor";
import type { SystemNode } from "../../../generated/SystemNode";
import { OPEN_RESULT, SYSTEMS } from "../../../store/fixture";
import { countryNode } from "../../../test/builders";

vi.mock("../../../api/ipc");
vi.mock("../../../api/events");
vi.mock("../../useTextureUrl", () => ({ useTextureUrl: () => undefined }));
vi.mock("zustand", () => import("../../../test/zustandSnapshot"));

import { OTHER_REASON, PROGRESSED_REASON } from "../../../lib/empirePrecursors";
import { bindStores } from "../../../store/bindStores";
import { useEmpirePrecursorStore } from "../../../store/empirePrecursorStore";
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
  };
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
  await openWith(OPEN_RESULT, { galaxy: { systems: MAPPED, countries: [EMPIRE] } });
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
    expect(mockedIpc.addPrecursorOp).toHaveBeenCalledWith(EMPIRE.id, "precursor_1");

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
      expect(mockedIpc.addPrecursorOp).toHaveBeenCalledWith(EMPIRE.id, "precursor_1"),
    );
    expect(useEmpirePrecursorStore.getState().focus).toBeNull();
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

  it("drops the link once the player has a precursor", () => {
    useEmpirePrecursorStore.setState({
      read: readAs({ kind: "given", precursor: "precursor_5" }),
    });
    expect(regionsOf(2)).not.toContain("Give Test Empire");
  });
});
