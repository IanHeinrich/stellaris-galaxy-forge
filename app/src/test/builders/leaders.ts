import type { EmpireSpecies } from "../../generated/EmpireSpecies";
import type { LeaderTierView } from "../../generated/LeaderTierView";
import type { LeaderTraitView } from "../../generated/LeaderTraitView";
import type { LeaderView } from "../../generated/LeaderView";
import type { SpeciesTraitView } from "../../generated/SpeciesTraitView";
import type { SpeciesView } from "../../generated/SpeciesView";
import { name } from "./common";

/** The one `LeaderView` builder: a new scientist with no seat, posting or traits. */
export function leaderView(over: Partial<LeaderView> = {}): LeaderView {
  return {
    id: 14,
    name: name("HUM1_CHR_Haghonon"),
    renamable: true,
    class: "scientist",
    tier: "leader_tier_default",
    level: 1,
    experience: 0,
    age: 43,
    immortal: false,
    hired: "2200.01.01",
    traits: [],
    trait_picks: 0,
    portrait: "human",
    gender: "male",
    species: 1,
    design: null,
    ruler: false,
    heir: false,
    council_seat: null,
    posting: null,
    flags: [],
    ...over,
  };
}

/** The tier `leader_tier_<word>`, the game's mark for it frame `tier` of its sheet. */
export function leaderTierView(
  word: string,
  tier: number,
  over: Partial<LeaderTierView> = {},
): LeaderTierView {
  const rank = word[0].toUpperCase() + word.slice(1);
  return {
    key: `leader_tier_${word}`,
    name: `${rank} Paragon`,
    rank,
    color: null,
    tier,
    mark: `sprite:rank#${tier}`,
    outside_limit: false,
    ...over,
  };
}

/** The trait `leader_trait_<key>`, a scientist's that does nothing, of the lowest it replaces. */
export function leaderTraitView(
  key: string,
  label: string,
  over: Partial<LeaderTraitView> = {},
): LeaderTraitView {
  return {
    key: `leader_trait_${key}`,
    name: label,
    description: null,
    classes: ["scientist"],
    kind: "basic",
    tier: null,
    replaces: [],
    family: over.replaces?.at(-1) ?? `leader_trait_${key}`,
    opposites: [],
    dlcs: [],
    effects: [],
    unlisted: [],
    per_empire: [],
    gain_effect: false,
    icon: `leader_trait:leader_trait_${key}`,
    source: null,
    ...over,
  };
}

/** The trait `trait_<key>`, a free one of any species that does nothing. */
export function speciesTraitView(
  key: string,
  label: string,
  over: Partial<SpeciesTraitView> = {},
): SpeciesTraitView {
  return {
    key: `trait_${key}`,
    name: label,
    description: null,
    kind: "other",
    climate: null,
    cost: 0,
    hidden: false,
    opposites: [],
    barred_classes: [],
    portraits: [],
    put_back_for: [],
    effects: [],
    unlisted: false,
    icon: `leader_trait:trait_${key}`,
    source: null,
    ...over,
  };
}

/** A humanoid species of no family that nobody has pops of. */
export function speciesView(over: Partial<SpeciesView> = {}): SpeciesView {
  return {
    id: 5,
    name: name("SPEC_Korinth"),
    class: "HUM",
    portrait: "human",
    gender: "not_set",
    traits: [],
    pops: 0,
    empires: [],
    base: null,
    relatives: [],
    ...over,
  };
}

/** The one `EmpireSpecies` builder: a founder species with no pops, its traits as its base has them. */
export function empireSpecies(over: Partial<EmpireSpecies> = {}): EmpireSpecies {
  return {
    id: 5,
    name: name("SPEC_Korinth"),
    pops: 0,
    founder: true,
    base: null,
    traits: [],
    gained: [],
    lost: [],
    face: null,
    ...over,
  };
}
