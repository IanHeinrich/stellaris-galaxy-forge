/** An empire's species by family, and the rows a family's species share. */
import type { EmpireSpecies } from "../../generated/EmpireSpecies";
import type { NameTemplate } from "../../generated/NameTemplate";
import { speciesName } from "../names";

/** A species beside the others of its family. */
export interface FamilyMember {
  id: number;
  name: NameTemplate;
  pops: number;
  /** The traits it has and the family's base doesn't. */
  gained: readonly string[];
  /** The traits the base has and it doesn't. */
  lost: readonly string[];
  founder?: boolean;
}

/** The species of a family that differ from its base by the same traits, under one name. */
export interface SpeciesVersion {
  key: number;
  name: string;
  pops: number;
  gained: readonly string[];
  lost: readonly string[];
  /** It is the species the others were made from, always on its own. */
  base: boolean;
  founder: boolean;
  /** Most pops first. */
  species: readonly FamilyMember[];
}

/** A species and those made from it, as one row of an empire's. */
export interface SpeciesFamily {
  /** The id of the species the family comes from, whether or not the empire has pops of it. */
  id: number;
  name: NameTemplate;
  face: EmpireSpecies["face"];
  founder: boolean;
  pops: number;
  /** How many of `species` were made from another. */
  subspecies: number;
  /** Whether the save holds the species the family comes from, so that differences can be told. */
  compared: boolean;
  species: readonly EmpireSpecies[];
}

const total = (list: readonly { pops: number }[]) => list.reduce((sum, { pops }) => sum + pops, 0);

function grouped<T, K>(list: readonly T[], keyOf: (item: T) => K): T[][] {
  const groups = new Map<K, T[]>();
  for (const item of list) {
    const key = keyOf(item);
    const group = groups.get(key);
    if (group === undefined) groups.set(key, [item]);
    else group.push(item);
  }
  return [...groups.values()];
}

const mostPops = <T extends { pops: number }>(idOf: (item: T) => number) => {
  return (a: T, b: T) => b.pops - a.pops || idOf(a) - idOf(b);
};

/** The rows for `members`, of the family that comes from species `base`, most pops first. */
export function speciesVersions(members: readonly FamilyMember[], base: number): SpeciesVersion[] {
  const keyOf = (member: FamilyMember) =>
    JSON.stringify([
      member.id === base,
      speciesName(member),
      [...member.gained].sort(),
      [...member.lost].sort(),
    ]);
  const versions = grouped(members, keyOf).map((alike): SpeciesVersion => {
    const species = [...alike].sort(mostPops((member) => member.id));
    const [first] = species;
    return {
      key: Math.min(...species.map(({ id }) => id)),
      name: speciesName(first),
      pops: total(species),
      gained: first.gained,
      lost: first.lost,
      base: first.id === base,
      founder: species.some(({ founder }) => founder === true),
      species,
    };
  });
  return versions.sort(mostPops((version) => version.key));
}

/** The families of an empire's species, that of its founders first, then most pops first. */
export function speciesFamilies(list: readonly EmpireSpecies[]): SpeciesFamily[] {
  const families = grouped(list, ({ id, base }) => base?.id ?? id).map((species): SpeciesFamily => {
    const id = species[0].base?.id ?? species[0].id;
    const held = species.find((each) => each.id === id);
    const from = held?.name ?? species[0].base?.name;
    const compared = from !== undefined && from.key !== "";
    const largest = [...species].sort(mostPops((each) => each.id));
    return {
      id,
      name: compared ? from : largest[0].name,
      face: held?.face ?? largest.find(({ face }) => face !== null)?.face ?? null,
      founder: species.some(({ founder }) => founder),
      pops: total(species),
      subspecies: species.length - (held === undefined ? 0 : 1),
      compared,
      species,
    };
  });
  const byPops = mostPops<SpeciesFamily>(({ id }) => id);
  return families.sort((a, b) => Number(b.founder) - Number(a.founder) || byPops(a, b));
}
