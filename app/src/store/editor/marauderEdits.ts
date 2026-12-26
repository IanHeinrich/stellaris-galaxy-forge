/** A scenario's marauder clans: a home and the two raid bases hyperlaned to it. */
import type { Op } from "../../generated/Op";
import {
  ALL_CLANS_PLACED,
  BASE_SITES,
  BASES_NEED_LANES,
  baseInitializer,
  basesBeside,
  baseSite,
  clanHomes,
  clanInUse,
  clanSystems,
  homeInitializer,
  missingBaseSites,
  nextFreeClan,
  placeBases,
  type BaseSite,
} from "../../lib/scenario/marauder";
import { msg, t } from "../../lib/i18n/index";
import { nextSystemId } from "../../lib/scenario/paint";
import { initializersOp } from "../../lib/systemsBatch";
import { applyOp, systems } from "./editorEdits";

/** Why no clan can be placed, all three being in the galaxy as it stands; null when one can. */
function clansRefusal(): string | null {
  return nextFreeClan(systems()) === null ? t(ALL_CLANS_PLACED) : null;
}

/** The next free clan in the galaxy as it stands, for a builder; it throws the refusal when there is none. */
function freeClan(): number {
  const clan = nextFreeClan(systems());
  if (clan === null) throw new Error(t(ALL_CLANS_PLACED));
  return clan;
}

/** Adds the next free marauder clan at a world point: its home there, two raid bases beside it. */
export function addMarauderClanAt(point: { x: number; y: number }): Promise<boolean> {
  let home = -1;
  return applyOp(
    () => {
      const clan = freeClan();
      home = nextSystemId(systems().values());
      const ops = [
        addSystem(home, point, homeInitializer(clan)),
        ...baseOps(home, point, clan, BASE_SITES, home + 1),
      ];
      return { type: "Batch", description: msg("ops.added_marauder_clan", { clan }), ops };
    },
    { refusal: clansRefusal(), layer: "marauders", select: () => ({ system: home }) },
  );
}

/** Makes `home` and the two `bases` hyperlaned to it the next free marauder clan, in one op. */
export function makeMarauderClan(home: number, bases: [number, number]): Promise<boolean> {
  const lanes = systems().get(home)?.lanes ?? [];
  const linked = bases.every((base) => lanes.some((lane) => lane.to === base));
  return applyOp(
    () => {
      const clan = freeClan();
      const [second, third] = [...bases].sort((a, b) => a - b);
      return initializersOp([
        [home, homeInitializer(clan)],
        [second, baseInitializer(clan, 2)],
        [third, baseInitializer(clan, 3)],
      ]);
    },
    { refusal: clansRefusal() ?? (linked ? null : t(BASES_NEED_LANES)), layer: "marauders" },
  );
}

/** Sets every system of clan `clan` back to random, in one op. */
export async function removeMarauderClan(clan: number): Promise<boolean> {
  if (clanSystems(clan, systems()).length === 0) return false;
  return applyOp(() => {
    const entries = clanSystems(clan, systems()).map((id) => [id, null] as const);
    return entries.length === 0 ? null : initializersOp(entries);
  });
}

/** Renumbers the clan `home` heads, its bases with it, in one op; refused when `to` is in use. */
export async function renumberMarauderClan(home: number, to: number): Promise<boolean> {
  const system = systems().get(home);
  if (!system?.marauder || !("home" in system.marauder)) return false;
  const taken = (clanHomes(systems()).get(to) ?? []).some((id) => id !== home);
  return applyOp(
    () => {
      const now = systems().get(home);
      if (!now) return null;
      return initializersOp([
        [home, homeInitializer(to)],
        ...basesBeside(now, systems()).map(
          (base) => [base.id, baseInitializer(to, baseSite(base))] as const,
        ),
      ]);
    },
    { refusal: taken ? clanInUse(to) : null },
  );
}

/** Adds the raid bases `home` is missing beside it, each hyperlaned to it. */
export async function addMarauderBases(home: number): Promise<boolean> {
  const system = systems().get(home);
  if (!system?.marauder || !("home" in system.marauder)) return false;
  if (missingBaseSites(system, systems()).length === 0) return true;
  let complete = false;
  const added = await applyOp(() => {
    const now = systems().get(home);
    if (!now?.marauder || !("home" in now.marauder)) return null;
    const clan = now.marauder.home;
    const sites = missingBaseSites(now, systems());
    complete = sites.length === 0;
    if (complete) return null;
    return {
      type: "Batch",
      description: msg("ops.added_marauder_outposts", { clan }),
      ops: baseOps(home, now, clan, sites, nextSystemId(systems().values())),
    };
  });
  return added || complete;
}

function addSystem(id: number, point: { x: number; y: number }, initializer: string): Op {
  return {
    type: "AddSystem",
    system: id,
    x: point.x,
    y: point.y,
    name: null,
    initializer,
    spawn_weight: null,
    spawn_script: null,
  };
}

/** The bases of `sites` placed about `home`, numbered from `firstId`, and the lanes from the home to them. */
function baseOps(
  home: number,
  at: { x: number; y: number },
  clan: number,
  sites: readonly BaseSite[],
  firstId: number,
): Op[] {
  const bases = placeBases(at, sites, systems().values());
  const ops: Op[] = bases.map((base, i) =>
    addSystem(firstId + i, base, baseInitializer(clan, base.site)),
  );
  ops.push({ type: "AddLanes", from: home, to: bases.map((_, i) => [firstId + i, false]) });
  return ops;
}
