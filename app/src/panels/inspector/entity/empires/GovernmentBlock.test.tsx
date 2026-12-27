import { renderToStaticMarkup } from "react-dom/server";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { countryNode, editResult, OPEN_RESULT } from "../../../../store/fixture";

vi.mock("../../../useTextureUrl", () => ({ useTextureUrl: () => undefined }));
vi.mock("zustand", () => import("../../../../test/zustandSnapshot"));

import type { CivicFitView } from "../../../../generated/CivicFitView";
import type { CivicView } from "../../../../generated/CivicView";
import type { EmpireGovernment } from "../../../../generated/EmpireGovernment";
import type { EthicView } from "../../../../generated/EthicView";
import type { GovernmentView } from "../../../../generated/GovernmentView";
import type { Op } from "../../../../generated/Op";
import { bindStores } from "../../../../store/bindStores";
import { useCivicPickerStore } from "../../../../store/empires/civicPickerStore";
import { pagesSettled } from "../../../../store/pages/pageFixture";
import { usePageStore } from "../../../../store/pages/pageStore";
import { useEthicPickerStore } from "../../../../store/empires/ethicPickerStore";
import { useGameDataStore } from "../../../../store/gameDataStore";
import { useInspectorStore, type Entry } from "../../../../store/inspectorStore";
import { armSession, resetStores } from "../../../../store/storeFixture";
import { PickerWindows } from "../../../../test/pickerWindows";
import { governmentView } from "../../../../test/builders";
import { drawnBy, drawnButton, lastDrawn } from "../../../../test/drawn";
import { shown } from "../../../../test/elements";
import { openGroups } from "../../../../test/groups";
import { mockedIpc } from "../../../../test/ipc";
import { openWith } from "../../../../test/session";
import { until } from "../../../../test/wait";
import type { CardItem } from "../../HoverCard";
import { CountryView } from "./CountryView";
import { PickedCardRow } from "../picker/PickedCardRow";

bindStores();

const EMPIRE = countryNode();
const PAGE: Entry = { ref: { kind: "country", id: EMPIRE.id }, label: "Test Empire" };

const ethic = (name: string, axis: string, cost = 1): EthicView => ({
  key: `ethic_${name.toLowerCase().replace(" ", "_")}`,
  name,
  description: null,
  icon: null,
  cost,
  axis,
  regular: null,
  fanatic: null,
  gestalt: axis === "hive",
  source: null,
});

const ETHICS = [
  ethic("Fanatic Militarist", "mil", 2),
  ethic("Militarist", "mil"),
  ethic("Fanatic Pacifist", "mil", 2),
  ethic("Pacifist", "mil"),
  ethic("Xenophile", "xen"),
  ethic("Fanatic Xenophile", "xen", 2),
  ethic("Egalitarian", "col"),
  ethic("Materialist", "spi"),
  ethic("Absolute Materialist", "spi", 3),
  ethic("Gestalt Consciousness", "hive", 3),
];

const civic = (key: string, name: string, over: Partial<CivicView> = {}): CivicView => ({
  key,
  name,
  effects: ["+1 Fun"],
  description: null,
  icon: null,
  origin: false,
  corporate: false,
  gestalt: false,
  locked: false,
  start_effects: false,
  seat: null,
  source: null,
  ...over,
});

const CIVICS = [
  civic("civic_beacon", "Beacon"),
  civic("civic_technocracy", "Technocracy"),
  civic("civic_parade", "Parade", { locked: true, start_effects: true }),
  civic("civic_shop", "Shop", { corporate: true }),
  civic("civic_riddle", "Riddle"),
  civic("origin_default", "Prosperous Unification", { origin: true }),
];

const fits = (civic: string, over: Partial<CivicFitView> = {}): CivicFitView => ({
  civic,
  fit: "fits",
  reasons: [],
  seat: { kind: "none" },
  ...over,
});

const { held: HELD } = governmentView({
  ethics: ["ethic_militarist", "ethic_xenophile", "ethic_egalitarian"],
  civics: ["civic_beacon", "civic_technocracy"],
  seats: ["councilor_defense", "councilor_beacon"],
});

const VIEW: GovernmentView = {
  held: HELD,
  kind: null,
  ethic_points: 3,
  civics: [
    fits("civic_beacon", { seat: { kind: "picked", seat: "councilor_beacon" } }),
    fits("civic_technocracy", {
      fit: "fails",
      reasons: [
        { kind: "needs", names: ["Materialist"] },
        { kind: "excludes", names: ["Beacon"] },
      ],
    }),
    fits("civic_parade"),
    fits("civic_shop", {
      fit: "fails",
      reasons: [{ kind: "needs", names: ["Corporate", "Guild"] }],
    }),
    fits("civic_riddle", { fit: "unknown" }),
  ],
};

const holding = (over: Partial<EmpireGovernment>): GovernmentView => ({
  ...VIEW,
  held: { ...HELD, ...over },
});

function page(): string {
  useInspectorStore.setState({ stack: [PAGE], tab: "overview" });
  return drawnBy(() =>
    renderToStaticMarkup(
      <>
        <CountryView entry={PAGE} />
        <PickerWindows />
      </>,
    ),
  );
}

/** Lands `view` as every read of the government, and draws the page. */
async function pageWith(view: GovernmentView | null): Promise<string> {
  mockedIpc.getGovernment.mockResolvedValue(view);
  usePageStore.getState().clear();
  usePageStore.getState().request("government", EMPIRE.id);
  await pagesSettled();
  return page();
}

/** What the card of the row named `label` holds. */
function cardOf(label: string): CardItem {
  const isRow = ({ type, props }: { type: unknown; props: Record<string, unknown> }) =>
    type === PickedCardRow && (props.card as CardItem).label === label;
  return lastDrawn(isRow, `the row of ${label}`).card as CardItem;
}

/** The op the last press sends. */
async function sends(op: Op): Promise<void> {
  await until(() => expect(mockedIpc.applyOp).toHaveBeenLastCalledWith(op));
}

const target = (view: GovernmentView) => ({
  key: `government:${EMPIRE.id}`,
  country: EMPIRE.id,
  view,
});

async function ethicPicker(view: GovernmentView): Promise<string> {
  await pageWith(view);
  useEthicPickerStore.getState().open(target(view));
  await until(() => expect(useEthicPickerStore.getState().choices.kind).toBe("ready"));
  return page();
}

async function civicPicker(): Promise<string> {
  await pageWith(VIEW);
  useCivicPickerStore.getState().open(target(VIEW));
  await until(() => expect(useCivicPickerStore.getState().choices.kind).toBe("ready"));
  return page();
}

beforeEach(async () => {
  resetStores();
  armSession();
  mockedIpc.applyOp.mockResolvedValue(editResult());
  usePageStore.getState().clear();
  useGameDataStore.setState({
    status: "ready",
    ethics: new Map(ETHICS.map((def) => [def.key, def])),
    civics: new Map(CIVICS.map((def) => [def.key, def])),
    authorities: new Map([
      ["auth_democratic", { key: "auth_democratic", name: "Democratic", icon: null, source: null }],
    ]),
    countryTypes: new Map([["default", countryType(true)]]),
  });
  await openWith(OPEN_RESULT, { galaxy: { countries: [EMPIRE] } });
});

function countryType(playable: boolean) {
  return {
    name: "default",
    is_space_critter: false,
    space_creatures: false,
    generate_borders: true,
    is_enclave: false,
    fallen_empire: false,
    awakened: false,
    playable,
    leviathan: false,
  };
}

describe("an empire's government", () => {
  it("lists its authority, ethics with their points, civics and, in About, its origin", async () => {
    const html = await pageWith(VIEW);
    expect(html).toContain("Democratic");
    expect(html).toContain("Ethics · 3 of 3 points");
    for (const name of ["Militarist", "Xenophile", "Egalitarian", "Beacon", "Technocracy"]) {
      expect(html).toContain(`aria-label="Remove ${name}"`);
    }
    expect(html).not.toContain("Stellaris expects");
    openGroups("country.about");
    expect(shown(page())).toMatch(/About Capital .*Origin Prosperous Unification/);
  });

  it("says why a civic is inactive, and only of one that surely is", async () => {
    const html = await pageWith(holding({ civics: ["civic_technocracy", "civic_riddle"] }));
    expect(html).toContain(
      "Inactive in the game. Blocks the next reform.\nNeeds Materialist\nDoesn&#x27;t go with Beacon",
    );
    expect(html.match(/Inactive in the game/g)).toHaveLength(1);
  });

  it("takes an ethic off, down to the last, and notes the points missing", async () => {
    await pageWith(VIEW);
    drawnButton("Remove Xenophile").onClick();
    await sends({
      type: "SetEmpireEthics",
      country: EMPIRE.id,
      ethics: ["ethic_militarist", "ethic_egalitarian"],
    });

    const one = await pageWith(holding({ ethics: ["ethic_militarist"] }));
    expect(one).toContain("Ethics · 1 of 3 points");
    expect(one).toContain("Stellaris expects 3 points of ethics. This empire has 1.");
    expect(drawnButton("Remove Militarist").disabled).toBe(true);
    expect(one).toMatch(/role="group" aria-label="Militarist" tabindex="0"/i);
  });

  it("says nothing of start-of-game effects on a civic the empire has", async () => {
    const html = await pageWith(holding({ civics: ["civic_parade"] }));
    expect(html).toContain('aria-label="Remove Parade"');
    expect(cardOf("Parade").note).toBeUndefined();
  });

  it("leaves out the note for a country that is no player's kind, such as a fallen empire", async () => {
    useGameDataStore.setState({ countryTypes: new Map([["default", countryType(false)]]) });
    expect(await pageWith(holding({ ethics: ["ethic_fanatic_pacifist"] }))).not.toContain(
      "Stellaris expects",
    );
  });

  it("takes a civic off with the seat it brings", async () => {
    await pageWith(VIEW);
    drawnButton("Remove Beacon").onClick();
    await sends({
      type: "RemoveCivic",
      country: EMPIRE.id,
      civic: "civic_beacon",
      seat: "councilor_beacon",
    });
    drawnButton("Remove Technocracy").onClick();
    await sends({ type: "RemoveCivic", country: EMPIRE.id, civic: "civic_technocracy" });
  });

  it("keeps a civic whose council seat nobody can tell, and says why to the keyboard too", async () => {
    const civics = [fits("civic_beacon", { fit: "unknown", seat: { kind: "unsure" } })];
    const html = await pageWith({ ...holding({ civics: ["civic_beacon"] }), civics });
    const remove = drawnButton("Remove Beacon") as { disabled?: boolean; title?: string };
    expect(remove.disabled).toBe(true);
    expect(remove.title).toContain("may have a council seat of its own");
    expect(html).toMatch(/role="group" aria-label="Beacon" tabindex="0"/i);
  });

  it("shows a gestalt empire's ethics as plain text", async () => {
    const html = await pageWith(
      holding({ gestalt: true, ethics: ["ethic_gestalt_consciousness"] }),
    );
    expect(html).toContain("Gestalt Consciousness");
    expect(html).not.toContain("Remove Gestalt Consciousness");
    expect(html).not.toContain("Add ethic");
    expect(html).toContain("Add civic");
  });

  it("has no block and no origin for a country without one", async () => {
    const html = await pageWith(null);
    expect(html).not.toContain('aria-label="Government"');
    expect(html).not.toContain("Origin");
  });

  it("names what it holds by its keys without game data, and still takes it off", async () => {
    useGameDataStore.setState({
      status: "idle",
      ethics: new Map(),
      civics: new Map(),
      authorities: new Map(),
      countryTypes: new Map(),
    });
    await pageWith(holding({ origin: "origin_lost_colony" }));
    openGroups("country.about");
    const html = page();
    expect(html).toContain("Lost Colony");
    expect(html).not.toContain("points");
    expect(drawnButton("+ Add ethic…").disabled).toBe(true);
    expect(drawnButton("+ Add civic…").disabled).toBe(true);
    drawnButton("Remove Xenophile").onClick();
    await until(() => expect(mockedIpc.applyOp).toHaveBeenCalledTimes(1));
  });
});

describe("the Add ethic picker", () => {
  it("replaces the ethic on the same axis and refuses what passes the points", async () => {
    const html = await ethicPicker(VIEW);
    expect(html).toContain("1 point · replaces Militarist");
    expect(html).not.toContain("Add Gestalt Consciousness");
    expect(html).not.toContain('aria-label="Add Xenophile"');

    const fanatic = drawnButton("Add Fanatic Militarist") as { disabled?: boolean; title?: string };
    expect(fanatic.disabled).toBe(true);
    expect(fanatic.title).toBe("This would take 4 of 3 points. Remove an ethic first.");
    expect(drawnButton("Add Materialist").disabled).toBe(true);
    useEthicPickerStore.getState().setQuery("fanatic militarist");
    expect(page()).toContain(
      '<span class="dp-card-warn">This would take 4 of 3 points. Remove an ethic first.</span>',
    );
    useEthicPickerStore.getState().setQuery("");
    page();

    drawnButton("Add Pacifist").onClick();
    await sends({
      type: "SetEmpireEthics",
      country: EMPIRE.id,
      ethics: ["ethic_pacifist", "ethic_xenophile", "ethic_egalitarian"],
    });
    await until(() => expect(useEthicPickerStore.getState().added).toBe("Added Pacifist"));
  });

  it("offers a fanatic form where the points are there", async () => {
    await ethicPicker(holding({ ethics: ["ethic_militarist", "ethic_xenophile"] }));
    expect(drawnButton("Add Fanatic Militarist").disabled).toBe(false);
    expect(drawnButton("Add Materialist").disabled).toBe(false);
  });
});

describe("an empire of one ethic", () => {
  it("has it replaced by a pick the points have no room for beside it", async () => {
    await ethicPicker(holding({ ethics: ["ethic_fanatic_militarist"] }));
    drawnButton("Add Fanatic Xenophile").onClick();
    await sends({
      type: "SetEmpireEthics",
      country: EMPIRE.id,
      ethics: ["ethic_fanatic_xenophile"],
    });
  });

  it("leaves no pick refused, however much the ethic costs", async () => {
    const html = await ethicPicker(holding({ ethics: ["ethic_absolute_materialist"] }));
    expect(html).toContain("1 point · replaces Absolute Materialist");
    for (const def of ETHICS.filter((each) => !each.gestalt)) {
      if (def.name === "Absolute Materialist") continue;
      expect(drawnButton(`Add ${def.name}`).disabled).toBe(false);
    }
  });

  it("keeps it beside a pick the points have room for", async () => {
    await ethicPicker(holding({ ethics: ["ethic_fanatic_militarist"] }));
    drawnButton("Add Xenophile").onClick();
    await sends({
      type: "SetEmpireEthics",
      country: EMPIRE.id,
      ethics: ["ethic_fanatic_militarist", "ethic_xenophile"],
    });
  });
});

describe("the Add civic picker", () => {
  it("lists what fits, then what nobody can tell, then the rest with what it needs", async () => {
    const html = await civicPicker();
    const order = [
      "Fits this empire</div>",
      "Add Parade",
      "Might not fit</div>",
      "Add Riddle",
      "Doesn&#x27;t fit this empire</div>",
      "Needs one of Corporate, Guild",
      "Add Shop",
    ].map((text) => html.indexOf(text));
    expect(order).toEqual([...order].sort((a, b) => a - b));
    expect(order).not.toContain(-1);
    expect(html).toMatch(/aria-label="Add Beacon" disabled="" title="This empire already has it"/);
    useCivicPickerStore.getState().setQuery("parade");
    expect(page()).toContain("Its start-of-game effects won&#x27;t happen.");
    expect(html).not.toContain("Add Prosperous Unification");
  });

  it("says beside a name only what the civic needs, else that no reform can add it", async () => {
    const html = await civicPicker();
    const line = (name: string) =>
      html.match(new RegExp(`class="l1"><span>${name}</span>(.*?)</span><span class="l2">`))?.[1];
    expect(line("Parade")).toBe('<span class="dp-tag">No reform can add this</span>');
    expect(line("Riddle")).toBe("");
    expect(line("Shop")).toBe('<span class="dp-tag">Needs one of Corporate, Guild</span>');
    expect(html).toContain("<li>+1 Fun</li>");
  });

  it("leaves the civic's own name out of what it needs, and a long list to its details", async () => {
    const needs = (...names: string[]) =>
      fits("civic_shop", { fit: "fails", reasons: [{ kind: "needs", names }] });
    const said = async (civic: ReturnType<typeof fits>) => {
      await pageWith({ ...VIEW, civics: [civic] });
      drawnButton("+ Add civic…").onClick();
      await until(() => expect(page()).toContain("Add Shop"));
      const html = page();
      return [
        html.match(/class="dp-tag">([^<]*)</)?.[1],
        html.match(/class="dp-card-warn">([^<]*)</)?.[1],
      ];
    };
    expect(await said(needs("Shop", "Guild"))).toEqual(["Needs Guild", "Needs Guild"]);
    useCivicPickerStore.getState().close();
    expect(await said(needs("Shop"))).toEqual([undefined, undefined]);
    useCivicPickerStore.getState().close();
    expect(await said(needs("Shop", "Guild", "Corporate", "Beacon", "Riddle"))).toEqual([
      "Needs one of 4",
      "Needs one of Guild, Corporate, Beacon, Riddle",
    ]);
  });

  it("finds a civic by an effect its row leaves to the card", async () => {
    await civicPicker();
    useCivicPickerStore.getState().setQuery("+1 fun");
    expect(page()).toContain('aria-label="Add Parade"');
    useCivicPickerStore.getState().setQuery("+2 fun");
    expect(page()).not.toContain('aria-label="Add Parade"');
  });

  it("adds a civic that would be inactive", async () => {
    await civicPicker();
    drawnButton("Add Shop").onClick();
    await sends({ type: "AddCivic", country: EMPIRE.id, civic: "civic_shop" });
    await until(() => expect(useCivicPickerStore.getState().added).toBe("Added Shop"));
  });
});
