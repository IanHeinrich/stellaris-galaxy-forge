import { useEffect, useMemo } from "react";
import type { Arrangement } from "../../generated/Arrangement";
import type { PlacedSystem } from "../../generated/PlacedSystem";
import type { StarType } from "../../generated/StarType";
import { arrangementNames, starCounts } from "../../lib/arrangements";
import { joinStarNames } from "../../lib/details/starBody";
import { crisisVariantKeys } from "../../lib/details/starClass";
import type { Pt } from "../../lib/geometry/pt";
import {
  arrangementsOf,
  gameStarSets,
  shortStarNames,
  starTypeName,
  systemReach,
} from "../../lib/multiStar";
import { StillCanvas } from "../../map/still/StillCanvas";
import { systemPicture } from "../../map/system/picture/SystemPicture";
import { useT } from "../../store/app/languageStore";
import { useGameDataStore, useLoadedNow } from "../../store/gameDataStore";
import { starsKey, useGeneratorStore } from "../../store/gameData/generatorStore";
import { useAddSystemStore } from "../../store/pickers/addSystemStore";
import { builtStars, chosenClass, useStarBuilderStore } from "../../store/pickers/starBuilderStore";
import { WhereMap } from "../addSystem/AddDetail";
import { planetsText } from "../addSystem/rowFacts";
import { BuilderChoice, BuilderDialog } from "../browseDialog/BuilderDialog";
import { WindowFoot } from "../browseDialog/WindowFoot";
import { ReadLine } from "../ReadLine";
import { StarDiagram } from "../StarDiagram";
import { MapIconPicker, StarSlot } from "../StarPickers";
import { useOpenStarPicker } from "../starPicker/useMoreStars";
import { SymmetryNote } from "../SymmetryNote";
import { useAddSystemPreview } from "../useAddSystemPreview";
import { useStarData } from "../useGeneratorData";
import "../panels.css";
import "../addSystem/addSystem.css";
import "./starBuilder.css";

const TILE_PX = 64;
const TILE_STAR_PX = 14;
const NO_SYSTEMS: readonly PlacedSystem[] = [];

/**
 * The game's own sets of `count` stars: the base game's as chips, each named short by its stars,
 * its full name its title, and the way to the sets mods add. A chip fills the slots.
 */
function GameSets({ count, starTypes }: { count: number; starTypes: readonly StarType[] | null }) {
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
    <div className="sb-sets">
      <div className="muted sb-sets-label">{t("fields.star_builder.game_sets")}</div>
      <div className="sb-chips">
        {chips.map(({ view, text, full }) => (
          <button
            key={view.key}
            type="button"
            className="sb-chip"
            title={full}
            onClick={() => fillStars(view.planet_keys)}
          >
            {text}
          </button>
        ))}
        {more > 0 && (
          <button type="button" className="sb-chip" onClick={pickSet}>
            {t("fields.star_picker.more", { count: more })}
          </button>
        )}
      </div>
    </div>
  );
}

/** One arrangement as a tile, a diagram of the stars chosen where it would put them. */
function Tile({
  arrangement,
  name,
  slots,
  reach,
  chosen,
}: {
  arrangement: Arrangement;
  name: string;
  slots: readonly string[];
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
        stars={slots}
        size={TILE_PX}
        reach={reach}
        starSize={TILE_STAR_PX}
      />
      <span className="sb-tile-name">{name}</span>
      <span className="muted">{planetsText(arrangement.planets)}</span>
    </button>
  );
}

function Building({ at }: { at: Pt }) {
  const t = useT();
  const state = useStarBuilderStore();
  const { close, setCount, setStar, setStarClass, setNoPlanets, shuffle, place } = state;
  const join = useAddSystemStore((s) => s.join);
  const setJoin = useAddSystemStore((s) => s.setJoin);
  const filed = useGeneratorStore((s) => s.filed);
  const starClasses = useGameDataStore((s) => s.starClasses);
  const loaded = useLoadedNow();
  const { arrangements, starTypes, read, retry } = useStarData();
  const reach = useMemo(() => systemReach(arrangements), [arrangements]);
  const { arrangement, slots } = useMemo(
    () => builtStars(state.layout, state.stars, arrangements, starTypes, starClasses),
    [state.layout, state.stars, arrangements, starTypes, starClasses],
  );
  const short = useMemo(() => shortStarNames(starTypes ?? [], true), [starTypes]);
  const called = arrangementNames(arrangements ?? []);
  const name = arrangement === null ? "" : (called.get(arrangement.layout) ?? "");
  // The last picture stays while the next is made.
  const system = state.shown?.system ?? null;
  const shown = useMemo(() => (system === null ? NO_SYSTEMS : [system]), [system]);
  const known = filed.get(starsKey(slots));
  const automatic = known?.kind === "filed" ? known.starClass : undefined;
  useEffect(() => {
    useGeneratorStore.getState().fileStars(slots);
  }, [slots, loaded]);

  const refusal = useAddSystemPreview(at.x, at.y);
  const refused = refusal?.reason ?? state.failed;
  const blocked =
    refused ??
    (arrangement === null || starTypes === null ? t("fields.star_builder.reading") : null);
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
          <BuilderChoice heading={t("fields.star_builder.how_many")}>
            <ReadLine read={read} waiting={t("fields.star_builder.reading")} onRetry={retry} />
            <div className="sb-counts">
              {starCounts(arrangements ?? []).map((n) => (
                <button
                  key={n}
                  type="button"
                  aria-label={t("counts.star", { n })}
                  aria-pressed={n === arrangement?.stars}
                  onClick={() => setCount(n)}
                >
                  {n}
                </button>
              ))}
            </div>
          </BuilderChoice>
          <BuilderChoice heading={t("fields.star_builder.arrangement")}>
            <div className="sb-tiles">
              {arrangementsOf(arrangements ?? [], slots.length).map((a) => (
                <Tile
                  key={a.layout}
                  arrangement={a}
                  name={called.get(a.layout) ?? ""}
                  slots={slots}
                  reach={reach}
                  chosen={a.layout === arrangement?.layout}
                />
              ))}
            </div>
          </BuilderChoice>
          <BuilderChoice heading={t("fields.star_builder.stars")}>
            <div className="sb-slots">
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
            </div>
            <GameSets count={slots.length} starTypes={starTypes} />
          </BuilderChoice>
        </>
      }
      result={
        <>
          <StillCanvas
            subject={system}
            mount={systemPicture}
            className="as-picture sb-picture"
            label={t("fields.add_system.picture", { name })}
          />
          <div className="browse-detail-name">{name}</div>
          <div className="muted">{joinStarNames(slots.map(short))}</div>
          <div className="as-where sb-where">
            <WhereMap at={at} shown={shown} join={join} />
            <div className="sb-options">
              <span className="muted">{t("fields.star_builder.map_icon")}</span>
              <MapIconPicker
                label={t("fields.star_builder.map_icon")}
                automatic={automatic}
                chosen={chosenClass(state.starClass, starClasses)}
                ownStars={t("fields.star_builder.own_stars")}
                triggerClassName="edit-field"
                floating
                onPick={setStarClass}
              />
              <label className="check-row">
                <input
                  type="checkbox"
                  checked={join}
                  onChange={(e) => setJoin(e.currentTarget.checked)}
                />
                {t("fields.star_builder.join")}
              </label>
              <label className="check-row">
                <input
                  type="checkbox"
                  checked={state.noPlanets}
                  onChange={(e) => setNoPlanets(e.currentTarget.checked)}
                />
                {t("fields.star_builder.no_planets")}
              </label>
            </div>
          </div>
          {refused !== null && <div className="warn sb-note">{refused}</div>}
          <SymmetryNote at={at} className="muted sb-note" />
        </>
      }
      foot={
        <WindowFoot
          note={t("fields.star_builder.new_system_at", { spot })}
          action={t("fields.star_builder.place")}
          disabled={!canPlace}
          blocked={blocked}
          onCancel={close}
        >
          <button type="button" disabled={arrangement === null} onClick={shuffle}>
            {t("fields.special_picker.shuffle")}
          </button>
        </WindowFoot>
      }
    />
  );
}

/**
 * The builder: a system of the player's own stars in one of the arrangements the install has, shown
 * as it would be placed at the right-clicked point of a save.
 */
export function StarBuilder() {
  const point = useStarBuilderStore((s) => s.point);
  return point === null ? null : <Building at={point} />;
}
