import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

// Flags come from the map's texture cache, which no test renderer can fill.
vi.mock("../../useTextureUrl", () => ({ useTextureUrl: () => undefined }));
vi.mock("zustand", () => import("../../../test/zustandSnapshot"));

import type { SystemNode } from "../../../generated/SystemNode";
import { SAVE_CAPABILITIES } from "../../../lib/capabilities";
import { t } from "../../../lib/i18n";
import { bindStores } from "../../../store/bindStores";
import { applyOp } from "../../../store/editor/editorEdits";
import { useFileSessionStore } from "../../../store/fileSessionStore";
import { countryNode, detailOf, editResult, name } from "../../../store/fixture";
import { useGalaxyStore } from "../../../store/galaxyStore";
import { useGameDataStore } from "../../../store/gameDataStore";
import { useIssuesStore } from "../../../store/issuesStore";
import { damagedPart, detail } from "../../../test/builders";
import { drawnBy, drawnField } from "../../../test/drawn";
import { escaped } from "../../../test/elements";
import { mockedIpc } from "../../../test/ipc";
import { ComboField } from "../../ComboField";
import { details, editRow, land, open, overview, resetStores, SYSTEM } from "../inspectorFixture";
import { questions } from "../../../test/questions";

bindStores();

afterEach(() => {
  vi.useRealTimers();
});

beforeEach(() => {
  vi.useFakeTimers();
  vi.clearAllMocks();
  resetStores();
});

const country = (id: number, label: string, system_count: number, country_type = "default") =>
  countryNode({ id, name: name(label), name_key: label, system_count, country_type });

const COUNTRIES = [
  country(0, "Terran Federation", 4),
  country(1, "Tzynn Empire", 2),
  country(2, "Blorg Commonality", 9),
  country(3, "Ancient Keepers", 12, "fallen_empire"),
  country(4, "Azizians", 2),
  country(5, "Cave Painters", 1, "primitive"),
  country(6, "Tiyanki", 1, "tiyanki"),
  country(7, "Curators", 1, "enclave"),
];

const OWNER = escaped(t("core.field.owner"));
const UNOWNED = t("entity.empire_field.unowned");
const hasRow = (html: string) => html.includes(`<span class="edit-label">${OWNER}</span>`);

/** Opens the system under test, owned by `owner`. */
async function openOwned(kind: "save" | "scenario", owner: SystemNode["owner"]) {
  mockedIpc.getSystem.mockImplementation(async (id) => {
    const read = detailOf(id);
    return { ...read, system: { ...read.system, owner } };
  });
  await open(kind);
  useGalaxyStore.setState({ countries: new Map(COUNTRIES.map((c) => [c.id, c])) });
  await land(details());
}

it("badges a system laid out for a fallen empire as one only while a fallen empire holds it", async () => {
  useGameDataStore.setState({
    special: new Map([
      [
        SYSTEM,
        {
          id: SYSTEM,
          primary: "fallen_empire",
          kinds: ["fallen_empire", "holy_world"],
          initializer: "fallen_empire_init_01",
          initializer_known: true,
          source_file: null,
          flags: [],
          countries: [],
          label: "Fallen empire",
          label_is_generated_name: false,
        },
      ],
    ]),
  });
  const badges = async (owner: number | null) => {
    await openOwned("save", owner);
    const html = overview();
    return [t("edits.special.fallen_empire.label"), t("edits.special.holy_world.label")].filter(
      (label) => html.includes(`>${label}</span>`),
    );
  };
  expect(await badges(null)).toEqual(["Holy world"]);
  expect(await badges(1)).toEqual(["Holy world"]);
  expect(await badges(3)).toEqual(["Fallen empire", "Holy world"]);
});

const draw = () => drawnBy(overview);
const combo = () => drawnField(ComboField, t("core.field.owner"));

/** Draws the page until the core has answered whether the system can change hands. */
async function drawAnswered(): Promise<string> {
  draw();
  await vi.advanceTimersByTimeAsync(0);
  return draw();
}

describe("the Owner row", () => {
  it("names an owner that can't be read as damaged, and says why it can't change", async () => {
    const refused = "Red Giant Empire #9 is damaged, so this can't be done. See Issues.";
    mockedIpc.checkOp.mockResolvedValue(detail(refused));
    await openOwned("save", 9);
    useIssuesStore.setState({ issues: [damagedPart("country 9", "Red Giant Empire #9")] });
    const html = await drawAnswered();
    expect(editRow(html, OWNER)).toContain('value="Red Giant Empire #9 (damaged)"');
    expect(html).toContain("<span>Red Giant Empire #9 (damaged)</span>");
    expect(combo().disabledReason).toBe(refused);
  });

  it("shows the owner above the position, beside the link to its page", async () => {
    await openOwned("save", 0);
    const html = await drawAnswered();
    const row = editRow(html, OWNER);
    expect(row).toContain('value="Terran Federation"');
    expect(row).not.toContain("disabled");
    expect(html.indexOf(`<span class="edit-label">${OWNER}`)).toBeLessThan(
      html.indexOf('aria-label="Position"'),
    );
    expect(html).toContain(
      escaped(t("system.head.open_owner_title", { name: "Terran Federation" })),
    );
  });

  it("is left out of a scenario and a save that can't change owners", async () => {
    await openOwned("scenario", 0);
    expect(hasRow(draw())).toBe(false);

    await openOwned("save", 0);
    expect(hasRow(draw())).toBe(true);
    useFileSessionStore.setState({
      capabilities: { ...SAVE_CAPABILITIES, set_system_owner: false },
    });
    expect(hasRow(draw())).toBe(false);
  });

  it("offers the other territory holders in the Empires tab's order", async () => {
    await openOwned("save", 0);
    draw();
    expect(combo().items.map((item) => item.label)).toEqual([
      UNOWNED,
      "Blorg Commonality",
      "Azizians",
      "Tzynn Empire",
      "Ancient Keepers",
    ]);
  });

  it("shows an unowned system as Unowned, and offers only the empires", async () => {
    await openOwned("save", null);
    const row = editRow(await drawAnswered(), OWNER);
    expect(row).toContain(`value="${UNOWNED}"`);
    expect(row).not.toContain("disabled");
    expect(combo().items.map((item) => item.label)).toEqual([
      "Blorg Commonality",
      "Terran Federation",
      "Azizians",
      "Tzynn Empire",
      "Ancient Keepers",
    ]);
  });

  it("asks the core nothing about an unowned system until an empire is picked", async () => {
    mockedIpc.checkOp.mockResolvedValue(detail("it has no outpost design"));
    await openOwned("save", null);
    expect(editRow(await drawAnswered(), OWNER)).not.toContain("disabled");
    expect(mockedIpc.checkOp).not.toHaveBeenCalled();
  });

  it("goes by the install's country types where it has them", async () => {
    useGameDataStore.setState({
      countryTypes: new Map([
        [
          "default",
          {
            name: "default",
            is_space_critter: false,
            space_creatures: false,
            generate_borders: false,
            is_enclave: false,
            fallen_empire: false,
            awakened: false,
            playable: true,
            leviathan: false,
          },
        ],
      ]),
    });
    await openOwned("save", 0);
    draw();
    expect(combo().items.map((item) => item.label)).toEqual([UNOWNED, "Ancient Keepers"]);
  });

  it("sends the one op when an empire is picked", async () => {
    await openOwned("save", 0);
    draw();
    mockedIpc.applyOp.mockResolvedValue(editResult());
    combo().onPick("2");
    await vi.advanceTimersByTimeAsync(0);
    expect(mockedIpc.applyOp).toHaveBeenCalledExactlyOnceWith({
      type: "SetSystemOwner",
      system: SYSTEM,
      country: 2,
    });
  });

  it("makes the system unowned without a question", async () => {
    await openOwned("save", 0);
    draw();
    mockedIpc.applyOp.mockResolvedValue(editResult());
    combo().onPick(combo().items[0].key);
    await vi.advanceTimersByTimeAsync(0);
    expect(questions).not.toHaveBeenCalled();
    expect(mockedIpc.applyOp).toHaveBeenCalledExactlyOnceWith({
      type: "SetSystemOwner",
      system: SYSTEM,
      country: null,
    });
  });

  it("disables only Unowned, with its reason, where the core refuses only that", async () => {
    mockedIpc.checkOp.mockImplementation(async (op) =>
      op.type === "SetSystemOwner" && op.country === null ? detail("it has a colony") : null,
    );
    await openOwned("save", 0);
    expect(editRow(await drawAnswered(), OWNER)).not.toContain("disabled");
    const [unowned, ...empires] = combo().items;
    expect(unowned).toMatchObject({ label: UNOWNED, disabledReason: "it has a colony" });
    expect(empires.every((item) => item.disabledReason === undefined)).toBe(true);
  });

  it("leaves the reason a pick was refused for the status bar", async () => {
    await openOwned("save", 0);
    draw();
    mockedIpc.applyOp.mockRejectedValue({ kind: "op", message: detail("not this one") });
    combo().onPick("2");
    await vi.advanceTimersByTimeAsync(0);
    expect(useFileSessionStore.getState().error).toContain("not this one");
  });

  it("is disabled with the reason no empire can take the system, until an edit", async () => {
    mockedIpc.checkOp.mockResolvedValue(detail("not this system"));
    await openOwned("save", 0);
    const row = editRow(await drawAnswered(), OWNER);
    expect(row).toContain("disabled");
    expect(row).toContain('title="not this system"');
    expect(mockedIpc.checkOp.mock.calls.map(([op]) => op)).toEqual([
      { type: "SetSystemOwner", system: SYSTEM, country: 2 },
      { type: "SetSystemOwner", system: SYSTEM, country: null },
    ]);

    mockedIpc.checkOp.mockResolvedValue(null);
    mockedIpc.applyOp.mockResolvedValue(editResult());
    await applyOp({ type: "MoveSystem", system: 5, x: 1, y: 1 });
    expect(editRow(await drawAnswered(), OWNER)).not.toContain("disabled");
  });
});
