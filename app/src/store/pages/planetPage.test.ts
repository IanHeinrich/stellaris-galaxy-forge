import { beforeEach, describe, expect, it } from "vitest";

import type { Op } from "../../generated/Op";
import { applyOp } from "../editor/editorEdits";
import { editor, openFixtureSave } from "../editorFixture";
import { editResult, planetPage } from "../fixture";
import { name } from "../../test/builders";
import { mockedIpc } from "../../test/ipc";
import { until } from "../../test/wait";
import { staleAsks } from "./pageFixture";
import { lastAnswer, usePageStore } from "./pageStore";

const getPlanetPage = mockedIpc.getPlanetPage;
const pages = () => usePageStore.getState();
const shown = (id: number) => lastAnswer(pages().held, "planet", id);

/** A star of Alpha Centauri and a world of Sol, whose pages the tests read. */
const STAR = 101;
const WORLD = 3;
const ALPHA = 1;
const SOL = 0;

const RETYPE: Op = { type: "SetStarClass", system: ALPHA, class: "sc_a", bodies: [] };
/** What the backend says a star-type edit, or its undo, rewrote: the system and its star. */
const ALPHA_EDITED = editResult({
  touched_entities: [
    { kind: "system", id: ALPHA },
    { kind: "planet", id: STAR },
  ],
});

async function readPages(): Promise<void> {
  pages().request("planet", STAR);
  pages().request("planet", WORLD);
  await until(() => expect(staleAsks("planet")).toEqual([]));
}

beforeEach(async () => {
  await openFixtureSave();
  pages().clear();
  getPlanetPage.mockImplementation(async (id) =>
    planetPage({ id, system: id === STAR ? ALPHA : SOL, class: "pc_a_star" }),
  );
});

describe("a planet page after an edit", () => {
  it("stays while it is read again after a star-type edit to its system, then is swapped", async () => {
    await readPages();
    const before = shown(STAR);
    mockedIpc.applyOp.mockResolvedValue(ALPHA_EDITED);

    await applyOp(RETYPE);
    expect(shown(STAR)).toBe(before);
    expect(staleAsks("planet")).toEqual([STAR]);

    let answer = (): void => undefined;
    getPlanetPage.mockImplementationOnce(
      () =>
        new Promise((resolve) => {
          answer = () => resolve(planetPage({ id: STAR, system: ALPHA, class: "pc_b_star" }));
        }),
    );
    pages().request("planet", STAR);
    expect(shown(STAR)).toBe(before);
    answer();
    await until(() => expect(shown(STAR)?.class).toBe("pc_b_star"));
    expect(staleAsks("planet")).toEqual([]);
    expect(getPlanetPage).toHaveBeenCalledTimes(3);

    pages().request("planet", STAR);
    expect(getPlanetPage).toHaveBeenCalledTimes(3);
  });

  it("is made stale by an edit that rewrites only one of its moons", async () => {
    const MOON = 4;
    const moon = {
      id: MOON,
      name: name("NAME_Moon"),
      name_key: "NAME_Moon",
      class: "pc_barren",
      size: 6,
    };
    getPlanetPage.mockImplementation(async (id) =>
      planetPage({ id, system: SOL, moons: id === WORLD ? [moon] : [] }),
    );
    pages().request("planet", WORLD);
    await until(() => expect(shown(WORLD)).toBeDefined());

    pages().noteEdit(editResult({ touched_entities: [{ kind: "planet", id: MOON }] }));
    expect(staleAsks("planet")).toEqual([WORLD]);
  });

  it("is made stale by an undo to its system as by the edit", async () => {
    await readPages();
    mockedIpc.undo.mockResolvedValue(ALPHA_EDITED);

    await editor().undo();
    expect(staleAsks("planet")).toEqual([STAR]);

    pages().request("planet", STAR);
    await until(() => expect(staleAsks("planet")).toEqual([]));
    expect(getPlanetPage).toHaveBeenCalledTimes(3);
  });

  it("throws away a page read the edit overtook", async () => {
    let answer = (): void => undefined;
    getPlanetPage.mockImplementationOnce(
      () =>
        new Promise((resolve) => {
          answer = () => resolve(planetPage({ id: STAR, system: ALPHA }));
        }),
    );
    pages().request("planet", STAR);
    pages().noteEdit(ALPHA_EDITED);
    answer();
    await Promise.resolve();

    expect(shown(STAR)).toBeUndefined();
    expect(staleAsks("planet")).toEqual([STAR]);
  });
});
