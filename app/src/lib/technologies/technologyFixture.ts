import type { ResearchView } from "../../generated/ResearchView";
import type { TechnologyStanding } from "../../generated/TechnologyStanding";
import type { TechnologyView } from "../../generated/TechnologyView";
import type { UnlockKind } from "../../generated/UnlockKind";
import type { UnlockView } from "../../generated/UnlockView";

export function technology(key: string, over: Partial<TechnologyView> = {}): TechnologyView {
  return {
    key,
    name: key,
    other_names: [],
    description: null,
    icon: null,
    area: "engineering",
    category: "Voidcraft",
    category_icon: null,
    tier: 1,
    cost: 1000,
    repeatable: false,
    most: null,
    rare: false,
    dangerous: false,
    requires: [],
    unlocks: [],
    effects: [],
    givers: [],
    more_givers: 0,
    source: null,
    ...over,
  };
}

function unlock(name: string, kind: UnlockKind, over: Partial<UnlockView> = {}): UnlockView {
  return { name, kind, icon: null, description: null, part: null, ...over };
}

export function standing(over: Partial<TechnologyStanding> = {}): TechnologyStanding {
  return {
    shown_as: null,
    starting: false,
    status: "can_be_offered",
    barred: [],
    unread: [],
    needs: [],
    dependents: [],
    chance: null,
    ...over,
  };
}

/** Hulls lead to battleships, which an endless technology follows, and an event gives the gift. */
export const CATALOGUE: readonly TechnologyView[] = [
  technology("tech_hulls", {
    name: "Corvette Hulls",
    unlocks: [unlock("Corvette", "ship")],
  }),
  technology("tech_battleships", {
    name: "Battleships",
    tier: 3,
    requires: [["tech_hulls"]],
    unlocks: [
      unlock("Battleship", "ship"),
      unlock("Lances", "ship_part", { part: "weapon", description: "A beam." }),
    ],
    effects: [{ name: "Naval Capacity", amount: "+20", icon: null }],
  }),
  technology("tech_endless", {
    name: "Hull Plating",
    tier: 5,
    repeatable: true,
    most: 10,
    requires: [["tech_battleships"]],
  }),
  technology("tech_gift", {
    name: "Artificial Dragonscales",
    area: "physics",
    category: "Materials",
    description: "Plating as strong as a battleship, from a dragon.",
    source: "A Mod",
    other_names: ["Uniform Scales"],
    givers: [
      {
        name: "Dragon Hunt",
        kind: "ascension_perk",
        gives: "researched",
        icon: null,
        description: "Slay one.",
      },
      {
        name: "Sky Dragon Vanquished",
        kind: "event",
        gives: "progress",
        icon: null,
        description: null,
      },
    ],
    more_givers: 3,
  }),
  technology("tech_anti_gravity", {
    name: "Anti-Gravity Engineering",
    area: "society",
    category: "New Worlds",
  }),
];

/** An empire with the hulls, the starting technology and two levels of the endless one. */
export function research(over: Partial<ResearchView> = {}): ResearchView {
  return {
    held: {
      technologies: [
        { technology: "tech_hulls", level: 1 },
        { technology: "tech_anti_gravity", level: 1 },
        { technology: "tech_endless", level: 2 },
      ],
      areas: [
        {
          area: "physics",
          current: { technology: "tech_gift", progress: 1234.5 },
          special_project: false,
          stored: 50,
          options: [],
        },
        { area: "society", special_project: false, stored: 0, options: [] },
        { area: "engineering", special_project: false, stored: 0, options: [] },
      ],
      kept_on_offer: [],
    },
    standings: [
      standing({ status: "researched", dependents: [2] }),
      standing({ status: "tier_locked" }),
      standing({ status: "needs_others", needs: [1] }),
      standing({ status: "from_events" }),
      standing({ status: "researched", starting: true }),
    ],
    tiers: [{ area: "engineering", tier: 3, needs: 6, has: 2 }],
    ...over,
  };
}
