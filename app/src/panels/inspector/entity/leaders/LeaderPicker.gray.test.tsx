import { renderToStaticMarkup } from "react-dom/server";
import { beforeEach, expect, it, vi } from "vitest";
import { countryNode, editResult, OPEN_RESULT } from "../../../../store/fixture";

vi.mock("../../../useTextureUrl", () => ({
  useTextureUrl: (keys: string[]) => keys[0],
  useTextureFailed: () => false,
}));
vi.mock("zustand", () => import("../../../../test/zustandSnapshot"));

import type { LGateOutcome } from "../../../../generated/LGateOutcome";
import type { ParagonChoice } from "../../../../generated/ParagonChoice";
import type { ParagonState } from "../../../../generated/ParagonState";
import { bindStores } from "../../../../store/bindStores";
import { useEditorStore } from "../../../../store/editorStore";
import { pagesSettled } from "../../../../store/pages/pageFixture";
import { usePageStore } from "../../../../store/pages/pageStore";
import { useFileSessionStore } from "../../../../store/fileSessionStore";
import { useGameDataStore } from "../../../../store/gameDataStore";
import { countryPartEntry } from "../../../../store/empires/countryParts";
import { useInspectorStore, type Entry } from "../../../../store/inspectorStore";
import { useLeaderPickerStore } from "../../../../store/leaders/leaderPickerStore";
import { useOpCheckStore } from "../../../../store/app/opCheckStore";
import { armSession, resetStores } from "../../../../store/storeFixture";
import { PickerWindows } from "../../../../test/pickerWindows";
import { windowList } from "../../../../test/windowText";
import { leaderView, name } from "../../../../test/builders";
import { drawnBy, drawnButton } from "../../../../test/drawn";
import { shown } from "../../../../test/elements";
import { flush } from "../../../../test/flush";
import { mockedIpc } from "../../../../test/ipc";
import { openWith } from "../../../../test/session";
import { until } from "../../../../test/wait";
import { Inspector } from "../../Inspector";

bindStores();

const PLAYER = 1;
const OTHER = 2;
const COUNTRIES = [
  countryNode({ id: PLAYER, name: name("Home Empire"), name_key: "Home Empire" }),
  countryNode({ id: OTHER, name: name("Away Empire"), name_key: "Away Empire" }),
];
const pageOf = (id: number): Entry => ({ ref: { kind: "country", id }, label: "as opened" });
const ABSENT: ParagonState = { kind: "absent" };
const ARRIVES = "Arrives a day into play Then pick a form in Contacts (F10)";
const SECOND = "If the L-Cluster is empty, the game can bring a second Gray later";

let state: ParagonState;
const gray = (): ParagonChoice => ({
  key: "NAME_Gray",
  name: "Gray",
  source: null,
  version: {
    class: "official",
    tier: "leader_tier_legendary",
    portrait: "gray",
    description: "A shape.",
    catch_phrase: null,
    hints: { flags: [] },
    offer: { kind: "gray" },
  },
  face: "portrait:gray",
  state,
});

const draw = () =>
  drawnBy(() =>
    renderToStaticMarkup(
      <>
        <Inspector />
        <PickerWindows />
      </>,
    ),
  );
/** Empire `country`'s leaders, over its page. */
const pagesOf = (country: number) => [pageOf(country), countryPartEntry(country, "leaders")];
const row = () => windowList(draw()).split("Paragons ")[1];

/** Opens the picker on empire `country`, with the save's Gray as `at` says. */
async function openOn(country: number, at: ParagonState = ABSENT): Promise<void> {
  state = at;
  useLeaderPickerStore.getState().reset();
  useInspectorStore.setState({ stack: pagesOf(country), tab: "overview" });
  draw();
  usePageStore.getState().request("leaders", country);
  await pagesSettled();
  draw();
  drawnButton("+ Add leader…").onClick();
  await until(() => {
    const { choices, paragons } = useLeaderPickerStore.getState();
    expect(choices.kind).toBe("ready");
    expect(paragons.kind).toBe("ready");
  });
}

async function openSave(outcome: LGateOutcome | null, players = [PLAYER]): Promise<void> {
  await openWith(OPEN_RESULT, {
    galaxy: {
      countries: COUNTRIES,
      player_country: PLAYER,
      player_countries: players,
      lgate: outcome && { outcome, opened: false },
    },
  });
}

beforeEach(async () => {
  resetStores();
  armSession();
  mockedIpc.getLeaders.mockResolvedValue([leaderView({ id: 10 })]);
  mockedIpc.getLeaderCandidates.mockResolvedValue({ leaders: [], rolled: null });
  mockedIpc.getParagons.mockImplementation(async () => [gray()]);
  await openSave("gray_tempest");
  useGameDataStore.setState({ status: "ready" });
});

it("says when Gray arrives and where to pick a form, before they are added", async () => {
  await openOn(PLAYER);
  expect(row()).toContain(ARRIVES);
  drawnButton("Add Gray");
  const html = draw();
  expect(html).toContain("portrait:gray");
  expect(html).not.toMatch(/dp-row( active)? off/);
});

it("warns of a second Gray without saying what the L-Cluster holds", async () => {
  for (const [outcome, warns] of [
    ["empty", true],
    ["l_drakes", true],
    [null, false],
  ] as const) {
    await openSave(outcome);
    await openOn(PLAYER);
    expect(row().includes(SECOND), String(outcome)).toBe(warns);
    drawnButton("Add Gray");
  }
});

it("greys Gray with the reason wherever they can't be added", async () => {
  const cases: [number, ParagonState, string][] = [
    [OTHER, ABSENT, "Can't be added: only the player can pick a form for them"],
    [PLAYER, { kind: "on_the_way", country: PLAYER }, "Already added: arrives a day into play"],
    [PLAYER, { kind: "on_the_way", country: OTHER }, "Already on the way to Away Empire"],
    [OTHER, { kind: "on_the_way", country: PLAYER }, "Already on the way to Home Empire"],
    [PLAYER, { kind: "joined", country: PLAYER }, "Already in this empire"],
    [PLAYER, { kind: "joined", country: OTHER }, "Serves Away Empire"],
    [PLAYER, { kind: "joined", country: null }, "Already in this save"],
  ];
  for (const [country, at, reason] of cases) {
    await openOn(country, at);
    expect(row()).toContain(reason);
    expect(draw()).toMatch(/dp-row( active)? off/);
    expect(() => drawnButton("Add Gray"), reason).toThrow();
  }
});

it("stays open once Gray is added, with them on the way until undone", async () => {
  await openOn(PLAYER);
  mockedIpc.applyOp.mockImplementationOnce(async () => {
    state = { kind: "on_the_way", country: PLAYER };
    return editResult({ touched_entities: [{ kind: "country", id: PLAYER }] });
  });
  draw();
  drawnButton("Add Gray").onClick();
  await until(() => expect(row()).toContain("Already added: arrives a day into play"));
  expect(mockedIpc.applyOp).toHaveBeenCalledWith({ type: "AddGray", country: PLAYER });
  expect(shown(draw())).toContain("✓ Gray is on the way");
  expect(useInspectorStore.getState().stack).toEqual(pagesOf(PLAYER));
  expect(() => drawnButton("Add Gray")).toThrow();

  mockedIpc.undo.mockImplementationOnce(async () => {
    state = ABSENT;
    return editResult({ touched_entities: [{ kind: "country", id: PLAYER }] });
  });
  await useEditorStore.getState().undo();
  const { target, open } = useLeaderPickerStore.getState();
  // The page hands the open picker a target with the new count, from an effect no test runs.
  open({ ...target!, edits: useOpCheckStore.getState().edits });
  await until(() => expect(row()).toContain(ARRIVES));
  expect(shown(draw())).not.toContain("Gray is on the way");
  drawnButton("Add Gray");
});

it("offers Gray to every player's empire", async () => {
  await openSave(null, [PLAYER, OTHER]);
  for (const country of [PLAYER, OTHER]) {
    await openOn(country);
    expect(row()).toContain(ARRIVES);
    drawnButton("Add Gray");
  }
});

it("stays as it was when the edit is refused", async () => {
  await openOn(PLAYER);
  mockedIpc.applyOp.mockRejectedValueOnce(new Error("refused"));
  draw();
  drawnButton("Add Gray").onClick();
  await until(() => expect(useFileSessionStore.getState().error).not.toBeNull());
  await flush();
  expect(useLeaderPickerStore.getState().added).toBeNull();
  expect(row()).toContain(ARRIVES);
});
