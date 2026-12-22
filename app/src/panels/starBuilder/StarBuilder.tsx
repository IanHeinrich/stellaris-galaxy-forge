import { EditButton } from "../EditControls";
import { useEffect, useMemo, useRef } from "react";
import type { Arrangement } from "../../generated/Arrangement";
import type { StarType } from "../../generated/StarType";
import { joinStarNames } from "../../lib/details/starBody";
import { crisisVariantKeys } from "../../lib/details/starClass";
import type { Pt } from "../../lib/geometry/pt";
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
import type { NewSystems } from "../../lib/specialPicks";
import { useGameDataStore } from "../../store/gameDataStore";
import { useT } from "../../store/languageStore";
import { starsKey, useGeneratorStore } from "../../store/generatorStore";
import { useSpecialPickerStore } from "../../store/specialPickerStore";
import { builtStars, useStarBuilderStore } from "../../store/starBuilderStore";
import { useBeside } from "../browseDialog/useBeside";
import { Dialog, DialogFrame } from "../Dialog";
import { useAddSystemPreview } from "../useAddSystemPreview";
import { useStarData } from "../useGeneratorData";
import { useNewSystemPreview } from "../useNewSystemPreview";
import { StarDiagram } from "../StarDiagram";
import { useOpenStarPicker } from "../starPicker/useMoreStars";
import { MapIconPicker, StarSlot } from "../StarPickers";
import "./starBuilder.css";

const TILE_PX = 64;
const TILE_STAR_PX = 14;
const PREVIEW_PX = 200;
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

function Building({ at, anchor, perUnit }: { at: Pt; anchor: Pt; perUnit: Pt }) {
  const t = useT();
  const state = useStarBuilderStore();
  const { close, setStar, setStarClass, setNoPlanets, place } = state;
  const join = useSpecialPickerStore((s) => s.join);
  const setJoin = useSpecialPickerStore((s) => s.setJoin);
  const filed = useGeneratorStore((s) => s.filed);
  const { arrangements, starTypes } = useStarData();
  const reach = useMemo(() => systemReach(arrangements), [arrangements]);
  const { arrangement, slots, spare } = useMemo(
    () => builtStars(state.layout, state.stars, arrangements, starTypes),
    [state.layout, state.stars, arrangements, starTypes],
  );
  const known = filed.get(starsKey(slots));
  const automatic = known?.kind === "filed" ? known.starClass : undefined;
  useEffect(() => {
    useGeneratorStore.getState().fileStars(slots);
  }, [slots]);

  const refusal = useAddSystemPreview(at.x, at.y);
  const added = useMemo(
    (): NewSystems => ({
      places: [{ x: at.x, y: at.y, star_class: null, refused: refusal?.reason ?? null }],
      lanes: [],
    }),
    [at.x, at.y, refusal?.reason],
  );
  const { preview, area } = useNewSystemPreview(added, join, at, anchor, perUnit);
  const inner = useRef<HTMLDivElement>(null);
  const placed = useBeside(area, inner, close);

  const names = slots.map((star) => starTypeName(starTypes, star));
  const blocked =
    refusal?.reason ?? (arrangement === null ? t("fields.star_builder.reading") : null);
  const canPlace = blocked === null;
  const spot = `${at.x.toFixed(2)}, ${at.y.toFixed(2)}`;

  return (
    <Dialog className="sb" style={placed} label={t("fields.star_builder.title")} onClose={close}>
      <div ref={inner} className="sb-inner">
        <DialogFrame
          title={t("fields.star_builder.title")}
          onSubmit={(e) => {
            e.preventDefault();
            if (canPlace) void place();
          }}
          actions={
            <>
              <button type="button" onClick={close}>
                {t("fields.star_builder.cancel")}
              </button>
              <EditButton
                type="submit"
                sends={
                  preview?.pairs.length
                    ? ["AddSystemFromSpec", "AddLanePairs"]
                    : "AddSystemFromSpec"
                }
                className="primary"
                disabledReason={blocked ?? undefined}
              >
                {t("fields.star_builder.place")}
              </EditButton>
            </>
          }
          note={<span className="muted">{t("fields.star_builder.new_system_at", { spot })}</span>}
        >
          <div className="sb-cols">
            <div className="sb-choices">
              <h4>{t("fields.star_builder.arrangement")}</h4>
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
              <h4>{t("fields.star_builder.stars")}</h4>
              {slots.map((star, i) => (
                <div key={i} className="sb-slot">
                  <span className="muted">{i + 1}</span>
                  <StarSlot
                    label={t("fields.star_builder.star_n", { n: String(i + 1) })}
                    sends={null}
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
                    sends={null}
                    star={spare}
                    starTypes={starTypes}
                    triggerClassName="edit-field"
                    floating
                    disabledReason={t("fields.star_builder.unused_slot")}
                    onPick={() => undefined}
                  />
                </div>
              )}
              <h4>{t("fields.star_builder.map_icon")}</h4>
              <MapIconPicker
                label={t("fields.star_builder.map_icon")}
                sends={null}
                automatic={automatic}
                chosen={state.starClass}
                triggerClassName="edit-field"
                floating
                onPick={setStarClass}
              />
              <label className="sp-extras">
                <input
                  type="checkbox"
                  checked={state.noPlanets}
                  onChange={(e) => setNoPlanets(e.currentTarget.checked)}
                />
                {t("fields.star_builder.no_planets")}
              </label>
              <label className="sp-extras">
                <input
                  type="checkbox"
                  checked={join}
                  onChange={(e) => setJoin(e.currentTarget.checked)}
                />
                {t("fields.star_builder.join")}
              </label>
            </div>
            <div className="sb-preview">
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
              {refusal && <div className="warn sb-note">{refusal.reason}</div>}
              <GameSetsStack count={slots.length} starTypes={starTypes} />
            </div>
          </div>
        </DialogFrame>
      </div>
    </Dialog>
  );
}

/**
 * The builder: a system of two to four of the player's own stars in one of the game's arrangements,
 * beside the right-clicked point of a save, placed there.
 */
export function StarBuilder() {
  const open = useStarBuilderStore((s) => s.open);
  const at = useStarBuilderStore((s) => s.at);
  const anchor = useStarBuilderStore((s) => s.anchor);
  const perUnit = useStarBuilderStore((s) => s.perUnit);
  return open && at !== null && anchor !== null ? (
    <Building at={at} anchor={anchor} perUnit={perUnit} />
  ) : null;
}
