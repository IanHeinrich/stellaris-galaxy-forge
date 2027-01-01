import { beforeEach, describe, expect, it } from "vitest";
import type { Op } from "../../generated/Op";
import { ready } from "../../lib/read";
import { CATALOGUE, research } from "../../lib/technologies/technologyFixture";
import { mockedIpc } from "../../test/ipc";
import { editResult } from "../fixture";
import { useGameDataStore } from "../gameDataStore";
import { resetSession } from "../sessionFixture";
import { removeWithDependents, researchWithNeeds, setProgress } from "./researchEdits";

const EMPIRE = 3;

beforeEach(() => {
  resetSession();
  mockedIpc.applyOp.mockReset();
  mockedIpc.applyOp.mockResolvedValue(editResult());
  mockedIpc.getResearch.mockResolvedValue(research());
  useGameDataStore.setState({ technologies: ready([...CATALOGUE]) });
});

const sent = () => mockedIpc.applyOp.mock.calls.map(([op]) => op as Op);
const level = (technology: string, to: number) => ({ technology, level: to });

describe("an edit of an empire's technologies", () => {
  it("researches what one needs first, and it last, which the change log names", async () => {
    await researchWithNeeds(EMPIRE, "tech_endless");
    expect(sent()).toEqual([
      {
        type: "SetTechnologies",
        country: EMPIRE,
        technologies: [level("tech_battleships", 1), level("tech_endless", 1)],
      },
    ]);
  });

  it("removes what relies on one with it", async () => {
    await removeWithDependents(EMPIRE, "tech_hulls");
    expect(sent()).toMatchObject([
      { technologies: [level("tech_endless", 0), level("tech_hulls", 0)] },
    ]);
  });

  it("sends nothing while the standings are another catalogue's", async () => {
    mockedIpc.getResearch.mockResolvedValue(research({ standings: [] }));
    expect(await researchWithNeeds(EMPIRE, "tech_endless")).toBe(false);
    expect(sent()).toEqual([]);
  });
});

describe("the progress of current research", () => {
  it("is set on what the empire still researches, and on nothing else", async () => {
    const gift = { technology: "tech_gift", progress: 1234.5 };
    await setProgress(EMPIRE, "physics", gift, 2000);
    expect(sent()).toMatchObject([
      { area: "physics", research: { technology: "tech_gift", progress: 2000 } },
    ]);
    await setProgress(EMPIRE, "physics", { ...gift, technology: "tech_hulls" }, 3000);
    expect(sent()).toHaveLength(1);
  });
});
