import { useMemo } from "react";
import type { InitializerView } from "../../generated/InitializerView";
import type { PlacedSystem } from "../../generated/PlacedSystem";
import type { Pt } from "../../lib/geometry/pt";
import {
  browserKey,
  browserLabel,
  entryVaries,
  initializerTotals,
  RANDOM_KEY,
  type BrowserEntry,
} from "../../lib/initializer/initializerBrowser";
import {
  describeInitializer,
  isEmpireSpawn,
  relativeSource,
} from "../../lib/initializer/initializerGroups";
import { displayName } from "../../lib/names";
import { resourceSprite } from "../../lib/resources";
import { StillCanvas } from "../../map/still/StillCanvas";
import { systemPicture } from "../../map/system/picture/SystemPicture";
import { useDetailsStore } from "../../store/detailsStore";
import { useGameDataStore } from "../../store/gameDataStore";
import { useT } from "../../store/app/languageStore";
import { usePaintLayer } from "../../store/fileSessionStore";
import {
  exampleNow,
  useInitializerBrowserStore,
} from "../../store/pickers/initializerBrowserStore";
import { SpecialFacts, WhereMap } from "../addSystem/AddDetail";
import { rolledPlanets, usePlanets } from "../addSystem/rowFacts";
import { NumberField } from "../chrome/tools/NumberField";
import { Pills } from "../inspector/system/sections/bodies";
import { InitializerSpawn } from "../inspector/system/sections/scenario/Initializer";
import { richMessage } from "../richMessage";
import { BrowseFact } from "../specialPicker/PickNotes";
import { SymmetryNote } from "../SymmetryNote";
import { useAddSystemPreview } from "../useAddSystemPreview";
import { useNamed } from "../useNamed";
import { entryFacts } from "./entryFacts";

const NO_SYSTEMS: readonly PlacedSystem[] = [];

/**
 * The weight an empire spawn is written with, which is the only number the browser sets. Only a new
 * system of a plain scenario takes it: a system that stands keeps the weight it has, and under the
 * Paint a Galaxy mod the seat says who may start there.
 */
function SpawnWeight() {
  const spawnWeight = useInitializerBrowserStore((s) => s.spawnWeight);
  const setSpawnWeight = useInitializerBrowserStore((s) => s.setSpawnWeight);
  const t = useT();
  if (usePaintLayer()) return null;
  return (
    <div className="ib-weight">
      <span>
        {richMessage("fields.initializers.spawn_weight", {
          // eslint-disable-next-line local/no-raw-text -- the script the game reads
          code: <span className="mono">spawn_weight = &#123; base = N &#125;</span>,
        })}
      </span>
      <NumberField
        label={t("fields.initializers.spawn_weight_label")}
        range={{ min: 0 }}
        value={spawnWeight ?? 1}
        onApply={setSpawnWeight}
      />
    </div>
  );
}

/** Where a new system goes, whether it is joined to the ones near it, and an empire's weight. */
function Where({
  at,
  shown,
  view,
}: {
  at: Pt;
  shown: readonly PlacedSystem[];
  view: InitializerView | null;
}) {
  const t = useT();
  const join = useInitializerBrowserStore((s) => s.join);
  const setJoin = useInitializerBrowserStore((s) => s.setJoin);
  useAddSystemPreview(at.x, at.y);
  return (
    <div className="as-where">
      <WhereMap at={at} shown={shown} join={join} />
      <div>
        <label className="check-row">
          <input
            type="checkbox"
            checked={join}
            onChange={(e) => setJoin(e.currentTarget.checked)}
          />
          {t("fields.special_picker.join")}
        </label>
        {view !== null && isEmpireSpawn(view) && <SpawnWeight key={view.name} />}
      </div>
    </div>
  );
}

/** What the highlighted initializer is and spawns, down to the resources its bodies carry. */
function InitializerFacts({ view }: { view: InitializerView }) {
  const t = useT();
  const deposits = useGameDataStore((s) => s.deposits);
  const icons = useDetailsStore((s) => s.resourceIcons);
  const totals = useMemo(
    () =>
      initializerTotals(view, deposits).map(([resource, amount]) => ({
        resource,
        amount,
        sprite: resourceSprite(resource, icons),
      })),
    [view, deposits, icons],
  );
  const about = describeInitializer(view);
  useNamed(about.countries.map((country) => country.name_key));
  return (
    <>
      <InitializerSpawn name={view.name} fold="initializer_bodies" />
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
          <BrowseFact label={t("fields.initializers.spawns")}>
            {about.countries.map((country, i) => (
              <span key={`${country.name_key}-${i}`} className="ib-country">
                {displayName(country.name_key)}{" "}
                <span className="muted">{country.country_type}</span>
              </span>
            ))}
          </BrowseFact>
        )}
        {about.usage !== null && (
          <BrowseFact label={t("fields.initializers.usage")}>{about.usage}</BrowseFact>
        )}
        {about.maxInstances !== null && (
          <BrowseFact label={t("fields.initializers.max_instances")}>
            {about.maxInstances}
          </BrowseFact>
        )}
        {about.flags.length > 0 && (
          <BrowseFact label={t("fields.initializers.flags")}>
            <span className="mono">{about.flags.join(" ")}</span>
          </BrowseFact>
        )}
        {view.spawns.length > 0 && (
          <BrowseFact label={t("fields.initializers.neighbours")}>
            <span className="mono">{view.spawns.join(" ")}</span>
          </BrowseFact>
        )}
      </div>
    </>
  );
}

/** The script name of what is highlighted, and the file that defines it. */
function Script({ entry }: { entry: BrowserEntry }) {
  const summary = useGameDataStore((s) => s.summary);
  if (entry.kind === "cluster") {
    return (
      <div className="muted mono as-key">{entry.special.pick.cluster.layouts.join(" + ")}</div>
    );
  }
  const roots = [summary?.install ?? "", ...(summary?.mods ?? []).map((m) => m.dir ?? "")];
  return (
    <div className="muted mono as-key">
      <div>{entry.view.name}</div>
      <div>{relativeSource(entry.view.source, roots)}</div>
    </div>
  );
}

/** The highlighted row, `null` for a random system: an example of it, where it goes and what it holds. */
export function Detail({
  entry,
  uses,
  own: changed,
  at,
}: {
  entry: BrowserEntry | null;
  uses: number;
  /** How many of `uses` are systems being changed. */
  own: number;
  /** Where a new system goes; null where a standing one is changed. */
  at: Pt | null;
}) {
  const t = useT();
  const shown = useInitializerBrowserStore((s) => s.shown);
  const now = useInitializerBrowserStore(exampleNow);
  const roll = useInitializerBrowserStore((s) => s.roll);
  const failed = useInitializerBrowserStore((s) => s.failed);
  const key = entry === null ? RANDOM_KEY : browserKey(entry);
  // The last picture stays while the next is made, but what it holds is not the next one's.
  const systems = shown?.systems ?? NO_SYSTEMS;
  const own = now?.key === key ? now.systems : null;
  const planets = usePlanets(own);
  const name = entry === null ? t("overlays.menu.random") : browserLabel(entry);
  const view = entry?.kind === "initializer" ? entry.view : null;
  return (
    <div className="browse-detail as-detail">
      <StillCanvas
        subject={systems[0] ?? null}
        mount={systemPicture}
        className="as-picture"
        label={t("fields.add_system.picture", { name })}
      />
      <div className="browse-detail-name">{name}</div>
      <div className="muted">
        {entry === null ? t("overlays.menu.random_at_start") : entryFacts(entry).join(" · ")}
      </div>
      {entryVaries(entry) && failed === null && (
        <div className="muted ib-example">{t("fields.initializers.example")}</div>
      )}
      {at !== null && <Where at={at} shown={systems} view={view} />}
      <div key={key} className="as-more">
        {failed !== null && <div className="pick-note warn">{failed}</div>}
        {at !== null && (
          <SymmetryNote
            at={at}
            special={entry?.kind === "cluster" ? "cluster" : false}
            className="pick-note muted"
          />
        )}
        {entry?.special && (
          <SpecialFacts
            entry={entry.special}
            system={own?.[0]}
            planets={planets}
            own={changed}
            how="script"
            extras
            roll={roll}
          />
        )}
        <div className="browse-facts">
          {view !== null && entry?.special == null && (
            <BrowseFact label={t("edits.pick_card.planets")}>
              {rolledPlanets(view.planet_span, planets?.length ?? null)}
            </BrowseFact>
          )}
          <BrowseFact label={t("fields.initializers.in_use")}>
            {t("counts.system", { n: uses })}
          </BrowseFact>
        </div>
        {view !== null && <InitializerFacts view={view} />}
        {entry !== null && <Script entry={entry} />}
      </div>
    </div>
  );
}
