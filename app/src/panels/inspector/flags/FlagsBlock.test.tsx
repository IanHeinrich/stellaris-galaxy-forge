import { renderToStaticMarkup } from "react-dom/server";
import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("zustand", () => import("../../../test/zustandSnapshot"));

import { bindStores } from "../../../store/bindStores";
import { openFixtureScenario } from "../../../store/editorFixture";
import { editResult, OPEN_RESULT } from "../../../store/fixture";
import { useGameDataStore } from "../../../store/gameDataStore";
import { armSession, resetStores } from "../../../store/storeFixture";
import { dayOneFlags, systemNode } from "../../../test/builders";
import { lastDrawn } from "../../../test/drawn";
import { mockedIpc } from "../../../test/ipc";
import { until } from "../../../test/wait";
import { openWith } from "../../../test/session";
import { FlagsBlock } from "./FlagsBlock";
import { FlagSpreadBlock } from "./FlagSpreadBlock";
import { PrecursorRegionsBlock } from "./PrecursorRegionsBlock";
import { SystemFlags } from "./SystemFlags";
import { described } from "../../../test/builders";
import { useFlagPickerStore } from "../../../store/pickers/flagPickerStore";
import { PickerOpener } from "../entity/picker/PickerMenu";
import { PickerWindows } from "../../../test/pickerWindows";
import { WAITING, failed } from "../../../lib/read";

bindStores();

/** 2206.11.01 in the hours a save writes. */
const NOV_FIRST = (2206 * 360 + 300) * 24 + 43_800_000;

const FLAGS = [
  ...dayOneFlags("first_contact_event"),
  { name: "recent_envoy_cooldown", value: { kind: "timed" as const, date: NOV_FIRST, days: 30 } },
];

const PRECURSORS = [
  { key: "precursor_1", name: "Vultaum" },
  { key: "precursor_2", name: "Yuht" },
];

const SYSTEM = systemNode({ id: 1, flags: dayOneFlags("precursor_1", "guardian") });

beforeEach(async () => {
  resetStores();
  armSession();
  await openWith(OPEN_RESULT, { galaxy: { systems: [SYSTEM] } });
  useGameDataStore.setState({ status: "ready", precursors: PRECURSORS });
});

const country = () =>
  renderToStaticMarkup(
    <FlagsBlock holder={{ kind: "country", country: 0 }} flags={FLAGS} system={null} />,
  );

describe("a Flags block", () => {
  it("lists each flag by name with the date it was set, or its days left on the save's date", () => {
    const html = country();
    expect(html).toContain('aria-label="Flags · 2"');
    expect(html).toContain("first_contact_event");
    expect(html).toContain("2200.01.01");
    expect(html).toContain("timed, 15 days left");
    expect(html).toContain('aria-label="Remove recent_envoy_cooldown"');
    expect(html).toContain("Add flag…");
  });

  it("names the empire the window adds to, and only what it does for the galaxy's own", () => {
    const title = () => /<h1>([^<]*)<\/h1>/.exec(renderToStaticMarkup(<PickerWindows />))?.[1];
    const open = () =>
      (lastDrawn(({ type }) => type === PickerOpener, "the opener").onOpen as () => void)();
    renderToStaticMarkup(
      <FlagsBlock
        holder={{ kind: "country", country: 0 }}
        name="Ti Zru Conservers"
        flags={FLAGS}
        system={null}
      />,
    );
    open();
    expect(title()).toBe("Add a flag to Ti Zru Conservers");
    useFlagPickerStore.getState().close();
    renderToStaticMarkup(<FlagsBlock holder={{ kind: "galaxy" }} flags={FLAGS} system={null} />);
    open();
    expect(title()).toBe("Add a flag");
  });

  it.each([
    ["is being read", WAITING, "Reading the flags…"],
    ["couldn't be read", failed("busy"), "Couldn&#x27;t read this list: busy"],
  ])("offers a typed name while the catalogue %s", (_name, choices, said) => {
    country();
    (lastDrawn(({ type }) => type === PickerOpener, "the opener").onOpen as () => void)();
    useFlagPickerStore.setState({ choices });
    expect(renderToStaticMarkup(<PickerWindows />)).not.toContain("Add “");
    useFlagPickerStore.setState({ query: "my_flag" });
    const html = renderToStaticMarkup(<PickerWindows />);
    expect(html).toContain("Add “my_flag”");
    expect(html).toContain(said);
    expect(html).not.toContain("Nothing in your game sets or tests it");
  });

  it("only lists the flags where the document doesn't edit them", async () => {
    await openFixtureScenario();
    const html = country();
    expect(html).toContain("first_contact_event");
    expect(html).not.toContain("Remove first_contact_event");
    expect(html).not.toContain("Add flag…");
  });
});

describe("a long Flags block", () => {
  it("lists the first eight with a button for the rest, and lets a name break after its underscores", () => {
    const many = dayOneFlags(...Array.from({ length: 20 }, (_, i) => `painted_galaxy_flag_${i}`));
    const html = renderToStaticMarkup(
      <FlagsBlock holder={{ kind: "galaxy" }} flags={many} system={null} />,
    );
    expect(html.match(/class="flag-row"/g)).toHaveLength(8);
    expect(html).toContain("Show 12 more");
    expect(html).toContain("painted_<wbr/>galaxy_<wbr/>flag_<wbr/>0");
  });
});

describe("a save system's flags", () => {
  it("show its precursor regions as checkboxes, and leave the region flags out of the list", () => {
    const html = renderToStaticMarkup(<SystemFlags system={SYSTEM} />);
    expect(html).toContain('aria-label="Precursor regions"');
    expect(html).toContain("Vultaum");
    expect(html).not.toContain("Yuht");
    expect(html).toMatch(/type="checkbox" checked=""[^>]*\/>.*Vultaum/);
    expect(html).toContain('aria-label="Flags · 1"');
    expect(html).toContain("guardian");
    expect(html).not.toContain('flag-name mono">precursor_<wbr/>1');
    expect(html).toContain('flag-name mono">guardian</span>');
    expect(html).toContain('aria-label="Select systems with guardian"');
    expect(html).toContain('aria-label="Select the Vultaum region"');
  });
});

describe("a selection's flags", () => {
  const SENDS = { lock: { sending: false }, where: null, report: () => undefined };
  const systems = [
    systemNode({ id: 1, flags: dayOneFlags("precursor_1", "guardian") }),
    systemNode({ id: 2, flags: dayOneFlags("guardian", "tiyanki_spawn_system") }),
    systemNode({ id: 3, flags: dayOneFlags("guardian") }),
  ];
  const held = (kind: "system" | "body") =>
    systems.map((s) => ({
      holder: kind === "system" ? { kind, system: s.id } : { kind, body: s.id },
      names: s.flags.map((f) => f.name),
    }));

  it("list each flag any system has, how many have it, and what adds, removes and selects", () => {
    const html = renderToStaticMarkup(
      <FlagSpreadBlock
        kind="system"
        held={held("system")}
        system={null}
        sends={SENDS}
        hidden={(name) => name.startsWith("precursor_")}
      />,
    );
    expect(html).toContain('aria-label="Flags · 2"');
    expect(html).not.toContain("precursor_<wbr/>1");
    expect(html).toMatch(/guardian<\/span><span class="flag-when">3 of 3 have it/);
    expect(html).toContain("tiyanki_<wbr/>spawn_<wbr/>system");
    expect(html).toContain("1 of 3 has it");
    expect(html).toContain("Add to the other 2");
    expect(html).toContain("Remove from 3");
    expect(html).not.toContain("Add to the other 0");
    expect(html).toContain('aria-label="Select systems with guardian"');
    expect(html).toContain("Add flag…");
  });

  it("list a planet selection's flags the same way, without selecting systems", () => {
    const html = renderToStaticMarkup(
      <FlagSpreadBlock kind="body" held={held("body")} system={1} sends={SENDS} />,
    );
    expect(html).toContain('aria-label="Flags · 3"');
    expect(html).toContain("Remove from 3");
    expect(html).not.toContain("Select systems with");
  });

  it("tick a region all of them are in, and leave it unticked where only some are", () => {
    const some = renderToStaticMarkup(<PrecursorRegionsBlock systems={systems} />);
    expect(some).toContain("Vultaum · 1 of 3");
    expect(some).not.toContain('checked=""');
    const all = renderToStaticMarkup(
      <PrecursorRegionsBlock
        systems={systems.map((s) => ({ ...s, flags: dayOneFlags("precursor_1") }))}
      />,
    );
    expect(all).toMatch(/type="checkbox" checked=""[^>]*\/>.*Vultaum · 3 of 3/);
  });
});

describe("a partly ticked region", () => {
  it("puts the rest of the selection in the region on a click", async () => {
    mockedIpc.applyOp.mockResolvedValue(editResult());
    const systems = [1, 2, 3].map((id) =>
      systemNode({ id, flags: id === 1 ? dayOneFlags("precursor_1") : [] }),
    );
    renderToStaticMarkup(<PrecursorRegionsBlock systems={systems} />);
    const box = lastDrawn(
      ({ type, props }) => type === "input" && props.type === "checkbox",
      "the Vultaum checkbox",
    );
    const input = { checked: box.checked as boolean, indeterminate: false };
    (box.ref as (el: typeof input) => void)(input);
    expect(input).toEqual({ checked: false, indeterminate: true });
    input.checked = !input.checked;
    input.indeterminate = false;
    (box.onChange as (e: { currentTarget: typeof input }) => void)({ currentTarget: input });
    await until(() => expect(mockedIpc.applyOp).toHaveBeenCalled());
    expect(mockedIpc.applyOp).toHaveBeenLastCalledWith({
      type: "Batch",
      description: described("Added flag precursor_1 to 2 systems"),
      ops: [2, 3].map((system) => ({
        type: "AddFlag",
        holder: { kind: "system", system },
        name: "precursor_1",
      })),
    });
  });
});
