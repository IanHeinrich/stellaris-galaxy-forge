import { useMemo, type ReactNode } from "react";
import type { InitializerView } from "../../generated/InitializerView";
import { initializerTotals } from "../../lib/initializer/initializerBrowser";
import {
  describeInitializer,
  isEmpireSpawn,
  relativeSource,
} from "../../lib/initializer/initializerGroups";
import { msg } from "../../lib/i18n";
import { displayName } from "../../lib/names";
import { resourceSprite } from "../../lib/resources";
import { useDetailsStore } from "../../store/detailsStore";
import { useGameDataStore } from "../../store/gameDataStore";
import { useT } from "../../store/languageStore";
import { useInitializerBrowserStore } from "../../store/initializerBrowserStore";
import { richMessage } from "../richMessage";
import { useNamed } from "../useNamed";
import { InitializerSpawn } from "../inspector/system/sections/scenario/Initializer";
import { Pills } from "../inspector/system/sections/bodies";
import { entryLabel, nameKeysOf } from "./rows";

function Row({ label, children }: { label: string; children: ReactNode }) {
  return (
    <div className="browse-fact">
      <span className="k">{label}</span>
      <span>{children}</span>
    </div>
  );
}

/** The weight an empire spawn is written with, which is the only number the browser sets. */
function SpawnWeight() {
  const t = useT();
  const spawnWeight = useInitializerBrowserStore((s) => s.spawnWeight);
  const setSpawnWeight = useInitializerBrowserStore((s) => s.setSpawnWeight);
  return (
    <div className="ib-weight">
      <span>
        {richMessage("fields.initializers.spawn_weight", {
          // eslint-disable-next-line local/no-raw-text -- the script the game reads
          code: <span className="mono">spawn_weight = &#123; base = N &#125;</span>,
        })}
      </span>
      <input
        type="number"
        min={0}
        step={1}
        aria-label={t("fields.initializers.spawn_weight_label")}
        value={spawnWeight ?? 1}
        onChange={(e) => {
          const value = Number(e.currentTarget.value);
          setSpawnWeight(Number.isFinite(value) ? value : null);
        }}
      />
    </div>
  );
}

/** What the highlighted initializer is and spawns, down to the resources its bodies carry. */
export function Detail({ entry, uses }: { entry: InitializerView | null; uses: number }) {
  const t = useT();
  const names = useGameDataStore((s) => s.names);
  const summary = useGameDataStore((s) => s.summary);
  const deposits = useGameDataStore((s) => s.deposits);
  const icons = useDetailsStore((s) => s.resourceIcons);

  useNamed(entry === null ? [] : nameKeysOf(entry));

  const totals = useMemo(
    () =>
      entry === null
        ? []
        : initializerTotals(entry, deposits).map(([resource, amount]) => ({
            resource,
            amount,
            sprite: resourceSprite(resource, icons),
          })),
    [entry, deposits, icons],
  );

  if (entry === null) {
    return (
      <div className="browse-detail">
        <div className="browse-detail-head">
          <div className="browse-detail-name">{t("fields.initializers.random")}</div>
          <div className="muted mono">{t("fields.initializers.no_initializer")}</div>
        </div>
        <div className="muted">{t("fields.initializers.random_note")}</div>
      </div>
    );
  }

  const about = describeInitializer(entry);
  const label = entryLabel(entry, names);
  const roots = [summary?.install ?? "", ...(summary?.mods ?? []).map((m) => m.dir ?? "")];
  return (
    <div className="browse-detail">
      <div className="browse-detail-head">
        <div className="browse-detail-name">{label ?? entry.name}</div>
        <div className="muted mono">{entry.name}</div>
      </div>
      <InitializerSpawn name={entry.name} />
      {totals.length > 0 && (
        <div className="ib-totals">
          <span className="k">{t("fields.initializers.resources")}</span>
          <span className="rs">
            <Pills rows={totals} />
          </span>
        </div>
      )}
      <div className="browse-facts">
        {about.countries.length > 0 && (
          <Row label={t("fields.initializers.spawns")}>
            {about.countries.map((country, i) => (
              <span key={`${country.name_key}-${i}`} className="ib-country">
                {displayName(country.name_key)}{" "}
                <span className="muted">{country.country_type}</span>
              </span>
            ))}
          </Row>
        )}
        {about.usage !== null && <Row label={t("fields.initializers.usage")}>{about.usage}</Row>}
        {about.maxInstances !== null && (
          <Row label={t("fields.initializers.max_instances")}>{about.maxInstances}</Row>
        )}
        {about.flags.length > 0 && (
          <Row label={t("fields.initializers.flags")}>
            <span className="mono">{about.flags.join(" ")}</span>
          </Row>
        )}
        {entry.spawns.length > 0 && (
          <Row label={t("fields.initializers.neighbours")}>
            <span className="mono">{entry.spawns.join(" ")}</span>
          </Row>
        )}
        <Row label={t("fields.initializers.source")}>
          <span className="mono">{relativeSource(about.source, roots)}</span>
        </Row>
        <Row label={t("fields.initializers.in_use")}>
          {uses === 0
            ? t("fields.initializers.unused")
            : t("fields.initializers.used", { systems: msg("counts.system", { n: uses }) })}
        </Row>
      </div>
      {isEmpireSpawn(entry) && <SpawnWeight />}
    </div>
  );
}
