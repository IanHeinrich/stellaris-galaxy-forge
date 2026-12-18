import { afterEach, describe, expect, it, vi } from "vitest";

vi.mock("../../api/ipc");
vi.mock("../../api/gamedata", () => import("../../test/textures"));

import { showText, t } from "../../lib/i18n";
import { ENGLISH_TAG } from "../../lib/i18n/catalogue";
import { PSEUDO } from "../../lib/i18n/pseudo";
import { MEGASTRUCTURE_FIXED } from "../../lib/details/megastructureMoves";
import { SAVE_GEOMETRY } from "../../lib/details/saveGeometry";
import { megastructureSummary } from "../../test/builders";
import { systemContext } from "./context";
import { onlyStructure, withStructures } from "./contextFixture";
import { context, SUN, SYSTEM } from "./fixture";
import { documentSubject, readSystemSources, sameSources, SOURCE_FOLLOWS } from "./sources";

afterEach(() => showText(ENGLISH_TAG, null));

describe("the system view's words without game data, when the language changes", () => {
  it("are made again from sources that haven't moved", () => {
    const row = megastructureSummary({ id: 9, kind: "gateway_final", made_body: true });
    const before = withStructures({ ...context({ planets: [SUN] }), geometry: SAVE_GEOMETRY }, [
      row,
    ]);
    expect(before.wormholes.map((w) => w.plateName)).toContain("S5 Wormhole");
    expect(onlyStructure(before).move).toMatchObject({ why: t(MEGASTRUCTURE_FIXED.made) });

    showText(PSEUDO, null);
    const after = systemContext(before);
    expect(after.wormholes.map((w) => w.plateName)).toContain(
      t("details.bypass.plate", { system: "S5", kind: t("details.bypass.wormhole") }),
    );
    expect(onlyStructure(after).move).toMatchObject({ why: t(MEGASTRUCTURE_FIXED.made) });
  });

  it("are read again, as the scene follows the language", () => {
    let refreshed = 0;
    const offs = SOURCE_FOLLOWS.map((follow) => follow.subscribe({ refresh: () => refreshed++ }));
    const before = readSystemSources(SYSTEM, documentSubject());
    showText(PSEUDO, null);
    for (const off of offs) off();
    expect(refreshed).toBeGreaterThan(0);
    expect(sameSources(before, readSystemSources(SYSTEM, documentSubject()))).toBe(false);
  });
});
