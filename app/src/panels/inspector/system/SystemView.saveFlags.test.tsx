import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { detailOf } from "../../../store/fixture";

vi.mock("../../../api/ipc");
vi.mock("../../../api/events");
// The row icons come from the map's texture cache, which no test renderer can fill.
vi.mock("../../useTextureUrl", () => ({ useTextureUrl: () => undefined }));
vi.mock("zustand", () => import("../../../test/zustandSnapshot"));

import { kindTitle } from "../../../lib/special";
import { bindStores } from "../../../store/bindStores";
import { useGameDataStore } from "../../../store/gameDataStore";
import { useInspectorStore } from "../../../store/inspectorStore";
import { details, land, open, overview, resetStores, SYSTEM } from "../inspectorFixture";
import { shown } from "../../../test/elements";
import { mockedIpc } from "../../../test/ipc";
import { dayOneFlags } from "../../../test/builders";

bindStores();

afterEach(() => {
  vi.useRealTimers();
});

beforeEach(() => {
  vi.useFakeTimers();
  vi.clearAllMocks();
  resetStores();
});

describe("a save system's flags", () => {
  it("names what each kind means on its chip and filters the flags once there are over twenty", async () => {
    const flags = Array.from({ length: 21 }, (_, i) => `story_flag_${i}`);
    mockedIpc.getSystem.mockImplementation(async (id) => {
      const detail = detailOf(id);
      return { ...detail, system: { ...detail.system, flags: dayOneFlags(...flags) } };
    });
    useGameDataStore.setState({
      special: new Map([
        [
          SYSTEM,
          {
            id: SYSTEM,
            primary: "leviathan",
            kinds: ["leviathan"],
            initializer: "guardian_dragon",
            initializer_known: true,
            source_file: null,
            flags,
            countries: [],
            label: "Dragon",
            label_is_generated_name: false,
          },
        ],
      ]),
    });
    await open("save");
    await land(details());
    useInspectorStore.setState({ sections: { "system.flags": false } });

    const html = overview();
    expect(html).toContain(kindTitle("leviathan"));
    expect(html).toContain("flags: story_flag_0");
    expect(html).toContain('aria-label="Filter 21 flags"');
  });

  it("opens the flags on what galaxy generation hid here, one readable line each", async () => {
    const flags = ["AI_hub", "AI_system_2", "hidden_cutholoid"];
    mockedIpc.getSystem.mockImplementation(async (id) => {
      const detail = detailOf(id);
      return { ...detail, system: { ...detail.system, flags: dayOneFlags(...flags) } };
    });
    useGameDataStore.setState({
      special: new Map([
        [
          SYSTEM,
          {
            id: SYSTEM,
            primary: "contingency",
            kinds: ["contingency", "cutholoid"],
            initializer: "ai_system_02",
            initializer_known: true,
            source_file: null,
            flags,
            countries: [],
            label: "",
            label_is_generated_name: false,
          },
        ],
      ]),
    });
    await open("save");
    await land(details());

    const html = overview();
    expect(shown(html)).toContain(`${kindTitle("contingency")} ${kindTitle("cutholoid")}`);
    expect(html).toContain('<span class="flag-name mono">AI_<wbr/>system_<wbr/>2</span>');
  });

  it("lists the flags of a system that hides nothing in its Flags block, with no lines before them", async () => {
    const flags = ["story_flag"];
    mockedIpc.getSystem.mockImplementation(async (id) => {
      const detail = detailOf(id);
      return { ...detail, system: { ...detail.system, flags: dayOneFlags(...flags) } };
    });
    await open("save");
    await land(details());

    const html = overview();
    const block = html.slice(html.indexOf('aria-label="Flags · 1"'));
    expect(block).toMatch(
      /^aria-label="Flags · 1"><div class="edit-block-title">Flags · 1<\/div><div class="edit-grid"><div class="flag-list">/,
    );
    expect(block).toContain('<span class="flag-name mono">story_<wbr/>flag</span>');
    expect(html).not.toContain("Contingency hub");
  });
});
