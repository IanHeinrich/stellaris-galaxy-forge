import type { InitializerView } from "../../../../../generated/InitializerView";
import {
  initializerNameKeys,
  initializerRows,
  starClassLabel,
  type InitializerRow,
} from "../../../../../lib/initializer/initializerRows";
import { countWords, isAsteroidClass } from "../../../../../lib/details/spawnFacts";
import { valueOf } from "../../../../../lib/read";
import { useDetailsStore } from "../../../../../store/detailsStore";
import { useGameDataStore } from "../../../../../store/gameDataStore";
import { useT, useTextMemo } from "../../../../../store/app/languageStore";
import { requestRegistry, useShownRegistry } from "../../../../../store/gameData/registryReads";
import { useNamed } from "../../../../useNamed";
import { Chip, Icon } from "../../../../parts";
import { ReadLine } from "../../../../ReadLine";
import { InspectorList } from "../../../InspectorList";
import { byText } from "../../../listFilter";
import { Section } from "../../../parts";
import { INLINE_RESOURCES } from "../../../rows";
import { NeverPlaced, Rolled } from "../../../states";
import { PlanetIcon } from "../../../PlanetIcon";
import { BlockCount, Pills, PlanetSize } from "../bodies";

function BodyRow({ row }: { row: InitializerRow }) {
  const t = useT();
  const names = useGameDataStore((s) => s.names);
  const wide = row.resources.length > INLINE_RESOURCES;
  const classText = (row.classKey && names.get(row.classKey)) ?? row.classLabel;
  const { min, max } = row.count;
  const once = min === 1 && max === 1;
  const asteroid = useGameDataStore((s) => isAsteroidClass(row.planetClass, s.planetClasses));
  const name = (row.nameKey && names.get(row.nameKey)) ?? row.nameKey ?? "—";
  return (
    <div className={`ins-prow static${row.moon ? " moon" : ""}${wide ? " wide" : ""}`}>
      <PlanetIcon planetClass={row.planetClass} sprite={row.sprite} />
      <span>
        <span className="l1">
          {name}
          {row.homePlanet && <Chip>{t("system.initializer_spawn.home_planet")}</Chip>}
        </span>
        <span className="l2">
          {classText}
          {row.moon && <span>{t("system.initializer_spawn.moon")}</span>}
          {row.size !== null && <PlanetSize size={row.size} />}
          {row.ring === true && <span>{t("system.initializer_spawn.ring")}</span>}
          {row.ring === null && <Rolled>{t("system.initializer_spawn.ring")}</Rolled>}
          {wide && <span>{t("counts.resource", { n: row.resources.length })}</span>}
        </span>
        {wide && (
          <span className="l3">
            <Pills rows={row.resources} />
          </span>
        )}
      </span>
      {(!wide || !once) && (
        <span className="rs">
          {max === 0 && <NeverPlaced />}
          {max > 0 && !once && <BlockCount count={row.count} moon={row.moon} asteroid={asteroid} />}
          {!wide && <Pills rows={row.resources} />}
        </span>
      )}
    </div>
  );
}

function StarRow({ entry }: { entry: InitializerView }) {
  const t = useT();
  const names = useGameDataStore((s) => s.names);
  const starClasses = useGameDataStore((s) => s.starClasses);
  const texture = entry.class === null ? undefined : starClasses.get(entry.class)?.texture_key;
  return (
    <div className="ins-prow static wide">
      <Icon className="pi ghost star-art" keys={texture ? [texture] : []} glyph="★" />
      <span>
        <span className="l1">{starClassLabel(entry.class, names)}</span>
        <span className="l2">{t("system.initializer_spawn.star")}</span>
      </span>
    </div>
  );
}

/**
 * What the initializer spawns here: its star, then every planet and moon it places. With `fold`,
 * those are a section of that id, closed until the player opens it.
 */
export function InitializerSpawn({ name, fold }: { name: string; fold?: string }) {
  const t = useT();
  const read = useShownRegistry("initializers");
  const classes = useGameDataStore((s) => s.planetClasses);
  const deposits = useGameDataStore((s) => s.deposits);
  const icons = useDetailsStore((s) => s.resourceIcons);

  const entry = valueOf(read)?.((e) => e.name === name) ?? null;
  const rows = useTextMemo(
    () => (entry === null ? [] : initializerRows(entry, classes, deposits, icons)),
    [entry, classes, deposits, icons],
  );
  useNamed(entry === null ? [] : initializerNameKeys(entry));

  if (read.kind === "failed") {
    return <ReadLine read={read} waiting="" onRetry={() => requestRegistry("initializers")} />;
  }
  if (entry === null) return null;
  const { planet_span: planets, asteroid_span: asteroids } = entry;
  const heading = [
    ...(planets.max > 0 || asteroids.max === 0 ? [countWords(planets, "planet")] : []),
    ...(asteroids.max > 0 ? [countWords(asteroids, "asteroid")] : []),
  ].join(" · ");
  const list = (
    <InspectorList
      key={name}
      id={`initializer.${name}`}
      items={rows}
      itemKey={(row) => row.id}
      filter={{
        label: t("system.initializer_spawn.filter", { n: rows.length }),
        pick: byText((row) => [row.nameKey ?? "", row.classLabel]),
      }}
      row={(row) => <BodyRow row={row} />}
    />
  );
  return (
    <>
      <StarRow entry={entry} />
      {rows.length > 0 &&
        (fold === undefined ? (
          <>
            <div className="muted ins-spawn-head">{heading}</div>
            {list}
          </>
        ) : (
          <Section id={fold} title={heading} startClosed>
            {list}
          </Section>
        ))}
    </>
  );
}
