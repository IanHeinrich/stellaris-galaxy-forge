import { describe, expect, it } from "vitest";
import type { ReferenceVia } from "../../../../../generated/ReferenceVia";
import type { ScriptRow } from "../../../../../generated/ScriptRow";
import type { ScriptRowKind } from "../../../../../generated/ScriptRowKind";
import { matchingRows, summaryLine } from "./scriptRows";

function row(
  kind: ScriptRowKind,
  name: string,
  overrides: Partial<ScriptRow> = {},
  vias: ReferenceVia[] = ["call"],
): ScriptRow {
  return {
    kind,
    name,
    title: null,
    timing: "unknown",
    fired_by: null,
    sites: [
      {
        location: {
          file: `C:/g/${name}.txt`,
          display: `common/${name}.txt:1`,
          line: 1,
          layer: "vanilla",
        },
        via: vias[0] ?? null,
        token: null,
      },
    ],
    site_count: 1,
    vias,
    pinned: false,
    ...overrides,
  };
}

describe("matchingRows", () => {
  it("filters on the name, the title and the path", () => {
    const rows = [
      row("event", "distar.290", { title: "The Beacon Wakes" }),
      row("event", "distar.291"),
      row("scripted_effect", "swnd_fx_3"),
    ];
    const names = (query: string) => matchingRows(rows, query).map((r) => r.name);
    expect(names("beacon")).toEqual(["distar.290"]);
    expect(names(" DISTAR.291 ")).toEqual(["distar.291"]);
    expect(names("common/swnd_fx_3.txt")).toEqual(["swnd_fx_3"]);
    expect(names("nothing")).toEqual([]);
    const accented = [row("event", "distar.1", { title: "Le Réveil d’Éther" })];
    expect(matchingRows(accented, "reveil d'ether")).toEqual(accented);
  });
});

describe("summaryLine", () => {
  it("names each way in once and then the layer that won", () => {
    const many = row("scripted_effect", "swnd_setup", { site_count: 8 }, [
      "event_target",
      "star_flag",
      "event_target",
    ]);
    expect(summaryLine(many)).toBe("event_target, has_star_flag · vanilla");
    expect(summaryLine(row("scenario_effect", "effect", {}, []))).toBe("vanilla");
  });
});
