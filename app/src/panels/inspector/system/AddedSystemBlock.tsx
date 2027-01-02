import { useEffect, useMemo } from "react";
import type { Arrangement } from "../../../generated/Arrangement";
import type { SystemNode } from "../../../generated/SystemNode";
import {
  ADDED_THIS_SESSION,
  DELETABLE_UNTIL_REOPENED,
  NEEDS_GAME_DATA,
} from "../../../lib/addSystem";
import { isStarBody, singleStarClasses } from "../../../lib/details/starBody";
import { DELETE_SYSTEM } from "../../../lib/details/systemRemoval";
import { arrangementNames } from "../../../lib/arrangements";
import { arrangementOf, fitSlots } from "../../../lib/multiStar";
import { nodeName } from "../../../lib/names";
import { useCanEdit } from "../../../store/fileSessionStore";
import { useGameDataStore, useLoadedNow } from "../../../store/gameDataStore";
import { useT } from "../../../store/app/languageStore";
import { specialFor, starsKey, useGeneratorStore } from "../../../store/gameData/generatorStore";
import { removeSystems } from "../../../store/editor/removalEdits";
import { spareStar } from "../../../store/pickers/starBuilderStore";
import { EditBlock, EditNote, EditRow, PickerField, TextField } from "../../EditField";
import type { IconPickerItem } from "../../IconPicker";
import { useGeneratorData, useStarData } from "../../useGeneratorData";
import { StarRowIcon, StarTriggerIcon } from "../../StarIcon";
import { MapIconPicker, StarSlot } from "../../StarPickers";
import { useShortStarItems } from "../../starPicker/useMoreStars";
import type { StarOffer } from "../../../store/pickers/starPickerStore";
import {
  rebuildSystem,
  renameAddedSystem,
  rerollSystem,
} from "../../../store/editor/systemAddEdits";
import { ReadNote } from "../../ReadLine";
import { SaveSystemButton } from "./SaveSystemButton";

/** The added system's star is any the generator rolls. */
const ROLLED: StarOffer = { kind: "rolled" };
/** The key of the Arrangement picker's single star: never a layout. */
const ONE_STAR = "__one_star__";

/** What an added system is built of: its stars in list order, its arrangement and whether it has planets. */
interface AddedStars {
  stars: string[];
  /** The arrangement its layout is, or null for a single star or a layout the builder lacks. */
  arrangement: Arrangement | null;
  planets: boolean;
}

/**
 * What `system`'s stars are, read from the bodies it lists, which of them are stars the install
 * says, and its arrangement from its layout, its initializer, among the builder's arrangements.
 */
function useAddedStars(
  system: SystemNode,
  arrangements: readonly Arrangement[] | null,
): AddedStars {
  const planetClasses = useGameDataStore((s) => s.planetClasses);
  const starClasses = useGameDataStore((s) => s.starClasses);
  return useMemo(() => {
    const bodies = system.bodies ?? [];
    const star = (cls: string) => isStarBody(cls, planetClasses, starClasses);
    return {
      stars: bodies.filter((b) => star(b.class)).map((b) => b.class),
      arrangement: arrangementOf(arrangements ?? [], system.initializer),
      planets: system.bodies === undefined || bodies.some((b) => !star(b.class)),
    };
  }, [system.bodies, system.initializer, arrangements, planetClasses, starClasses]);
}

/**
 * What only a save system added this session can have changed: its name, its arrangement, stars
 * and map icon or its star class, its bodies rolled again, and its removal. Each is one edit,
 * applied as the field commits. A system of a Special menu layout rerolls as that layout, and a
 * new class makes it a regular system; a binary or trinary is built again from its stars.
 */
export function AddedSystemBlock({ system }: { system: SystemNode }) {
  const t = useT();
  const deletesHeld = useCanEdit("delete_systems");
  const canSave = useCanEdit("added_systems");
  const views = useGameDataStore((s) => s.starClasses);
  const names = useGameDataStore((s) => s.names);
  const { gameData, picks, stars: classes, ...generator } = useGeneratorData();
  const special = specialFor(picks, system.initializer)?.label;
  const { arrangements, starTypes, ...starData } = useStarData();
  const { stars, arrangement, planets } = useAddedStars(system, arrangements);
  const filed = useGeneratorStore((s) => s.filed);
  const built = arrangement !== null && stars.length === arrangement.stars ? arrangement : null;
  const known = built ? filed.get(starsKey(stars)) : undefined;
  const automatic = known?.kind === "filed" ? known.starClass : undefined;
  const override =
    automatic !== undefined && system.star_class !== automatic ? system.star_class : null;
  const loaded = useLoadedNow();
  useEffect(() => {
    if (built) useGeneratorStore.getState().fileStars(stars);
  }, [built, stars, loaded]);
  const reason = gameData ? undefined : t(NEEDS_GAME_DATA);
  // A change keeps a chosen map icon, which tells only once the automatic class is known.
  const builtReason =
    reason ??
    (!built || automatic !== undefined
      ? undefined
      : known?.kind === "refused"
        ? known.reason
        : t("system.added.reading_class"));
  const spare = built ? spareStar(stars, built.stars, starTypes) : null;
  const offersArrangement = built !== null || stars.length === 1;
  const singles = useMemo(() => singleStarClasses(views), [views]);

  const rebuild = (layout: Arrangement, chosen: readonly string[], starClass: string | null) =>
    void rebuildSystem(system.id, {
      kind: "built",
      layout: layout.layout,
      stars: fitSlots(chosen, layout.stars, starTypes),
      star_class: starClass,
      planets,
    });
  const pickArrangement = (key: string) => {
    if (key === ONE_STAR) {
      if (built) void rerollSystem(system.id, singles.get(stars[0])?.key ?? null);
      return;
    }
    const layout = arrangementOf(arrangements ?? [], key);
    if (layout !== null && layout.layout !== built?.layout) {
      rebuild(layout, stars, built ? override : null);
    }
  };
  const called = arrangementNames(arrangements ?? []);
  const arrangementItems: IconPickerItem[] = [
    { key: ONE_STAR, label: t("system.added.one_star") },
    ...(arrangements ?? []).map((a) => ({ key: a.layout, label: called.get(a.layout) ?? "" })),
  ];

  const icon = (key: string, Icon: typeof StarRowIcon) => {
    const view = views.get(key);
    return view && <Icon view={view} />;
  };
  const items: IconPickerItem[] = classes.map((c) => ({
    key: c.key,
    label: c.label,
    icon: icon(c.key, StarRowIcon),
  }));
  const short = useShortStarItems(
    items,
    system.star_class,
    ROLLED,
    (key) => void rerollSystem(system.id, key),
  );
  const current: IconPickerItem = {
    key: system.star_class,
    label:
      classes.find((c) => c.key === system.star_class)?.label ??
      names.get(system.star_class) ??
      system.star_class,
    icon: icon(system.star_class, StarTriggerIcon),
  };
  return (
    <EditBlock title={t(ADDED_THIS_SESSION)} className="added">
      <EditRow label={t("system.added.name")}>
        <TextField
          kind="text"
          label={t("system.added.name_label")}
          title={t("system.added.name_title")}
          value={system.name.key}
          display={nodeName(system.name)}
          onCommit={(name) => void renameAddedSystem(system.id, name)}
        />
      </EditRow>
      <ReadNote read={generator.read} onRetry={generator.retry} />
      <ReadNote read={starData.read} onRetry={starData.retry} />
      {offersArrangement && arrangements !== null && arrangements.length > 0 && (
        <EditRow label={t("system.added.arrangement")}>
          <PickerField
            label={t("system.added.arrangement")}
            title={t("system.added.arrangement_title")}
            disabledReason={builtReason}
            current={
              built
                ? { key: built.layout, label: called.get(built.layout) ?? built.name }
                : { key: ONE_STAR, label: t("system.added.one_star") }
            }
            items={arrangementItems}
            onPick={pickArrangement}
          />
        </EditRow>
      )}
      {built ? (
        <>
          <EditRow label={t("system.added.stars")}>
            <span className="ins-star-slots">
              {stars.map((star, i) => (
                <StarSlot
                  key={i}
                  label={t("system.added.star_n", { n: i + 1 })}
                  star={star}
                  starTypes={starTypes}
                  triggerClassName="edit-field"
                  disabledReason={builtReason}
                  onPick={(key) => {
                    if (key !== star) {
                      rebuild(
                        built,
                        stars.map((s, j) => (j === i ? key : s)),
                        override,
                      );
                    }
                  }}
                />
              ))}
              {spare !== null && (
                <StarSlot
                  label={t("system.added.star_n", { n: stars.length + 1 })}
                  star={spare}
                  starTypes={starTypes}
                  triggerClassName="edit-field"
                  disabledReason={t("system.added.unused_slot")}
                  onPick={() => undefined}
                />
              )}
            </span>
          </EditRow>
          <EditRow label={t("system.added.map_icon")}>
            <MapIconPicker
              label={t("system.added.map_icon")}
              title={builtReason ?? t("system.added.map_icon_title")}
              disabled={builtReason !== undefined}
              automatic={automatic}
              chosen={override}
              triggerClassName="edit-field"
              onPick={(key) => {
                if (key !== override) rebuild(built, stars, key);
              }}
            />
          </EditRow>
        </>
      ) : (
        <EditRow label={t("system.added.star_class")}>
          <PickerField
            label={t("system.added.star_class")}
            title={t("system.added.star_class_title")}
            disabledReason={reason}
            current={current}
            items={short.items}
            onPick={short.onPick}
          />
        </EditRow>
      )}
      <EditRow label={t("system.added.bodies")}>
        <button
          type="button"
          className="ins-reroll"
          disabled={(built ? builtReason : reason) !== undefined}
          title={
            (built ? builtReason : reason) ??
            (special
              ? t("system.added.reroll_special_title", { label: special })
              : t("system.added.reroll_title"))
          }
          onClick={() => void rerollSystem(system.id)}
        >
          <span aria-hidden="true">↻</span> {t("system.added.reroll")}
        </button>
      </EditRow>
      {known?.kind === "refused" && <EditNote warn>{known.reason}</EditNote>}
      <EditNote>
        {special
          ? t("system.added.rebuilds_special", { label: special })
          : built
            ? t("system.added.rebuilds_stars")
            : t("system.added.replaces_bodies")}
      </EditNote>
      <div className="ins-added-actions">
        {canSave && <SaveSystemButton system={system.id} />}
        <button
          type="button"
          className="ins-danger"
          onClick={() => void removeSystems([system.id])}
        >
          {t(DELETE_SYSTEM)}
        </button>
        {!deletesHeld && <span className="muted">{t(DELETABLE_UNTIL_REOPENED)}</span>}
      </div>
    </EditBlock>
  );
}
