import { useState } from "react";
import { bodyClassName } from "../../../lib/details/labels";
import {
  DEFAULT_LANDSCAPE,
  landscapeRow,
  landscapeRows,
  LANDSCAPES_NEED_GAME_DATA,
} from "../../../lib/details/planetLandscape";
import {
  DEFAULT_MODEL,
  modelLabel,
  modelRows,
  MODELS_NEED_GAME_DATA,
} from "../../../lib/details/planetModel";
import { valueOf } from "../../../lib/read";
import { useT } from "../../../store/app/languageStore";
import {
  requestRegistry,
  useRegistry,
  useShownRegistry,
} from "../../../store/gameData/registryReads";
import { hasGameData, useGameDataStore } from "../../../store/gameDataStore";
import { ReadLine } from "../../ReadLine";
import { modelThumb, type LookParts, type PlanetLook } from "./look";
import { TilePane } from "./TilePane";

/** What a pane of a planet of `planetClass` shows and gives back. */
interface PaneProps {
  planetClass: string;
  /** What is chosen; null for the class's own. */
  value: string | null;
  onChange: (value: string | null) => void;
}

/** The install's models as tiles, the class's own first. */
export function ModelPane({ planetClass, seed, value, onChange }: PaneProps & { seed: number }) {
  const t = useT();
  const read = useRegistry("planetModels");
  const find = valueOf(useShownRegistry("planetModels", false));
  const ready = useGameDataStore(hasGameData);
  const names = useGameDataStore((s) => s.names);
  const view = useGameDataStore((s) => s.planetClasses.get(planetClass));
  // One the install lacks stays on offer once another is chosen.
  const [first] = useState(value);
  const rows = modelRows(
    valueOf(read) ?? [],
    planetClass,
    bodyClassName(planetClass, names),
    first,
  );
  return (
    <TilePane
      label={t("entity.model.label")}
      search={t("entity.look.search_models")}
      name={modelLabel(find, value)}
      className="look-models"
      tiles={rows.map((row) => ({
        ...row,
        art: modelThumb(planetClass, view, seed, row.key === DEFAULT_MODEL ? null : row.key),
      }))}
      chosen={value ?? DEFAULT_MODEL}
      note={
        <ReadLine
          read={read}
          waiting={t(ready ? "details.model.reading" : MODELS_NEED_GAME_DATA)}
          onRetry={() => requestRegistry("planetModels")}
        />
      }
      onChoose={(key) => onChange(key === DEFAULT_MODEL ? null : key)}
    />
  );
}

/** The install's landscapes as tiles, the class's own first. */
export function LandscapePane({ planetClass, value, onChange }: PaneProps) {
  const t = useT();
  const read = useRegistry("planetLandscapes");
  const find = valueOf(useShownRegistry("planetLandscapes", false));
  const ready = useGameDataStore(hasGameData);
  const names = useGameDataStore((s) => s.names);
  const className = bodyClassName(planetClass, names);
  // One the install lacks stays on offer once another is chosen.
  const [first] = useState(value);
  return (
    <TilePane
      label={t("entity.landscape.label")}
      search={t("entity.look.search_landscapes")}
      name={landscapeRow(find, planetClass, className, value).label}
      className="look-landscapes"
      tiles={landscapeRows(valueOf(read) ?? [], planetClass, className, first)}
      chosen={value ?? DEFAULT_LANDSCAPE}
      note={
        <ReadLine
          read={read}
          waiting={t(ready ? "details.landscape.reading" : LANDSCAPES_NEED_GAME_DATA)}
          onRetry={() => requestRegistry("planetLandscapes")}
        />
      }
      onChoose={(key) => onChange(key === DEFAULT_LANDSCAPE ? null : key)}
    />
  );
}

/**
 * The choices of a planet's look, side by side, under a line that says they change nothing else.
 * `seed` breaks a shattered world apart, as a planet's id does.
 */
export function LookPanes({
  planetClass,
  seed,
  parts,
  value,
  onChange,
}: {
  planetClass: string;
  seed: number;
  parts: LookParts;
  value: PlanetLook;
  onChange: (value: PlanetLook) => void;
}) {
  const t = useT();
  const names = useGameDataStore((s) => s.names);
  return (
    <div className="look-panes">
      <div className="look-panes-inner">
        <p className="muted look-only">
          {t("entity.look.only_look", { className: bodyClassName(planetClass, names) })}
        </p>
        <div className="look-row">
          {parts.model && (
            <ModelPane
              planetClass={planetClass}
              seed={seed}
              value={value.model}
              onChange={(model) => onChange({ ...value, model })}
            />
          )}
          {parts.landscape && (
            <LandscapePane
              planetClass={planetClass}
              value={value.landscape}
              onChange={(landscape) => onChange({ ...value, landscape })}
            />
          )}
        </div>
      </div>
    </div>
  );
}
