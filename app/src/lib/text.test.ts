import { afterEach, describe, expect, it } from "vitest";
import { showText } from "./i18n";
import { ENGLISH_TAG } from "./i18n/catalogue";
import { formatDayTime, formatWhen, listed, savedAgo, thousands } from "./text";

const NOW = 1_800_000_000;

/** Noon today, in seconds, so a day before it is yesterday whatever the hour. */
function noonToday(): number {
  const noon = new Date();
  noon.setHours(12, 0, 0, 0);
  return noon.getTime() / 1000;
}

describe("formatDayTime", () => {
  const at = (days: number) => formatDayTime(new Date((noonToday() + days * 86400) * 1000));

  it("names today and yesterday and dates any other day, one still to come included", () => {
    expect(at(0)).toMatch(/^today, .*12.00/);
    expect(at(-1)).toMatch(/^yesterday, .*12.00/);
    expect(at(-3)).toMatch(/^.*\d.*, .*12.00/);
    expect(at(2)).not.toContain("today");
    expect(formatDayTime(new Date("2020-12-08T20:40:00"))).toMatch(/2020, .*40/);
  });
});

describe("listed", () => {
  it("joins with and, without a comma before the last", () => {
    expect(listed([], "and")).toBe("");
    expect(listed(["a"], "and")).toBe("a");
    expect(listed(["a", "b"], "and")).toBe("a and b");
    expect(listed(["a", "b", "c"], "and")).toBe("a, b and c");
  });

  it("joins with or the same way", () => {
    expect(listed(["a"], "or")).toBe("a");
    expect(listed(["a", "b"], "or")).toBe("a or b");
    expect(listed(["Kanthe II", "Kanthe III", "Kanthe IV"], "or")).toBe(
      "Kanthe II, Kanthe III or Kanthe IV",
    );
  });
});

describe("savedAgo", () => {
  it("says how long ago, in the largest whole unit", () => {
    expect(savedAgo(NOW - 20, NOW)).toBe("just now");
    expect(savedAgo(NOW - 60, NOW)).toBe("1 minute ago");
    expect(savedAgo(NOW - 4 * 60 - 30, NOW)).toBe("4 minutes ago");
    expect(savedAgo(NOW - 3 * 3600, NOW)).toBe("3 hours ago");
    expect(savedAgo(NOW - 2 * 86400, NOW)).toBe("2 days ago");
  });
});

describe("in another language", () => {
  afterEach(() => showText(ENGLISH_TAG, null));

  it("counts, groups, lists and dates in the language shown", () => {
    expect(thousands(1600)).toBe("1,600");
    expect(savedAgo(NOW - 60, NOW)).toBe("1 minute ago");
    expect(formatWhen(noonToday() - 86400)).toBe("yesterday");

    showText("de", new Map());
    expect(thousands(1600)).toBe("1.600");
    expect(listed(["a", "b", "c"], "and")).toBe("a, b und c");
    expect(savedAgo(NOW - 3 * 3600, NOW)).toBe("vor 3 Stunden");
    expect(formatWhen(noonToday() - 86400)).toBe("gestern");
  });
});
