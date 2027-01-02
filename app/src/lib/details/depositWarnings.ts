/**
 * What the game takes away on its next month tick after a deposit edit on a colony, as the
 * sentences the planet page asks the user to confirm. The save stores no district caps, so
 * a cap is what the planet's deposits add up to, and "may" says when something else adds to it.
 */
import type { DepositTypeView } from "../../generated/DepositTypeView";
import type { DistrictCap } from "../../generated/DistrictCap";
import type { PlanetPage } from "../../generated/PlanetPage";
import type { PlanetPageDeposit } from "../../generated/PlanetPageDeposit";
import { displayNameIn, readableKey, type Names } from "../names";
import { msg, t, type MessageKey } from "../i18n";

export const TERRAFORMING_NOTE: MessageKey = "details.deposit_warning.terraforming";

/** The deposit the page removes from a row: its last not being cleared, else its last. */
export function removalTarget(
  page: PlanetPage,
  kind: string,
  swapType: string | null,
): PlanetPageDeposit | null {
  const held = page.deposits.filter((d) => d.kind === kind && d.swap_type === swapType);
  const cleared = new Set(page.clearing.map((c) => c.deposit));
  const free = held.filter((d) => !cleared.has(d.id));
  return free[free.length - 1] ?? held[held.length - 1] ?? null;
}

/** Every localisation key the warnings name, for one read. */
export function warningNameKeys(page: PlanetPage): string[] {
  const colony = page.colony;
  return [
    ...(colony?.districts.map((d) => d.kind) ?? []),
    ...(colony?.zones ?? []),
    ...(colony?.buildings ?? []),
    ...page.clearing.flatMap((c) => c.cost.map(([resource]) => resource)),
  ];
}

function depositName(kind: string, views: ReadonlyMap<string, DepositTypeView>): string {
  return views.get(kind)?.name ?? readableKey(kind);
}

/** `district_generator` as the game names it, "Generator District", counted. */
function districts(names: Names, key: string, n: number): string {
  const name =
    names.get(key) ??
    t("details.deposit_warning.district_name", {
      name: readableKey(key.replace(/^district_/, "")),
    });
  return t("details.deposit_warning.named_count", { n, name });
}

/** What the planet's deposits add to one cap, `except` one of them. */
function depositCap(
  page: PlanetPage,
  views: ReadonlyMap<string, DepositTypeView>,
  key: string,
  except: number | null,
): number {
  let total = 0;
  for (const deposit of page.deposits) {
    if (deposit.id === except) continue;
    for (const effect of views.get(deposit.kind)?.effects ?? []) {
      if (effect.key === key) total += effect.value;
    }
  }
  return total;
}

/**
 * The districts an edit that changes caps by `changes` may cost, `before` being what the
 * deposits add to each cap now. A district type's cap is taken to be its deposits' sum: the
 * game demolishes what is built over the new sum, and "may" does so when more is built than
 * the deposits alone allow, so something else adds to the cap. The total cap depends on the
 * planet's size too, so a cut to it always "may" demolish.
 */
function capWarnings(
  page: PlanetPage,
  views: ReadonlyMap<string, DepositTypeView>,
  names: Names,
  caps: readonly DistrictCap[],
  changes: readonly { key: string; value: number }[],
  except: number | null,
): string[] {
  const colony = page.colony;
  if (colony === null) return [];
  const warnings: string[] = [];
  for (const { key, value } of changes) {
    if (value >= 0) continue;
    const cap = caps.find((cap) => cap.key === key);
    if (cap === undefined || cap.uncapped.includes(page.class)) continue;
    if (cap.district === null) {
      const built = colony.districts.reduce((n, d) => n + d.level, 0);
      const n = Math.min(-value, built);
      if (n > 0) {
        warnings.push(
          t("details.deposit_warning.may_demolish", { what: msg("counts.district", { n }) }),
        );
      }
      continue;
    }
    const pooled = colony.districts.filter((d) => cap.counts.includes(d.kind));
    const built = pooled.reduce((n, d) => n + d.level, 0);
    const before = depositCap(page, views, key, null);
    const after = depositCap(page, views, key, except) + (except === null ? value : 0);
    const n = Math.min(-value, built - Math.max(after, 0));
    if (n <= 0) continue;
    const what =
      pooled.length === 1 ? districts(names, pooled[0].kind, n) : t("counts.district", { n });
    warnings.push(
      t(
        built <= before
          ? "details.deposit_warning.demolishes"
          : "details.deposit_warning.may_demolish",
        { what },
      ),
    );
  }
  return warnings;
}

/** "750 Energy Credits and 250 Minerals". */
function costText(cost: readonly [string, number][], names: Names): string {
  return cost
    .map(([resource, n]) =>
      t("details.deposit_warning.cost_item", { amount: n, name: displayNameIn(names, resource) }),
    )
    .reduce((all, item) => t("details.deposit.and", { first: all, second: item }));
}

/** What removing `deposit` from the page's planet costs the colony, one sentence each. */
export function removalWarnings(
  page: PlanetPage,
  deposit: PlanetPageDeposit,
  views: ReadonlyMap<string, DepositTypeView>,
  names: Names,
): string[] {
  const name = depositName(deposit.kind, views);
  const warnings: string[] = [];
  const clearing = page.clearing.find((c) => c.deposit === deposit.id);
  if (clearing !== undefined) {
    const spent =
      clearing.cost.length === 0
        ? t("details.deposit_warning.resources")
        : costText(clearing.cost, names);
    warnings.push(t("details.deposit_warning.being_cleared", { name, spent }));
  }
  const view = views.get(deposit.kind);
  const lost = (view?.effects ?? []).map((e) => ({
    key: e.key,
    value: -e.value,
  }));
  warnings.push(...capWarnings(page, views, names, view?.district_caps ?? [], lost, deposit.id));
  const colony = page.colony;
  if (colony === null) return warnings;
  const left = new Set(page.deposits.filter((d) => d.id !== deposit.id).map((d) => d.kind));
  const built = new Set([...colony.zones, ...colony.buildings]);
  for (const need of view?.needed_by ?? []) {
    if (!built.has(need.key) || !need.classes.includes(page.class)) continue;
    if (need.deposits.some((kind) => left.has(kind))) continue;
    warnings.push(
      t("details.deposit_warning.needs", { building: displayNameIn(names, need.key), name }),
    );
  }
  return warnings;
}

/** What adding a deposit of type `kind` to the page's planet costs the colony. */
export function addWarnings(
  page: PlanetPage,
  kind: string,
  views: ReadonlyMap<string, DepositTypeView>,
  names: Names,
): string[] {
  const view = views.get(kind);
  return capWarnings(page, views, names, view?.district_caps ?? [], view?.effects ?? [], null);
}
