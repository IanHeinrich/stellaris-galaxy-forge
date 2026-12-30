import { bodySize } from "../bodyFields";
import type { PlanetSummary } from "../../../../../generated/PlanetSummary";
import type { SystemNode } from "../../../../../generated/SystemNode";
import type { PlanetEditAdapter, PlanetLook } from "../../../../../lib/details/picker";
import { STAR_LOOK_NOTE } from "../../../../../lib/details/planetClass";
import { STAR_MODEL_TITLE } from "../../../../../lib/details/planetModel";
import { starTypeChoices, starTypeRows } from "../../../../../lib/details/starBody";
import { currentStarBodies, STARS_NEED_GAME_DATA } from "../../../../../lib/details/starClass";
import { nodeName } from "../../../../../lib/names";
import { useDetailsStore } from "../../../../../store/detailsStore";
import { hasGameData, useGameDataStore } from "../../../../../store/gameDataStore";
import { useT } from "../../../../../store/app/languageStore";
import { EditBlock, EditNote, EditRow, PickerField } from "../../../../EditField";
import type { IconPickerItem } from "../../../../IconPicker";
import { LookField } from "../../../../overlays/builders/LookField";
import { StarRowIcon, StarTriggerIcon } from "../../../../StarIcon";
import { READING_STARS } from "../../../system/StarClassLine";
import { useNamed } from "../../../../useNamed";
import { SizeField } from "./SizeField";
import { useShortStarItems } from "../../../../starPicker/useMoreStars";
import { useShortStarNames } from "../../../../starPicker/useShortStarNames";
import { useSingleStarClasses } from "../../../../useSingleStarClasses";

/**
 * A star body's type, as a field offering every planet class the game flags `star`. Like the
 * system's star class it waits, disabled, while the system's details are unread or stale.
 */
function StarTypeField({
  planet,
  system,
  looks,
  edits,
}: {
  planet: PlanetSummary;
  system: SystemNode;
  /** Whether it has a look of its own to lose. */
  looks: boolean;
  edits: PlanetEditAdapter;
}) {
  const t = useT();
  const singles = useSingleStarClasses();
  const gameData = useGameDataStore(hasGameData);
  const planetClasses = useGameDataStore((s) => s.planetClasses);
  const starClasses = useGameDataStore((s) => s.starClasses);
  const stale = useDetailsStore((s) => s.stale.has(system.id));
  const read = useDetailsStore((s) => s.details.get(system.id));
  const fresh = currentStarBodies(read, stale, planetClasses, starClasses);
  const choices = starTypeChoices(planet.class, planetClasses);
  const named = useNamed([planet.class, ...choices]);
  const label = useShortStarNames([planet.class, ...choices], named);

  const icon = (key: string, Icon: typeof StarRowIcon) => {
    const view = singles.get(key);
    return view && <Icon view={view} />;
  };
  const items: IconPickerItem[] = starTypeRows(choices, label).map((row) => ({
    ...row,
    fullLabel: named(row.key),
    icon: icon(row.key, StarRowIcon),
  }));
  const current: IconPickerItem = {
    key: planet.class,
    label: label(planet.class),
    fullLabel: named(planet.class),
    icon: icon(planet.class, StarTriggerIcon),
  };
  const pick = (key: string) => {
    if (fresh && key !== planet.class)
      void edits.setStarType(key, { ...system, bodies: fresh }, starClasses);
  };
  const offer = { kind: "types", keys: [planet.class, ...choices] } as const;
  const listed = useShortStarItems(items, planet.class, offer, pick, nodeName(system.name));
  const reason = !gameData
    ? t(STARS_NEED_GAME_DATA)
    : fresh === null
      ? t(READING_STARS)
      : choices.length === 0
        ? t("entity.star.no_choice")
        : undefined;
  return (
    <>
      <EditRow label={t("entity.star.type")}>
        <PickerField
          label={t("entity.star.type")}
          title={t("entity.star.type_hint")}
          disabledReason={reason}
          current={current}
          items={listed.items}
          onPick={listed.onPick}
        />
      </EditRow>
      {looks && reason === undefined && <EditNote>{t(STAR_LOOK_NOTE)}</EditNote>}
    </>
  );
}

/** A star body's type, size and `look`, the fields its page opens with; null for no Look row. */
export function StarBlock({
  planet,
  system,
  look,
  edits,
}: {
  planet: PlanetSummary;
  system: SystemNode;
  look: PlanetLook | null;
  edits: PlanetEditAdapter;
}) {
  const t = useT();
  return (
    <EditBlock title={t("entity.star.title")}>
      <StarTypeField planet={planet} system={system} looks={look !== null} edits={edits} />
      <EditRow label={t("core.field.size")}>
        <SizeField edits={edits} size={bodySize(planet)} />
      </EditRow>
      {look !== null && (
        <LookField
          system={system.id}
          body={planet.id}
          planetClass={planet.class}
          current={look}
          title={STAR_MODEL_TITLE}
        />
      )}
    </EditBlock>
  );
}
