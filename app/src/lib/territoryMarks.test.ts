import { describe, expect, it } from "vitest";
import {
  coloniesOf,
  emptiedEmpires,
  followedMarks,
  markCounts,
  markRefusal,
  marksOp,
  NO_MARKS,
  sweptMarks,
  type Marks,
  type Recipient,
} from "./territoryMarks";

const UNE = 1;
const BLORG = 2;
const XANID = 3;

const marks = (...pairs: [number, Recipient][]): Marks => new Map(pairs);
const owners = (byId: Record<number, number | null>) =>
  new Map(Object.entries(byId).map(([id, owner]) => [Number(id), { owner }]));

describe("why a system can't be marked", () => {
  it.each([
    ["owned by the empire it would go to", UNE, UNE, undefined, "owned"],
    ["unowned already", null, "unowned", undefined, "unowned"],
    ["its owner's colony there", UNE, "unowned", new Map([[UNE, 1]]), "colony"],
    ["nothing, for another empire's colony there", UNE, "unowned", new Map([[BLORG, 1]]), null],
    ["nothing, while its colonies are unread", UNE, "unowned", undefined, null],
    ["nothing, for a colony going to an empire", UNE, BLORG, new Map([[UNE, 1]]), null],
    ["nothing, for an unowned one going to an empire", null, UNE, undefined, null],
  ] as const)("is %s", (_, owner, to, colonies, refusal) => {
    expect(markRefusal(owner, to, colonies)).toBe(refusal);
  });

  it("counts each country's colonies and passes over worlds without one", () => {
    const planets = [
      { colonised: true, owner: UNE },
      { colonised: true, owner: UNE },
      { colonised: true, owner: BLORG },
      { colonised: false, owner: UNE },
      { colonised: true, owner: null },
    ];
    expect([...coloniesOf(planets)]).toEqual([
      [UNE, 2],
      [BLORG, 1],
    ]);
  });
});

describe("a stroke", () => {
  const never = () => false;

  it("marks when its first system is unmarked, and leaves the marked ones it meets", () => {
    const swept = sweptMarks(marks([2, UNE]), null, [1, 2, 3], UNE, never);
    expect(swept.action).toBe("mark");
    expect([...swept.marks.keys()].sort()).toEqual([1, 2, 3]);
  });

  it("clears when its first system is marked for its recipient, and only such marks", () => {
    const swept = sweptMarks(marks([1, UNE], [2, UNE], [3, BLORG]), null, [1, 2, 3, 4], UNE, never);
    expect(swept.action).toBe("clear");
    expect([...swept.marks]).toEqual([[3, BLORG]]);
  });

  it("marks a system again when it is marked for someone else", () => {
    const swept = sweptMarks(marks([1, BLORG]), null, [1], "unowned", never);
    expect(swept).toEqual({ marks: marks([1, "unowned"]), action: "mark" });
  });

  it("isn't decided by a system it can't mark", () => {
    const swept = sweptMarks(marks([2, UNE]), null, [1, 2], UNE, (id) => id === 1);
    expect(swept).toEqual({ marks: NO_MARKS, action: "clear" });
  });

  it("keeps doing what it began with", () => {
    expect(sweptMarks(marks([2, UNE]), "mark", [2], UNE, never).marks.has(2)).toBe(true);
  });
});

describe("marks after an edit", () => {
  it("follow a renumbered system and drop the ones gone or refused", () => {
    const pairs = [
      [5, 6],
      [7, null],
    ] as const;
    const before = marks([5, UNE], [7, UNE], [8, BLORG], [9, UNE]);
    const kept = followedMarks(before, pairs, (id) => id === 8);
    expect([...kept]).toEqual([
      [6, UNE],
      [9, UNE],
    ]);
  });

  it("are the same map when nothing changed", () => {
    const before = marks([5, UNE]);
    expect(followedMarks(before, [], () => false)).toBe(before);
  });
});

describe("the counts", () => {
  it("are one for each owner and recipient", () => {
    const systems = owners({ 1: BLORG, 2: BLORG, 3: null, 4: UNE });
    expect(markCounts(marks([1, UNE], [3, UNE], [2, UNE], [4, "unowned"]), systems)).toEqual([
      { from: BLORG, to: UNE, n: 2 },
      { from: null, to: UNE, n: 1 },
      { from: UNE, to: "unowned", n: 1 },
    ]);
  });
});

describe("the empires left with no colony", () => {
  const systems = owners({ 1: BLORG, 2: BLORG, 3: UNE, 4: UNE, 5: BLORG });
  const countries = new Map([
    [UNE, { colony_count: 1 }],
    [BLORG, { colony_count: 2 }],
    [XANID, { colony_count: 0 }],
  ]);
  const here = new Map([
    [1, new Map([[BLORG, 1]])],
    [2, new Map([[BLORG, 1]])],
    [3, new Map([[UNE, 1]])],
  ]);
  const emptied = (...pairs: [number, Recipient][]) =>
    emptiedEmpires(marks(...pairs), systems, countries, (id) => here.get(id));

  it("are those whose every colony goes, whoever each goes to", () => {
    expect(emptied([1, UNE])).toEqual([]);
    expect(emptied([1, UNE], [2, XANID])).toEqual([BLORG]);
    expect(emptied([1, XANID], [2, XANID], [3, XANID])).toEqual([BLORG, UNE]);
  });

  it("don't include one that gains a colony in return", () => {
    expect(emptied([1, UNE], [2, UNE], [3, BLORG])).toEqual([]);
  });

  it("include one that gains only systems without a colony", () => {
    expect(emptied([1, UNE], [2, UNE], [4, BLORG])).toEqual([BLORG]);
  });

  it("leave out systems with no colony, and ones becoming unowned", () => {
    expect(emptied([4, XANID], [5, "unowned"])).toEqual([]);
  });
});

describe("the edit", () => {
  const nameOf = (id: number) => `Empire ${id}`;

  it("is the plain op for one mark and none for none", () => {
    expect(marksOp(NO_MARKS, nameOf)).toBeNull();
    expect(marksOp(marks([4, "unowned"]), nameOf)).toEqual({
      type: "SetSystemOwner",
      system: 4,
      country: null,
    });
  });

  it.each([
    ["ops.gave_systems", UNE, UNE],
    ["ops.made_unowned", "unowned", "unowned"],
    ["ops.changed_owners", UNE, "unowned"],
  ] as const)("is one batch described by %s", (key, first, second) => {
    const op = marksOp(marks([4, first], [5, second]), nameOf);
    expect(op).toMatchObject({
      type: "Batch",
      description: { key },
      ops: [{ system: 4 }, { system: 5 }],
    });
  });

  it("keeps the systems of one recipient together, in the order they were marked", () => {
    const op = marksOp(marks([4, UNE], [5, BLORG], [6, UNE], [7, "unowned"], [8, BLORG]), nameOf);
    expect(op).toMatchObject({
      ops: [
        { system: 4, country: UNE },
        { system: 6, country: UNE },
        { system: 5, country: BLORG },
        { system: 8, country: BLORG },
        { system: 7, country: null },
      ],
    });
  });
});
