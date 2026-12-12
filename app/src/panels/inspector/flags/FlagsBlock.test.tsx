import { renderToStaticMarkup } from "react-dom/server";
import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../../../api/ipc");
vi.mock("../../../api/events");
vi.mock("zustand", () => import("../../../test/zustandSnapshot"));

import { bindStores } from "../../../store/bindStores";
import { openFixtureScenario } from "../../../store/editorFixture";
import { OPEN_RESULT } from "../../../store/fixture";
import { useGameDataStore } from "../../../store/gameDataStore";
import { armSession, resetStores } from "../../../store/storeFixture";
import { dayOneFlags, systemNode } from "../../../test/builders";
import { openWith } from "../../../test/session";
import { FLAGS_FOLDED, FlagsBlock } from "./FlagsBlock";
import { SystemFlags } from "./SystemFlags";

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

  it("only lists the flags where the document doesn't edit them", async () => {
    await openFixtureScenario();
    const html = country();
    expect(html).toContain("first_contact_event");
    expect(html).not.toContain("Remove first_contact_event");
    expect(html).not.toContain("Add flag…");
  });
});

describe("a long Flags block", () => {
  it("lists the first dozen with a Show all, and lets a name break after its underscores", () => {
    const many = dayOneFlags(...Array.from({ length: 20 }, (_, i) => `painted_galaxy_flag_${i}`));
    const html = renderToStaticMarkup(
      <FlagsBlock holder={{ kind: "galaxy" }} flags={many} system={null} />,
    );
    expect(html.match(/class="flag-row"/g)).toHaveLength(FLAGS_FOLDED);
    expect(html).toContain("Show all 20");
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
  });
});
