import { renderToStaticMarkup } from "react-dom/server";
import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../../api/ipc");
vi.mock("../../api/events");
vi.mock("zustand", () => import("../../test/zustandSnapshot"));

import { SAVE_CAPABILITIES } from "../../lib/capabilities";
import type { Marks, Recipient } from "../../lib/territoryMarks";
import { useDetailsStore } from "../../store/detailsStore";
import { useFileSessionStore } from "../../store/fileSessionStore";
import { useGalaxyStore } from "../../store/galaxyStore";
import { useToolStore } from "../../store/toolStore";
import { countryNode, name, placedNode, planetSummary, systemDetails } from "../../test/builders";
import { StatusBar } from "./StatusBar";
import { ToolOptions } from "./ToolOptions";

const UNE = 1;
const BLORG = 2;

const text = (html: string) => html.replace(/<[^>]+>/g, "|").replace(/\|+/g, "|");
const options = () => text(renderToStaticMarkup(<ToolOptions />));

function mark(...pairs: [number, Recipient][]): void {
  const marks: Marks = new Map(pairs);
  useToolStore.setState({ marks });
}

beforeEach(() => {
  useFileSessionStore.setState({
    ...useFileSessionStore.getInitialState(),
    status: "ready",
    kind: "save",
    capabilities: SAVE_CAPABILITIES,
  });
  const empire = (id: number, called: string) =>
    countryNode({ id, name: name(called), name_key: called, colony_count: 1 });
  useGalaxyStore.setState({
    systems: new Map(
      [1, 2, 3].map((id) => [id, { ...placedNode(id, id, 0), owner: id === 3 ? null : BLORG }]),
    ),
    countries: new Map([
      [UNE, empire(UNE, "UNE")],
      [BLORG, empire(BLORG, "Blorg")],
    ]),
  });
  const planets = [planetSummary({ colonised: true, owner: BLORG })];
  useDetailsStore.setState({
    details: new Map([[1, systemDetails({ id: 1, planets })]]),
    stale: new Set(),
  });
  useToolStore.setState({
    ...useToolStore.getInitialState(),
    tool: "territory",
    territoryTo: UNE,
  });
});

describe("the Territory options", () => {
  it("name who gets the systems, and say how to mark one while none is", () => {
    const html = renderToStaticMarkup(<ToolOptions />);
    expect(html).toContain('value="UNE"');
    expect(options()).toContain("Click systems on the map, or drag across them.");
    expect(html).toMatch(/<button[^>]*disabled=""[^>]*>Confirm<\/button>/);
    useToolStore.setState({ territoryTo: "unowned" });
    expect(renderToStaticMarkup(<ToolOptions />)).toContain('value="Unowned"');
  });

  it("count the marks by who has the systems and who gets them", () => {
    mark([2, UNE], [3, UNE], [1, "unowned"]);
    const shown = options();
    expect(shown).toContain("|Marked · 3|");
    expect(shown).toContain("|Blorg → UNE|1|");
    expect(shown).toContain("|Unowned → UNE|1|");
    expect(shown).toContain("|Blorg → Unowned|1|");
    expect(shown).toContain("|Confirm 3 systems|");
  });

  it("warn while the marks would leave an empire with no colonies", () => {
    mark([2, UNE]);
    expect(options()).not.toContain("no colonies left");
    mark([1, UNE], [2, UNE]);
    expect(options()).toContain("Blorg would have no colonies left.");
  });

  it("put the count and the keys in the status bar", () => {
    mark([1, UNE], [2, UNE]);
    const bar = text(renderToStaticMarkup(<StatusBar />));
    expect(bar).toContain("|2 systems marked|");
    expect(bar).toContain("Enter confirms · Esc clears");
  });

  it("say the owners are changing until Confirm is done", () => {
    mark([2, UNE]);
    useToolStore.setState({ givingMarks: true });
    expect(renderToStaticMarkup(<ToolOptions />)).toMatch(
      /<button[^>]*disabled=""[^>]*>Changing owners…<\/button>/,
    );
    const bar = text(renderToStaticMarkup(<StatusBar />));
    expect(bar).toContain("|Changing owners…|");
    expect(bar).not.toContain("Enter confirms");
  });
});
