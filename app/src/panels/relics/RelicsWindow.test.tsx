import type { ReactNode } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../useTextureUrl", () => ({
  useTextureUrl: () => undefined,
  useTextureFailed: () => false,
}));
// Its effects work on a page's elements, and its own tests hold them.
vi.mock("../Dialog", () => ({ Dialog: ({ children }: { children: ReactNode }) => children }));
vi.mock("zustand", () => import("../../test/zustandSnapshot"));
vi.mock("react", async () => (await import("../../test/hookHost")).hostedReact("place"));

import type { Op } from "../../generated/Op";
import type { RelicsView } from "../../generated/RelicsView";
import type { RelicView } from "../../generated/RelicView";
import { useRelicsStore } from "../../store/empires/relicsStore";
import { countryNode, editResult, OPEN_RESULT } from "../../store/fixture";
import { useGameDataStore } from "../../store/gameDataStore";
import { holdPage, refusePage } from "../../store/pages/pageFixture";
import { usePageStore } from "../../store/pages/pageStore";
import { armSession, resetStores } from "../../store/storeFixture";
import { name } from "../../test/builders";
import { drawnBy, drawnButton, lastDrawn } from "../../test/drawn";
import { shown } from "../../test/elements";
import { mockedIpc } from "../../test/ipc";
import { hookHost } from "../../test/hookHost";
import { openWith } from "../../test/session";
import { EmpireCombo } from "../inspector/EmpireField";
import { RelicsWindow } from "./RelicsWindow";

const EMPIRE = countryNode();
const OTHERS = [11, 12].map((id) =>
  countryNode({ id, name: name(`Empire ${id}`), name_key: `Empire ${id}` }),
);
const relic = (key: string, label: string, over: Partial<RelicView> = {}): RelicView => ({
  key,
  name: label,
  description: null,
  icon: null,
  event_bound: false,
  source: null,
  ...over,
});
const DEFS = [
  relic("r_tear", "Celestial Tear", { event_bound: true }),
  relic("r_core", "Plasmic Core"),
  relic("r_trophy", "Ether Drake Trophy"),
];
const VIEW: RelicsView = {
  held: ["r_tear", "r_of_a_mod_gone"],
  elsewhere: [
    { country: 11, relics: ["r_trophy", "r_core"] },
    { country: 12, relics: ["r_core"] },
  ],
  effects: [{ relic: "r_tear", lines: ["+10% Monthly Unity"] }],
};

const window = () => hookHost(() => renderToStaticMarkup(<RelicsWindow />));
let host = window();
const draw = () => shown(drawnBy(() => host.render()));
/** Chooses the tile that starts with `label`. */
function choose(label: string): void {
  const tile = lastDrawn(
    ({ type, props }) =>
      type === "button" &&
      props.role === "option" &&
      shown(renderToStaticMarkup(<>{props.children}</>)).startsWith(label),
    label,
  );
  (tile.onClick as () => void)();
}

const sent = (op: Op) => vi.waitFor(() => expect(mockedIpc.applyOp).toHaveBeenLastCalledWith(op));

beforeEach(async () => {
  resetStores();
  armSession();
  usePageStore.getState().clear();
  await openWith(OPEN_RESULT, { galaxy: { countries: [EMPIRE, ...OTHERS] } });
  useGameDataStore.setState({
    status: "ready",
    relics: new Map(DEFS.map((def) => [def.key, def])),
  });
  mockedIpc.applyOp.mockReset().mockResolvedValue(editResult());
  host = window();
  holdPage("relics", EMPIRE.id, VIEW);
  useRelicsStore.getState().open(EMPIRE.id);
});

describe("the relics window", () => {
  it("shows the relics the empire has, and what the first does", () => {
    const text = draw();
    expect(text).toContain("Relics of Test Empire");
    expect(text).toContain("2 relics");
    expect(text).toContain("Of A Mod Gone");
    expect(text).toContain("What it does Monthly Unity +10%");
    expect(text).not.toContain("Plasmic Core");
  });

  it("removes one, and moves one to another empire after saying it leans on its event", async () => {
    expect(draw()).not.toContain("depends on the event");
    drawnButton("Remove").onClick();
    await sent({ type: "RemoveRelic", country: EMPIRE.id, relic: "r_tear" });
    drawnButton("Move to another empire").onClick();
    expect(draw()).toContain("depends on the event");
    expect(lastDrawn(({ type }) => type === EmpireCombo, "the empires").empires).toHaveLength(2);
  });

  it("lists every relic once to add, with who has it", () => {
    draw();
    drawnButton("+ Add relic…").onClick();
    const text = draw();
    expect(text).toContain("Add a relic to Test Empire");
    expect(text).not.toContain("Relics of");
    expect(text).toContain("Celestial Tear This empire already has it");
    expect(text).toContain("Ether Drake Trophy Empire 11");
    expect(text).toContain("Plasmic Core 2 empires");
    expect(text).not.toContain("Of A Mod Gone");
  });

  it("adds a new one, or moves the one another empire has here", async () => {
    draw();
    drawnButton("+ Add relic…").onClick();
    draw();
    choose("Ether Drake Trophy");
    expect(draw()).toContain("Held by Empire 11");
    drawnButton("Add a new one").onClick();
    await sent({ type: "AddRelic", country: EMPIRE.id, relic: "r_trophy" });
    drawnButton("Move to Test Empire").onClick();
    await sent({
      type: "MoveRelic",
      relic: "r_trophy",
      from: 11,
      to: EMPIRE.id,
    });
  });

  it("lets the player pick which empire to move it from where several have it", async () => {
    draw();
    drawnButton("+ Add relic…").onClick();
    draw();
    choose("Plasmic Core");
    const text = draw();
    expect(text).toContain("Held by 2 empires");
    expect(text).not.toContain("Move to Test Empire Move");
    const pick = lastDrawn(({ type }) => type === EmpireCombo, "the empires");
    (pick.onPick as (id: number) => void)(12);
    await sent({
      type: "MoveRelic",
      relic: "r_core",
      from: 12,
      to: EMPIRE.id,
    });
  });

  it("offers no relic to add without the game data, and still removes one", () => {
    useGameDataStore.setState({ status: "idle", relics: new Map() });
    draw();
    expect(drawnButton("+ Add relic…")).toMatchObject({
      disabled: true,
      title: "Adding a relic needs the game data",
    });
    expect(drawnButton("Remove").disabled).toBeFalsy();
  });

  it("says why they could not be read, with a way to read them again", () => {
    refusePage("relics", EMPIRE.id, "disk full");
    expect(draw()).toContain("This empire's relics could not be read: disk full Try again");
  });
});
