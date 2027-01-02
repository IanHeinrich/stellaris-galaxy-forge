import type { ReactNode } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("zustand", () => import("../../test/zustandSnapshot"));
// The menu stands open, as a press on its label leaves it.
vi.mock("./Menu", async (original) => ({
  ...(await original<typeof import("./Menu")>()),
  Menu: ({ children }: { children: (close: () => void) => ReactNode }) => children(() => undefined),
}));

import { gameDataSummary, OPEN_RESULT } from "../../store/fixture";
import { useGameDataStore } from "../../store/gameDataStore";
import { resetStores } from "../../store/storeFixture";
import { detail } from "../../test/builders";
import { drawnBy } from "../../test/drawn";
import { GameDataPanel } from "./GameDataPanel";
import { armGameData, loadGameData } from "../../store/gameDataFixture";
import { useGalaxyStore } from "../../store/galaxyStore";
import { mockedIpc } from "../../test/ipc";

const panel = () => drawnBy(() => renderToStaticMarkup(<GameDataPanel />));

beforeEach(resetStores);

describe("the game data panel", () => {
  it("lists the mods first, then what couldn't be read, and folds the overrides away", () => {
    useGameDataStore.setState({
      status: "ready",
      summary: gameDataSummary({
        mods: [{ id: "1", name: "Planetary Diversity", dir: "C:/mods/1", status: "loaded" }],
        diagnostics: [
          { kind: "override", message: detail("pc_barren comes from Planetary Diversity") },
          { kind: "parse_error", message: detail("Couldn't read 00_events.txt") },
        ],
      }),
    });
    const html = panel();
    const at = (text: string) => {
      expect(html).toContain(text);
      return html.indexOf(text);
    };
    expect(at("Mods · 1")).toBeLessThan(at("Diagnostics · 1"));
    expect(at("Couldn&#x27;t read 00_events.txt")).toBeLessThan(at("Overrides · 1"));
    expect(html).toMatch(/<button[^>]* aria-expanded="false">.*?Overrides · 1<\/button>/);
    expect(html).not.toContain("pc_barren comes from");
    expect(html, "the kind's key").not.toContain("parse_error");
  });

  it("says what couldn't be read after the game data loaded, until it is read", async () => {
    armGameData();
    useGalaxyStore.getState().load(OPEN_RESULT.galaxy);
    await loadGameData();
    const { refreshSpecial, fetchTexts } = useGameDataStore.getState();
    mockedIpc.getSpecialSystems.mockRejectedValueOnce(new Error("Couldn't sort the systems"));
    mockedIpc.getGameTexts.mockRejectedValueOnce(new Error("Couldn't read the texts"));
    await refreshSpecial();
    await fetchTexts(["requires_gas_giant"]);
    expect(panel()).toContain("Couldn&#x27;t sort the systems");
    expect(panel()).toContain("Couldn&#x27;t read the texts");

    await refreshSpecial();
    await fetchTexts(["requires_star"]);
    expect(panel()).not.toContain("Couldn&#x27;t sort the systems");
    expect(panel(), "another text was read, not that one").toContain(
      "Couldn&#x27;t read the texts",
    );
    await fetchTexts(["requires_gas_giant"]);
    expect(panel()).not.toContain("Couldn&#x27;t read the texts");
  });
});
