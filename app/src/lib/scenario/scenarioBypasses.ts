import type { BypassLink } from "../../generated/BypassLink";
import type { ScenarioBypass } from "../../generated/ScenarioBypass";
import type { ScenarioBypasses } from "../../generated/ScenarioBypasses";
import { PairSet } from "../geometry/pairs";
import { t } from "../i18n";
import { listed } from "../text";
import type { Source } from "../visual/layerGroups";

/** Which group's toggle an endpoint answers to: its initializer's, or the scripts'. */
export function bypassSource(bypass: ScenarioBypass): Source {
  return bypass.source.type === "initializer" ? "initializers" : "scripts";
}

/** Where the reader found an endpoint, as its chip says on hover. */
export function bypassSourceTitle(bypass: ScenarioBypass): string {
  return bypass.source.type === "initializer"
    ? t("edits.bypasses.placed_by_initializer", { key: bypass.source.key })
    : t("edits.bypasses.placed_on_day_one", { event: bypass.source.event });
}

/**
 * A scenario's endpoints as the links the map draws: a wormhole pair once, lower id first, and
 * only where both ends pass their own toggle; a wormhole whose partner is filtered out, like one
 * with no partner at all, draws as the marker on its own system; everything else where it stands.
 */
export function bypassLinks(
  bypasses: ScenarioBypasses | null,
  initializers: boolean,
  dayOne: boolean,
): BypassLink[] {
  const links: BypassLink[] = [];
  const paired = new PairSet();
  const all = bypasses?.bypasses ?? [];
  const shown = new Set<ScenarioBypass>(
    all.filter((bypass) => (bypassSource(bypass) === "initializers" ? initializers : dayOne)),
  );
  const farEndShown = (system: number, partner: number): boolean =>
    all.some(
      (other) =>
        other.system === partner &&
        other.kind.type === "wormhole" &&
        other.partner === system &&
        shown.has(other),
    );
  for (const bypass of all) {
    if (!shown.has(bypass)) continue;
    const { kind, system, partner } = bypass;
    if (kind.type === "gateway") {
      links.push({ type: "gateway", system, active: !kind.ruined });
    } else if (kind.type === "other") {
      links.push({ type: "other", system, kind: kind.kind });
    } else if (partner === null || !farEndShown(system, partner)) {
      links.push({ type: "other", system, kind: "wormhole" });
    } else {
      if (paired.has(system, partner)) continue;
      paired.add(system, partner);
      links.push({ type: "wormhole", a: Math.min(system, partner), b: Math.max(system, partner) });
    }
  }
  return links;
}

/** The endpoints one system carries, in the order the readers found them. */
export function bypassesOf(
  bypasses: ScenarioBypasses | null,
  system: number,
): readonly ScenarioBypass[] {
  return bypasses?.bypasses.filter((bypass) => bypass.system === system) ?? [];
}

/** What the galaxy panel says about the bypasses the game places wherever it likes; null for none. */
export function randomBypassLine(bypasses: ScenarioBypasses | null): string | null {
  if (bypasses === null) return null;
  const parts: string[] = [];
  if (bypasses.random_wormhole_pairs > 0) {
    parts.push(t("counts.wormhole_pair", { n: bypasses.random_wormhole_pairs }));
  }
  if (bypasses.random_gateways > 0)
    parts.push(t("counts.gateway", { n: bypasses.random_gateways }));
  const random =
    parts.length === 0
      ? null
      : t("edits.bypasses.random_on_day_one", {
          n: bypasses.random_wormhole_pairs + bypasses.random_gateways,
          things: listed(parts, "and"),
        });
  const open =
    bypasses.open_endpoints > 0
      ? t("edits.bypasses.open_endpoints", {
          n: bypasses.open_endpoints,
        })
      : null;
  return [random, open].filter((s) => s !== null).join("; ") || null;
}
