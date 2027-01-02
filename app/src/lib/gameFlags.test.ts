import { describe, expect, it } from "vitest";
import type { FlagRow } from "../generated/FlagRow";
import type { FlagView } from "../generated/FlagView";
import { flagCard, flagReadCard, flagDate, flagTemplate, flagWhen, gameDay } from "./gameFlags";
import { failed, ready } from "./read";

/** The hours the core writes for `date`, from the day count the app reads it as. */
const hoursOf = (date: string) => gameDay(date)! * 24 + 43_800_000;

describe("a flag's date", () => {
  it("reads the hours a save writes as the game's date", () => {
    expect(flagDate(62808000)).toBe("2200.01.01");
    expect(flagDate(hoursOf("2231.09.20"))).toBe("2231.09.20");
  });

  it("counts a timed flag's days left against the save's date, and says when it ran out", () => {
    const set = hoursOf("2206.11.01");
    expect(flagWhen({ kind: "timed", date: set, days: 30 }, "2206.11.16")).toBe(
      "timed, 15 days left",
    );
    expect(flagWhen({ kind: "timed", date: set, days: 10 }, "2206.11.16")).toBe("timed, ran out");
    expect(flagWhen({ kind: "timed", date: set, days: 30 }, null)).toBe("timed, 30 days");
    expect(flagWhen({ kind: "other", text: "yes" }, "2206.11.16")).toBe("yes");
  });
});

const scoped = (name: string, base: string): FlagRow => ({
  level: "planet",
  name,
  label: name,
  set: true,
  template: { kind: "scoped", base, scope: "from" },
  sources: ["vanilla"],
});

describe("a dynamic flag", () => {
  it("is read against the longest template whose base it starts with, an id after", () => {
    const templates = [
      scoped("prospected@from", "prospected"),
      scoped("prospected_by@from", "prospected_by"),
    ];
    expect(flagTemplate("prospected_by16777222", templates)).toBe("prospected_by@from");
    expect(flagTemplate("prospected_by_someone", templates)).toBeNull();
  });
});

describe("a flag's card", () => {
  it("names what its tests allow and block, what sets it and how long it lasts", () => {
    const object = (key: string, label: string | null) => ({ kind: "events", key, label });
    const at = { file: null, display: "events/a.txt:1", line: 1, layer: "vanilla" };
    const view: FlagView = {
      level: "system",
      name: "guardian",
      label: "The Guardian",
      hint: null,
      set: true,
      template: null,
      templates: [],
      sites: [
        {
          action: { kind: "test", role: "allows" },
          at,
          object: object("cat", "Cybrex anomalies"),
          option: null,
          variable: null,
        },
        {
          action: { kind: "test", role: "blocks" },
          at,
          object: object("ev.2", null),
          option: null,
          variable: null,
        },
        {
          action: { kind: "set", lasts: { kind: "days", days: 360 } },
          at,
          object: object("ev.1", "A Find"),
          option: "Keep it",
          variable: null,
        },
      ],
    };
    expect(flagCard("guardian", view)).toEqual({
      label: "guardian",
      category: "The Guardian",
      effects: ["Allows: Cybrex anomalies", "Blocks: ev.2", "Set by: A Find (option Keep it)"],
      note: "Lasts 360 days",
    });
    expect(flagCard("my_flag", null).note).toBe("Nothing in your game sets or tests it");
    expect(flagCard("prospected_by16777222", view, "prospected_by@from").note).toBe(
      "Made from prospected_by@from · Lasts 360 days",
    );
    expect(flagReadCard("guardian", ready(view))).toEqual(flagCard("guardian", view));
    expect(flagReadCard("guardian", failed("busy")).note).toBe(
      "Couldn't read what this flag does: busy",
    );
  });
});
