import type { AddSystemPicks } from "../../../generated/AddSystemPicks";
import { crisisVariantKeys } from "../../../lib/details/starClass";
import {
  gameStarSets,
  randomStarsCard,
  offeredCounts,
  randomStarsLabel,
  type StarCount,
} from "../../../lib/multiStar";
import type { StarClassPick } from "../../../store/generatorStore";
import { useEditorStore } from "../../../store/editorStore";
import { useGameDataStore } from "../../../store/gameDataStore";
import { useT, useTextMemo } from "../../../store/languageStore";
import { useMapChromeStore } from "../../../store/mapChromeStore";
import { useSpecialPickerStore } from "../../../store/specialPickerStore";
import { useStarBuilderStore } from "../../../store/starBuilderStore";
import { useStarPickerStore } from "../../../store/starPickerStore";
import { useAddSystemPreview } from "../../useAddSystemPreview";
import { useRegularStar } from "../../starPicker/useMoreStars";
import { useGeneratorData, useStarData } from "../../useGeneratorData";
import { MenuItem } from "./MenuItem";
import { PickItem } from "./PickCard";
import { Submenu } from "./Submenu";

/**
 * The regular stars, each rolling a system around it, and More stars…, which opens the star
 * picker for the point.
 */
export function StarClassItems({
  x,
  y,
  stars,
}: {
  x: number;
  y: number;
  stars: readonly StarClassPick[];
}) {
  const t = useT();
  const addRandomSystemAt = useEditorStore((s) => s.addRandomSystemAt);
  const menu = useMapChromeStore((s) => s.contextMenu);
  const openPicker = useStarPickerStore((s) => s.open);
  const isRegular = useRegularStar("rolled");
  const regular = stars.filter((c) => isRegular(c.key));
  const first = (i: number) => (i === 0 ? "menu-item context-menu-separated" : "menu-item");
  return (
    <>
      {regular.map((c, i) => (
        <PickItem
          key={c.key}
          className={first(i)}
          title={c.label}
          summary={c.summary}
          sends="AddSystemFromSpec"
          run={() => addRandomSystemAt(x, y, c.key)}
        >
          {c.label}
        </PickItem>
      ))}
      {menu && stars.length > regular.length && (
        <MenuItem
          className={first(regular.length)}
          title={t("fields.star_picker.more_hint")}
          run={() =>
            openPicker({
              kind: "add",
              at: { x, y },
              anchor: { x: menu.x, y: menu.y },
              perUnit: menu.perUnit,
            })
          }
        >
          {t("fields.star_picker.more", { count: stars.length - regular.length })}
        </MenuItem>
      )}
    </>
  );
}

/** A random system of `count` stars, with a card saying which stars it draws from and how it arranges them. */
function RandomStarsRow({ x, y, count }: { x: number; y: number; count: StarCount }) {
  const addRandomStarsAt = useEditorStore((s) => s.addRandomStarsAt);
  const views = useGameDataStore((s) => s.starClasses);
  const { arrangements } = useStarData();
  const lines = useTextMemo(() => {
    const sets = gameStarSets(views.values(), count, crisisVariantKeys(views.values())).length;
    return randomStarsCard(count, arrangements ?? [], sets);
  }, [views, arrangements, count]);
  const label = randomStarsLabel(count);
  return (
    <PickItem
      className="menu-item"
      title={label}
      lines={lines}
      sends="AddSystemFromSpec"
      run={() => addRandomStarsAt(x, y, count)}
    >
      {label}
    </PickItem>
  );
}

/** What Multi-star system offers: a random system of each star count, and the builder. */
export function MultiStarRows({ x, y }: { x: number; y: number }) {
  const t = useT();
  const menu = useMapChromeStore((s) => s.contextMenu);
  const openBuilder = useStarBuilderStore((s) => s.openAt);
  const { arrangements } = useStarData();
  return (
    <>
      {offeredCounts(arrangements).map((count) => (
        <RandomStarsRow key={count} x={x} y={y} count={count} />
      ))}
      {menu && (
        <MenuItem
          className="menu-item context-menu-separated"
          run={() => openBuilder({ x, y }, { x: menu.x, y: menu.y }, menu.perUnit)}
        >
          {t("overlays.menu.build_stars")}
        </MenuItem>
      )}
    </>
  );
}

function MultiStarItems({ x, y }: { x: number; y: number }) {
  const t = useT();
  return (
    <Submenu label={t("overlays.menu.multi_star")} sends="AddSystemFromSpec">
      <MultiStarRows x={x} y={y} />
    </Submenu>
  );
}

/**
 * The rolls "Add system here" offers: any ordinary system, one around a regular star, each with its
 * card once the picks for this save are read, More stars… and Special…, which opens the Special picker.
 */
function Rolls({
  x,
  y,
  picks,
  stars,
}: {
  x: number;
  y: number;
  picks: AddSystemPicks | null;
  stars: readonly StarClassPick[];
}) {
  const t = useT();
  const addRandomSystemAt = useEditorStore((s) => s.addRandomSystemAt);
  const menu = useMapChromeStore((s) => s.contextMenu);
  const openSpecial = useSpecialPickerStore((s) => s.openAt);
  return (
    <>
      <PickItem
        className="menu-item"
        title={t("overlays.menu.random")}
        summary={picks?.random}
        sends="AddSystemFromSpec"
        run={() => addRandomSystemAt(x, y)}
      >
        {t("overlays.menu.random")}
      </PickItem>
      <StarClassItems x={x} y={y} stars={stars} />
      <MultiStarItems x={x} y={y} />
      {picks && picks.special.length > 0 && menu && (
        <MenuItem
          className="menu-item context-menu-separated"
          run={() => openSpecial({ x, y }, { x: menu.x, y: menu.y }, menu.perUnit)}
        >
          {t("overlays.menu.special")}
        </MenuItem>
      )}
    </>
  );
}

/**
 * What the menu on a save's empty space offers for a new system there. A spot the core would
 * refuse keeps the entry, disabled, with the reason under it; the map draws the spawn buffer
 * around the spot while the menu is open.
 */
export function AddSystemItems({ x, y }: { x: number; y: number }) {
  const t = useT();
  const { picks, stars } = useGeneratorData(true);
  const refusal = useAddSystemPreview(x, y);

  return (
    <Submenu
      label={t("overlays.menu.add_system")}
      sends="AddSystemFromSpec"
      hint={refusal?.reason}
      disabled={refusal !== null}
      title={refusal?.reason}
    >
      <Rolls x={x} y={y} picks={picks} stars={stars} />
    </Submenu>
  );
}
