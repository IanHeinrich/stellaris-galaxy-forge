import { bodyClassName } from "../../../lib/details/labels";
import type { PlanetLook } from "../../../lib/details/picker";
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
  modelsFor,
  MODELS_NEED_GAME_DATA,
  takesStarModels,
} from "../../../lib/details/planetModel";
import type { MessageKey } from "../../../lib/i18n";
import { valueOf } from "../../../lib/read";
import { useT } from "../../../store/app/languageStore";
import {
  requestRegistry,
  useRegistry,
  useShownRegistry,
} from "../../../store/gameData/registryReads";
import { hasGameData, useGameDataStore } from "../../../store/gameDataStore";
import { ReadLine } from "../../ReadLine";
import { modelThumb, starThumb, type LookParts, type LookPlanet } from "./look";
import { TilePane } from "./TilePane";

/** What a pane of `planet`'s look shows and gives back. */
interface PaneProps {
  planet: LookPlanet;
  /** Whether it is a star. */
  star?: boolean;
  /** What the planet has now, which stays on offer where the install lacks it; null for the class's. */
  own: string | null;
  /** What is chosen; null for the class's own. */
  value: string | null;
  onChange: (value: string | null) => void;
}

/** The install's models as tiles, the class's own first. */
export function ModelPane({
  planet,
  star = false,
  own,
  value,
  onChange,
  noModel,
}: PaneProps & { noModel?: MessageKey }) {
  const t = useT();
  const read = useRegistry("planetModels");
  const find = valueOf(useShownRegistry("planetModels", false));
  const ready = useGameDataStore(hasGameData);
  const names = useGameDataStore((s) => s.names);
  const planetClasses = useGameDataStore((s) => s.planetClasses);
  const starClasses = useGameDataStore((s) => s.starClasses);
  const view = planetClasses.get(planet.class);
  const ofStar = takesStarModels(star, view);
  const rows = modelRows(
    modelsFor(valueOf(read) ?? [], view, ofStar),
    planet.class,
    bodyClassName(planet.class, names),
    own,
    noModel,
  );
  return (
    <TilePane
      label={t("entity.model.label")}
      search={t("entity.look.search_models")}
      name={modelLabel(find, value, noModel)}
      className="look-models"
      tiles={rows.map((row) => {
        const model = row.key === DEFAULT_MODEL ? null : row.key;
        const art = ofStar
          ? starThumb(planet.class, model, { planetClasses, starClasses })
          : modelThumb(planet, view, model);
        return { ...row, art };
      })}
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
export function LandscapePane({ planet, own, value, onChange }: PaneProps) {
  const t = useT();
  const read = useRegistry("planetLandscapes");
  const find = valueOf(useShownRegistry("planetLandscapes", false));
  const ready = useGameDataStore(hasGameData);
  const names = useGameDataStore((s) => s.names);
  const className = bodyClassName(planet.class, names);
  const rows = landscapeRows(valueOf(read) ?? [], planet.class, className, own);
  return (
    <TilePane
      label={t("entity.landscape.label")}
      search={t("entity.look.search_landscapes")}
      name={landscapeRow(find, planet.class, className, value).label}
      className="look-landscapes"
      tiles={rows.map((row) => ({ ...row, art: [row.art] }))}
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
 * The choices of `planet`'s look, side by side, under a line that says they change nothing else.
 */
export function LookPanes({
  planet,
  star = false,
  parts,
  own,
  value,
  noModel,
  onChange,
}: {
  planet: LookPlanet;
  /** Whether it is a star. */
  star?: boolean;
  parts: LookParts;
  /** How the planet looks now. */
  own: PlanetLook;
  value: PlanetLook;
  /** What no model of its own is called, where that isn't "Default". */
  noModel?: MessageKey;
  /** Takes the part that was chosen. */
  onChange: (part: Partial<PlanetLook>) => void;
}) {
  const t = useT();
  const names = useGameDataStore((s) => s.names);
  const onlyLook = star ? "entity.look.only_look_star" : "entity.look.only_look";
  return (
    <div className="look-panes">
      <div className="look-panes-inner">
        <p className="muted look-only">
          {t(onlyLook, { className: bodyClassName(planet.class, names) })}
        </p>
        <div className="look-row">
          {parts.model && (
            <ModelPane
              planet={planet}
              star={star}
              own={own.model}
              value={value.model}
              noModel={noModel}
              onChange={(model) => onChange({ model })}
            />
          )}
          {parts.landscape && (
            <LandscapePane
              planet={planet}
              own={own.landscape}
              value={value.landscape}
              onChange={(landscape) => onChange({ landscape })}
            />
          )}
        </div>
      </div>
    </div>
  );
}
