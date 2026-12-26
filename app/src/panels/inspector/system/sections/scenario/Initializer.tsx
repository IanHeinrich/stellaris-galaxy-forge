import { useMemo, useState } from "react";
import type { InitializerView } from "../../../../../generated/InitializerView";
import {
  initializerNameKeys,
  initializerRows,
  starClassLabel,
  type InitializerRow,
} from "../../../../../lib/initializer/initializerRows";
import { valueOf } from "../../../../../lib/read";
import { useDetailsStore } from "../../../../../store/detailsStore";
import { useGameDataStore } from "../../../../../store/gameDataStore";
import { useT, useTextMemo } from "../../../../../store/languageStore";
import { requestRegistry, useShownRegistry } from "../../../../../store/registryReads";
import { useNamed } from "../../../../useNamed";
import { Chip, FILTER_MIN, FilterField, Icon } from "../../../../parts";
import { ReadLine } from "../../../../ReadLine";
import { INLINE_RESOURCES } from "../../../rows";
import { Rolled } from "../../../states";
import { PlanetIcon } from "../../../PlanetIcon";
import { Pills, PlanetSize } from "../bodies";

function BodyRow({ row }: { row: InitializerRow }) {
  const t = useT();
  const names = useGameDataStore((s) => s.names);
  const wide = row.resources.length > INLINE_RESOURCES;
  const classText = (row.classKey && names.get(row.classKey)) ?? row.classLabel;
  const name = (row.nameKey && names.get(row.nameKey)) ?? row.nameKey ?? "—";
  return (
    <div className={`ins-prow static${row.moon ? " moon" : ""}${wide ? " wide" : ""}`}>
      <PlanetIcon planetClass={row.planetClass} sprite={row.sprite} />
      <span>
        <span className="l1">
          {name}
          {row.count > 1 && <Chip>×{row.count}</Chip>}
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
      {!wide && (
        <span className="rs">
          <Pills rows={row.resources} />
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
      <Icon className="pi ghost" keys={texture ? [texture] : []} glyph="★" />
      <span>
        <span className="l1">{starClassLabel(entry.class, names)}</span>
        <span className="l2">{t("system.initializer_spawn.star")}</span>
      </span>
    </div>
  );
}

/** What the initializer spawns here: its star, then every planet and moon it places. */
export function InitializerSpawn({ name }: { name: string }) {
  const t = useT();
  const [query, setQuery] = useState("");
  const read = useShownRegistry("initializers");
  const initializers = valueOf(read);
  const classes = useGameDataStore((s) => s.planetClasses);
  const deposits = useGameDataStore((s) => s.deposits);
  const icons = useDetailsStore((s) => s.resourceIcons);

  const entry = useMemo(
    () => initializers?.find((e) => e.name === name) ?? null,
    [initializers, name],
  );
  const rows = useTextMemo(
    () => (entry === null ? [] : initializerRows(entry, classes, deposits, icons)),
    [entry, classes, deposits, icons],
  );
  useNamed(entry === null ? [] : initializerNameKeys(entry, rows));

  if (read.kind === "failed") {
    return <ReadLine read={read} waiting="" onRetry={() => requestRegistry("initializers")} />;
  }
  if (entry === null) return null;
  const needle = query.trim().toLowerCase();
  const shown =
    needle === ""
      ? rows
      : rows.filter((row) =>
          `${row.nameKey ?? ""} ${row.classLabel}`.toLowerCase().includes(needle),
        );
  return (
    <>
      <StarRow entry={entry} />
      {rows.length > 0 && (
        <div className="muted ins-spawn-head">
          {t("system.initializer_spawn.planets", { n: rows.length })}
        </div>
      )}
      {rows.length > FILTER_MIN && (
        <FilterField
          label={t("system.initializer_spawn.filter", { n: rows.length })}
          value={query}
          onChange={setQuery}
        />
      )}
      {shown.map((row) => (
        <BodyRow key={row.id} row={row} />
      ))}
    </>
  );
}
