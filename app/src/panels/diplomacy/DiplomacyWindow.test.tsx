import { renderToStaticMarkup } from "react-dom/server";
import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../useTextureUrl", () => ({
  useTextureUrl: () => undefined,
  useTextureFailed: () => false,
}));
vi.mock("zustand", () => import("../../test/zustandSnapshot"));

import type { DiplomacyView } from "../../generated/DiplomacyView";
import { diplomacyView, otherEmpire } from "../../lib/empires/diplomacyFixture";
import { countryNode, editResult, OPEN_RESULT } from "../../store/fixture";
import { holdPage, refusePage } from "../../store/pages/pageFixture";
import { usePageStore } from "../../store/pages/pageStore";
import { useDiplomacyStore } from "../../store/pickers/diplomacyStore";
import { armSession, resetStores } from "../../store/storeFixture";
import { name } from "../../test/builders";
import { drawnBy, drawnButton, lastDrawn } from "../../test/drawn";
import { shown } from "../../test/elements";
import { mockedIpc } from "../../test/ipc";
import { openWith } from "../../test/session";
import { until } from "../../test/wait";
import { ComboField, type ComboItem } from "../ComboField";
import { DiplomacyCard } from "../inspector/entity/empires/overview/DiplomacyCard";
import { DiplomacyWindow } from "./DiplomacyWindow";

const EMPIRE = countryNode({ id: 1, name: name("Terran Union"), name_key: "Terran Union" });
const CAN = countryNode({ id: 2, name: name("Canaran Hegemony"), name_key: "Canaran Hegemony" });
const SOL = countryNode({ id: 3, name: name("Solarin Pact"), name_key: "Solarin Pact" });
const MEK = countryNode({ id: 4, name: name("Mekon League"), name_key: "Mekon League" });

const VIEW: DiplomacyView = diplomacyView({
  overlord: { country: 2, kind: "Protectorate", since: "2255.03.02" },
  empires: [
    otherEmpire(2, {
      tie: "overlord",
      level: 1415,
      relations: "excellent",
      ours: { trust: 130, reasons: [{ name: "Completed Minor Contract", value: 60 }] },
      theirs: { trust: 100, reasons: [{ name: "Supported Resolution", value: 110 }] },
      pacts: ["embassy"],
    }),
    otherEmpire(3, {
      level: -400,
      relations: "tense",
      truce: { since: "2290.01.01", ends: "2300.01.01", after_war: true },
    }),
    otherEmpire(4, { subject: true }),
  ],
});

/** The window on the empire's diplomacy, with `other` picked. */
function opened(other?: number, view: DiplomacyView | null = VIEW): string {
  if (view !== null) holdPage("diplomacy", EMPIRE.id, view);
  useDiplomacyStore.getState().open(EMPIRE.id, other);
  return shown(drawnBy(() => renderToStaticMarkup(<DiplomacyWindow />)));
}

beforeEach(async () => {
  resetStores();
  armSession();
  usePageStore.getState().clear();
  useDiplomacyStore.getState().close();
  mockedIpc.applyOp.mockResolvedValue(editResult());
  mockedIpc.getDiplomacy.mockResolvedValue(VIEW);
  await openWith(OPEN_RESULT, { galaxy: { countries: [EMPIRE, CAN, SOL, MEK] } });
});

describe("the window on an empire's diplomacy", () => {
  it("opens on the first empire, with what each of the two holds for the other", () => {
    const text = opened();
    expect(text).toContain("Diplomacy of Terran Union");
    expect(text).toContain("Overlord since 2255.03.02");
    expect(text).toMatch(/Excellent\s*\+1,415/);
    expect(text).toMatch(/Terran Union Trust \+130 Completed Minor Contract \+60/);
    expect(text).toMatch(/Canaran Hegemony Trust \+100 Supported Resolution \+110/);
  });

  it("puts the empires under headings, each once", () => {
    expect(opened()).toMatch(/Ties 1 Canaran.*Truces 1 Solarin.*Neutral 1 Mekon/);
  });

  it("shows the strongest reasons of an opinion, and the rest on asking", () => {
    const reasons = [90, 80, 70, 60, 50].map((value) => ({ name: `Reason ${value}`, value }));
    const text = opened(
      3,
      diplomacyView({ empires: [otherEmpire(3, { ours: { trust: 0, reasons } })] }),
    );
    expect(text).toContain("Reason 70 +70 2 more reasons");
    expect(text).not.toContain("Reason 60");
  });

  it("shows a truce with when it ends, and ends it", async () => {
    expect(opened(3)).toMatch(/Truce Since 2290\.01\.01 Ends 2300\.01\.01 After A war/);
    drawnButton("End truce").onClick();
    const edit = { type: "RemoveTruce", country: 1, other: 3 };
    await until(() => expect(mockedIpc.applyOp).toHaveBeenCalledWith(edit));
  });

  it("gives the empire another overlord or none, and never one that is a subject", async () => {
    opened();
    const field = lastDrawn(({ type }) => type === ComboField, "the overlord") as unknown as {
      value: string;
      items: ComboItem[];
      onPick(key: string): void;
    };
    expect(field.value).toBe("Canaran Hegemony");
    expect(field.items.map((each) => [each.label, each.disabledReason])).toEqual([
      ["Nobody", undefined],
      ["Solarin Pact", undefined],
      ["Mekon League", "Is a subject itself"],
    ]);
    field.onPick("3");
    const moved = { type: "SetOverlord", subject: 1, overlord: 3 };
    await until(() => expect(mockedIpc.applyOp).toHaveBeenCalledWith(moved));
    field.onPick("nobody");
    const freed = { type: "SetOverlord", subject: 1, overlord: null };
    await until(() => expect(mockedIpc.applyOp).toHaveBeenCalledWith(freed));
  });

  it("says so where the empire has met nobody, and where its diplomacy can't be read", () => {
    expect(opened(undefined, diplomacyView())).toContain("This empire has met no other empire.");
    usePageStore.getState().clear();
    refusePage("diplomacy", EMPIRE.id, "disk full");
    expect(opened(undefined, null)).toContain("Couldn't read this empire's diplomacy: disk full");
  });
});

describe("the card on an empire's diplomacy", () => {
  const card = (view: DiplomacyView | null) => {
    holdPage("diplomacy", EMPIRE.id, view);
    return renderToStaticMarkup(<DiplomacyCard country={EMPIRE.id} />);
  };

  it("has its overlord, its truces and its empires by how good relations are", () => {
    const html = card(VIEW);
    expect(shown(html)).toMatch(/3 empires.*Overlord Canaran Hegemony.*At peace, 1 truce/);
    expect(html).toContain('title="Solarin Pact: Tense, −400"');
  });

  it("names whom it is at war with in place of its truces", () => {
    const war = { id: 0, against: 3, side: [1, 2], enemies: [3], since: "2298.05.04" };
    const text = shown(card({ ...VIEW, wars: [war] }));
    expect(text).toContain("Against Solarin Pact");
    expect(text).not.toContain("At peace");
  });

  it("is left out for what is no empire", () => {
    expect(card(null)).toBe("");
  });
});
