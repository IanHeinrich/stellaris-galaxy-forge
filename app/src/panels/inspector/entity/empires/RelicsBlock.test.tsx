import { renderToStaticMarkup } from "react-dom/server";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { countryNode } from "../../../../store/fixture";

vi.mock("../../../useTextureUrl", () => ({ useTextureUrl: () => undefined }));
vi.mock("zustand", () => import("../../../../test/zustandSnapshot"));
vi.mock("react", async () => (await import("../../../../test/hookHost")).hostedReact("place"));

import type { RelicsView } from "../../../../generated/RelicsView";
import { useInspectorStore } from "../../../../store/inspectorStore";
import { bindStores } from "../../../../store/bindStores";
import { useRelicPickerStore } from "../../../../store/empires/relicPickerStore";
import { useGameDataStore } from "../../../../store/gameDataStore";
import { pagesSettled } from "../../../../store/pages/pageFixture";
import { usePageStore } from "../../../../store/pages/pageStore";
import { armSession, resetStores } from "../../../../store/storeFixture";
import { drawnBy, drawnButton } from "../../../../test/drawn";
import { toggleGroup } from "../../../../test/groups";
import { mockedIpc } from "../../../../test/ipc";
import { RelicsBlock } from "./RelicsBlock";

bindStores();

const EMPIRE = countryNode();
const TEAR = {
  key: "r_tear",
  name: "Celestial Tear",
  description: null,
  icon: null,
  event_bound: true,
  source: null,
};
const VIEW: RelicsView = {
  held: ["r_tear", "r_of_a_mod_gone"],
  elsewhere: [{ country: 7, relics: ["r_tear"] }],
  effects: [{ relic: "r_tear", lines: ["+1 wonder"] }],
};

async function blockWith(view: RelicsView | null): Promise<string> {
  mockedIpc.getRelics.mockResolvedValueOnce(view);
  usePageStore.getState().clear();
  usePageStore.getState().request("relics", EMPIRE.id);
  await pagesSettled();
  return draw();
}

const draw = () => drawnBy(() => renderToStaticMarkup(<RelicsBlock country={EMPIRE.id} />));

beforeEach(() => {
  resetStores();
  armSession();
  const ref = { kind: "country" as const, id: EMPIRE.id };
  useInspectorStore.setState({ stack: [{ ref, label: "Test Empire" }], tab: "overview" });
  toggleGroup("country.relics");
  useGameDataStore.setState({ status: "ready", relics: new Map([[TEAR.key, TEAR]]) });
});

describe("an empire's relics", () => {
  it("names each, one the game data lacks by its key", async () => {
    const html = await blockWith(VIEW);
    expect(html).toContain("Celestial Tear");
    expect(html).toContain("Of A Mod Gone");
  });

  it("says nothing of a country that can have none", async () => {
    expect(await blockWith(null)).toBe("");
  });

  it("says a relic leans on its event before it is moved", async () => {
    expect(await blockWith(VIEW)).not.toContain("depends on the event");
    drawnButton("Move Celestial Tear to another empire").onClick();
    expect(draw()).toContain("depends on the event");
  });

  it("removes one, and moves one here from the picker", async () => {
    await blockWith(VIEW);
    drawnButton("Remove Celestial Tear").onClick();
    await vi.waitFor(() =>
      expect(mockedIpc.applyOp).toHaveBeenCalledWith({
        type: "RemoveRelic",
        country: EMPIRE.id,
        relic: "r_tear",
      }),
    );
    const view = { ...VIEW, held: [] };
    await useRelicPickerStore.getState().open({ key: "relics", country: EMPIRE.id, view });
    await useRelicPickerStore.getState().add({
      def: TEAR,
      from: { country: 7, name: "Others" },
      effects: [],
      held: false,
      label: TEAR.name,
      usual: true,
      search: "",
    });
    expect(mockedIpc.applyOp).toHaveBeenLastCalledWith({
      type: "MoveRelic",
      relic: "r_tear",
      from: 7,
      to: EMPIRE.id,
    });
  });
});
