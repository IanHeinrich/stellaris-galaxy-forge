import { useEffect, useMemo } from "react";
import type { Arrangement } from "../../generated/Arrangement";
import type { StarType } from "../../generated/StarType";
import { joinStarNames } from "../../lib/details/starBody";
import { crisisVariantKeys } from "../../lib/details/starClass";
import {
  gameStarSets,
  offeredCounts,
  shortStarNames,
  systemReach,
  fitSlots,
  starTypeName,
  type StarCount,
  gameSetsLabel,
  shapeName,
} from "../../lib/multiStar";
import { useGameDataStore, useLoadedNow } from "../../store/gameDataStore";
import { useT } from "../../store/app/languageStore";
import { starsKey, useGeneratorStore } from "../../store/gameData/generatorStore";
import type { Pt } from "../../lib/geometry/pt";
import { useAddSystemStore } from "../../store/pickers/addSystemStore";
import { builtStars, chosenClass, useStarBuilderStore } from "../../store/pickers/starBuilderStore";
import { BuilderChoice, BuilderDialog } from "../browseDialog/BuilderDialog";
import { WindowFoot } from "../browseDialog/WindowFoot";
import { useAddSystemPreview } from "../useAddSystemPreview";
import { useStarData } from "../useGeneratorData";
import { ReadLine } from "../ReadLine";
import { StarDiagram } from "../StarDiagram";
import { SymmetryNote } from "../SymmetryNote";
import { useOpenStarPicker } from "../starPicker/useMoreStars";
import { MapIconPicker, StarSlot } from "../StarPickers";
import "../panels.css";
import "./starBuilder.css";

const TILE_PX = 64;
const TILE_STAR_PX = 14;
const PREVIEW_PX = 240;
const PREVIEW_STAR_PX = 32;

/**
 * The base game's own sets of as many stars as the slots, each a chip named short by its stars
 * that fills them, its full name its title, and the way to the sets mods add. While another count
 * is shown, it holds the room that count's chips take, empty, so the block is as tall for a pair
 * as for a trio.
 */
function GameSets({
  count,
  shown,
  starTypes,
}: {
  count: StarCount;
  shown: boolean;
  starTypes: readonly StarType[] | null;
}) {
  const t = useT();
  const views = useGameDataStore((s) => s.starClasses);
  const fillStars = useStarBuilderStore((s) => s.fillStars);
  const openPicker = useOpenStarPicker();
  const sets = useMemo(
    () => gameStarSets(views.values(), count, crisisVariantKeys(views.values())),
    [views, count],
  );
  const short = useMemo(() => shortStarNames(starTypes ?? []), [starTypes]);
  if (sets.length === 0) return null;
  const chips = sets
    .filter((view) => view.regular === true)
    .map((view) => ({
      view,
      order: view.planet_keys.map(short).join(" + "),
      text: joinStarNames(view.planet_keys.map(short)),
      full: joinStarNames(view.planet_keys.map((key) => starTypeName(starTypes, key))),
    }))
    .sort((a, b) => a.order.localeCompare(b.order));
  const more = sets.length - chips.length;
  const pickSet = () =>
    openPicker({
      kind: "one",
      offer: { kind: "classes", keys: sets.map((view) => view.key) },
      onPick: (key) => fillStars(views.get(key)?.planet_keys ?? []),
    });
  return (
    <div className={shown ? "sb-sets" : "sb-sets sb-sets-held"} aria-hidden={!shown}>
      <div className="muted sb-sets-label">{shown ? gameSetsLabel(count) : "\u00a0"}</div>
      <div className="sb-chips">
        {chips.map(({ view, text, full }) =>
          shown ? (
            <button
              key={view.key}
              type="button"
              className="sb-chip"
              title={full}
              onClick={() => fillStars(view.planet_keys)}
            >
              {text}
            </button>
          ) : (
            <span key={view.key} className="sb-chip held">
              {text}
            </span>
          ),
        )}
        {more > 0 && shown && (
          <button type="button" className="sb-chip" onClick={pickSet}>
            {t("fields.star_picker.more", { count: more })}
          </button>
        )}
      </div>
    </div>
  );
}

/** The game's sets of as many stars as the slots call for, in a block as tall for a pair as a trio. */
function GameSetsStack({
  count,
  starTypes,
}: {
  count: number;
  starTypes: readonly StarType[] | null;
}) {
  const { arrangements } = useStarData();
  return (
    <div className="sb-sets-stack">
      {offeredCounts(arrangements).map((n) => (
        <GameSets key={n} count={n} shown={n === count} starTypes={starTypes} />
      ))}
    </div>
  );
}

/** One arrangement as a tile, drawn with the stars chosen so far where it would put them. */
function Tile({
  arrangement,
  slots,
  starTypes,
  reach,
  chosen,
}: {
  arrangement: Arrangement;
  slots: readonly string[];
  starTypes: readonly StarType[] | null;
  reach: number | undefined;
  chosen: boolean;
}) {
  const setLayout = useStarBuilderStore((s) => s.setLayout);
  return (
    <button
      type="button"
      className="sb-tile"
      aria-pressed={chosen}
      onClick={() => setLayout(arrangement.layout)}
    >
      <StarDiagram
        diagram={arrangement.diagram}
        stars={fitSlots(slots, arrangement.stars, starTypes)}
        size={TILE_PX}
        reach={reach}
        starSize={TILE_STAR_PX}
      />
      <span>{shapeName(arrangement.shape)}</span>
    </button>
  );
}

function Building({ at }: { at: Pt }) {
  const t = useT();
  const state = useStarBuilderStore();
  const { close, setStar, setStarClass, setNoPlanets, place } = state;
  const join = useAddSystemStore((s) => s.join);
  const setJoin = useAddSystemStore((s) => s.setJoin);
  const filed = useGeneratorStore((s) => s.filed);
  const starClasses = useGameDataStore((s) => s.starClasses);
  const loaded = useLoadedNow();
  const { arrangements, starTypes, read, retry } = useStarData();
  const reach = useMemo(() => systemReach(arrangements), [arrangements]);
  const { arrangement, slots, spare } = useMemo(
    () => builtStars(state.layout, state.stars, arrangements, starTypes),
    [state.layout, state.stars, arrangements, starTypes],
  );
  const known = filed.get(starsKey(slots));
  const automatic = known?.kind === "filed" ? known.starClass : undefined;
  useEffect(() => {
    useGeneratorStore.getState().fileStars(slots);
  }, [slots, loaded]);

  const refusal = useAddSystemPreview(at.x, at.y);
  const names = slots.map((star) => starTypeName(starTypes, star));
  const blocked =
    refusal?.reason ?? (arrangement === null ? t("fields.star_builder.reading") : null);
  const canPlace = blocked === null;
  const spot = `${at.x.toFixed(2)}, ${at.y.toFixed(2)}`;

  return (
    <BuilderDialog
      title={t("fields.star_builder.title")}
      className="sb"
      onClose={close}
      onSubmit={() => {
        if (canPlace) void place();
      }}
      choices={
        <>
          <BuilderChoice heading={t("fields.star_builder.arrangement")}>
            <ReadLine read={read} waiting={t("fields.star_builder.reading")} onRetry={retry} />
            <div className="sb-tiles">
              {(arrangements ?? []).map((a) => (
                <Tile
                  key={a.layout}
                  arrangement={a}
                  slots={slots}
                  starTypes={starTypes}
                  reach={reach}
                  chosen={a.layout === arrangement?.layout}
                />
              ))}
            </div>
          </BuilderChoice>
          <BuilderChoice heading={t("fields.star_builder.stars")}>
            {slots.map((star, i) => (
              <div key={i} className="sb-slot">
                <span className="muted">{i + 1}</span>
                <StarSlot
                  label={t("fields.star_builder.star_n", { n: String(i + 1) })}
                  star={star}
                  starTypes={starTypes}
                  triggerClassName="edit-field"
                  floating
                  onPick={(key) => setStar(i, key)}
                />
              </div>
            ))}
            {spare !== null && (
              <div className="sb-slot off">
                <span className="muted">{slots.length + 1}</span>
                <StarSlot
                  label={t("fields.star_builder.star_n", { n: String(slots.length + 1) })}
                  star={spare}
                  starTypes={starTypes}
                  triggerClassName="edit-field"
                  floating
                  disabledReason={t("fields.star_builder.unused_slot")}
                  onPick={() => undefined}
                />
              </div>
            )}
            <GameSetsStack count={slots.length} starTypes={starTypes} />
          </BuilderChoice>
          <BuilderChoice heading={t("fields.star_builder.map_icon")}>
            <MapIconPicker
              label={t("fields.star_builder.map_icon")}
              automatic={automatic}
              chosen={chosenClass(state.starClass, starClasses)}
              triggerClassName="edit-field"
              floating
              onPick={setStarClass}
            />
            <label className="check-row">
              <input
                type="checkbox"
                checked={state.noPlanets}
                onChange={(e) => setNoPlanets(e.currentTarget.checked)}
              />
              {t("fields.star_builder.no_planets")}
            </label>
            <label className="check-row">
              <input
                type="checkbox"
                checked={join}
                onChange={(e) => setJoin(e.currentTarget.checked)}
              />
              {t("fields.star_builder.join")}
            </label>
          </BuilderChoice>
        </>
      }
      result={
        <>
          {arrangement && (
            <StarDiagram
              diagram={arrangement.diagram}
              stars={slots}
              size={PREVIEW_PX}
              reach={reach}
              starSize={PREVIEW_STAR_PX}
              labels={slots.map((_, i) => `${i + 1}`)}
              label={joinStarNames(names)}
            />
          )}
          <div className="muted sb-note">{t("fields.star_builder.planets_note")}</div>
          <SymmetryNote at={at} className="muted sb-note" />
          {refusal && <div className="warn sb-note">{refusal.reason}</div>}
        </>
      }
      foot={
        <WindowFoot
          note={t("fields.star_builder.new_system_at", { spot })}
          action={t("fields.star_builder.place")}
          disabled={!canPlace}
          blocked={blocked}
          onCancel={close}
        />
      }
    />
  );
}

/**
 * The builder: a system of two to four of the player's own stars in one of the game's arrangements,
 * placed at the right-clicked point of a save.
 */
export function StarBuilder() {
  const point = useStarBuilderStore((s) => s.point);
  return point === null ? null : <Building at={point} />;
}
