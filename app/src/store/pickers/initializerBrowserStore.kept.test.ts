/** What the initializer browser keeps on this machine: its default, its pins and the recent picks. */
import { beforeEach, describe, expect, it, vi } from "vitest";
import { stubPrefs } from "../../test/prefs";
import { useInitializerBrowserStore } from "./initializerBrowserStore";

const stored = new Map<string, string>();

const browser = () => useInitializerBrowserStore.getState();

beforeEach(() => {
  stubPrefs(stored);
  useInitializerBrowserStore.setState({ pinned: [], recent: [], defaultKey: null });
});

describe("setDefault", () => {
  it("remembers the machine's default and clears it back to random", () => {
    browser().setDefault("sol_system");
    expect(browser().defaultKey).toBe("sol_system");
    expect(JSON.parse(stored.get("sgf.initializers.default") ?? "null")).toBe("sol_system");

    browser().setDefault(null);
    expect(browser().defaultKey).toBe(null);
    expect(JSON.parse(stored.get("sgf.initializers.default") ?? '"kept"')).toBe(null);
  });
});

describe("togglePin", () => {
  it("pins, unpins and persists", () => {
    browser().togglePin("sol_system");
    expect(browser().pinned).toEqual(["sol_system"]);
    expect(JSON.parse(stored.get("sgf.initializers.pinned") ?? "[]")).toEqual(["sol_system"]);

    browser().togglePin("sol_system");
    expect(browser().pinned).toEqual([]);
    expect(JSON.parse(stored.get("sgf.initializers.pinned") ?? "[]")).toEqual([]);
  });
});

describe("the pins and recent picks", () => {
  it("are read back under the keys they were saved to", async () => {
    stored.set("sgf.initializers.pinned", JSON.stringify(["sol_system", "basic_init_01"]));
    stored.set("sgf.initializers.recent", JSON.stringify(["empire_init_01"]));
    stored.set("sgf.initializers.default", JSON.stringify("sol_system"));
    vi.resetModules();

    const fresh = (await import("./initializerBrowserStore")).useInitializerBrowserStore.getState();
    expect(fresh.pinned).toEqual(["sol_system", "basic_init_01"]);
    expect(fresh.recent).toEqual(["empire_init_01"]);
    expect(fresh.defaultKey).toBe("sol_system");
  });

  it("start empty when nothing was saved, or what was is not a list of keys", async () => {
    stored.set("sgf.initializers.pinned", JSON.stringify([1, 2]));
    vi.resetModules();

    const fresh = (await import("./initializerBrowserStore")).useInitializerBrowserStore.getState();
    expect(fresh.pinned).toEqual([]);
    expect(fresh.recent).toEqual([]);
    expect(fresh.defaultKey).toBe(null);
  });
});
