import type { BodyClassPick } from "../../../generated/BodyClassPick";
import type { PlanetSummary } from "../../../generated/PlanetSummary";
import { moonHosts, RANDOM_BODY_LABEL } from "../../../lib/addBody";
import { habitableLine } from "../../../lib/addBodyRows";
import { bodyClassName } from "../../../lib/details/labels";
import { landscapeRow } from "../../../lib/details/planetLandscape";
import { modelLabel } from "../../../lib/details/planetModel";
import type { MessageKey } from "../../../lib/i18n";
import { valueOf } from "../../../lib/read";
import { listed } from "../../../lib/text";
import { StillCanvas } from "../../../map/still/StillCanvas";
import { systemPicture } from "../../../map/system/picture/SystemPicture";
import { useT } from "../../../store/app/languageStore";
import { useDetailsStore } from "../../../store/detailsStore";
import { useShownRegistry } from "../../../store/gameData/registryReads";
import { useGameDataStore } from "../../../store/gameDataStore";
import {
  placedLater,
  shownPlanet,
  sizeOf,
  takesRing,
  useAddBodyStore,
} from "../../../store/pickers/addBodyStore";
import { SliderOption } from "../../chrome/toolFields";
import { SelectField } from "../../chrome/tools/SelectField";
import { BrowseFact } from "../../specialPicker/PickNotes";
import { ToggleField } from "../../EditField";
import { useSystemBodyNamer } from "../../useBodyName";
import { landscapePicture, planetPictures } from "../builders/look";
import { Picture } from "../builders/Picture";
import { useCentreName } from "./useCentreName";

/** The value of the star among the bodies a new one can go round. */
const STAR = "star";

const SIZE_LABEL: MessageKey = "core.field.size";

/** The size a planet fills its large picture at, and the least of the picture a small one fills. */
const FULL_SIZE = 30;
const LEAST_SCALE = 0.35;

/** How much of its large picture a body of `size` fills, so a small one looks small beside a large one. */
const pictureScale = (size: number | null): number =>
  Math.min(1, Math.max(LEAST_SCALE, Math.sqrt((size ?? FULL_SIZE) / FULL_SIZE)));

/** What the body goes round: the star, or a planet that takes moons. */
function AroundField({ system, around }: { system: number; around: number | null }) {
  const t = useT();
  const setAround = useAddBodyStore((s) => s.setAround);
  const planets = useDetailsStore((s) => s.details.get(system)?.planets);
  const planetClasses = useGameDataStore((s) => s.planetClasses);
  const starClasses = useGameDataStore((s) => s.starClasses);
  const nameOf = useSystemBodyNamer(system);
  const centre = useCentreName(system);
  const star =
    centre === null
      ? { value: STAR, label: "entity.orbit.the_star" as const }
      : { value: STAR, text: centre };
  const hosts = moonHosts(planets ?? [], { planetClasses, starClasses });
  return (
    <div className="ab-around">
      <span className="k">{t("edits.add_body.around")}</span>
      <SelectField
        label={t("edits.add_body.around")}
        value={around === null ? STAR : String(around)}
        choices={[
          star,
          ...hosts.map(({ id }) => ({ value: String(id), text: nameOf(id) ?? `#${id}` })),
        ]}
        onChange={(value) => setAround(value === STAR ? null : Number(value))}
      />
    </div>
  );
}

/** How many times the class's largest size the slider runs to; a larger one is typed. */
const SLIDER_REACH = 2;

/** The size of a body of `pick`'s class, with the sizes the game gives it marked. */
function SizeField({ pick, rolled }: { pick: BodyClassPick; rolled: number | null }) {
  const t = useT();
  const size = useAddBodyStore((s) => s.size);
  const setSize = useAddBodyStore((s) => s.setSize);
  const { min_size: min, max_size: max } = pick;
  return (
    <>
      <SliderOption
        label={SIZE_LABEL}
        hint="edits.add_body.size_hint"
        range={{ min: 1, max: max * SLIDER_REACH }}
        usual={{ min, max }}
        typed={{ min: 1 }}
        value={sizeOf(pick, size) ?? rolled ?? min}
        field={t(SIZE_LABEL)}
        onChange={setSize}
      />
      <div className="ab-under">
        <span className="ab-usual">
          {min === max
            ? t("edits.add_body.size_in_game", { size: min })
            : t("edits.add_body.sizes_in_game", { min, max })}
        </span>
        <ToggleField
          label={t(RANDOM_BODY_LABEL)}
          title={t("edits.add_body.random_size_hint")}
          checked={size === null}
          onChange={(random) => setSize(random ? null : (rolled ?? min))}
        />
      </div>
    </>
  );
}

/** What was chosen for how it looks, and the button that opens the page to change it. */
function LookRow({ planetClass }: { planetClass: string }) {
  const t = useT();
  const look = useAddBodyStore((s) => s.look);
  const openLook = useAddBodyStore((s) => s.openLook);
  const models = valueOf(useShownRegistry("planetModels", look.model !== null));
  const landscapes = valueOf(useShownRegistry("planetLandscapes", look.landscape !== null));
  const names = useGameDataStore((s) => s.names);
  const className = bodyClassName(planetClass, names);
  const model =
    look.model === null
      ? t("edits.add_body.random_model")
      : t("entity.look.set_model", { name: modelLabel(models, look.model) });
  const said =
    look.landscape === null
      ? [look.model === null ? t(RANDOM_BODY_LABEL) : model]
      : [
          model,
          t("entity.look.set_landscape", {
            name: landscapeRow(landscapes, planetClass, className, look.landscape).label,
          }),
        ];
  return (
    <BrowseFact label={t("entity.look.label")}>
      <span className="ab-look">
        <span>{listed(said, "comma")}</span>
        <button type="button" aria-haspopup="dialog" onClick={openLook}>
          {t("edits.add_body.choose_look")}
        </button>
        {look.landscape !== null && (
          <ChosenLandscape planetClass={planetClass} landscape={look.landscape} />
        )}
      </span>
    </BrowseFact>
  );
}

/** The large picture of the body shown, as the system view draws it. */
function BodyPicture({ planet }: { planet: PlanetSummary | undefined }) {
  const t = useT();
  const names = useGameDataStore((s) => s.names);
  const view = useGameDataStore((s) => s.planetClasses.get(planet?.class ?? ""));
  return (
    <div className="ab-picture">
      {planet !== undefined && (
        <div
          className="ab-scaled"
          style={{ transform: `scale(${pictureScale(planet.size).toFixed(3)})` }}
        >
          <Picture
            pictures={planetPictures(planet, view, {
              model: planet.entity_name ?? null,
              ring: planet.ring === true,
            })}
            className="look-planet"
            alt={t("edits.add_body.picture", { name: bodyClassName(planet.class, names) })}
          />
        </div>
      )}
    </div>
  );
}

/** The landscape chosen for it. */
function ChosenLandscape({ planetClass, landscape }: { planetClass: string; landscape: string }) {
  const t = useT();
  const find = valueOf(useShownRegistry("planetLandscapes", true));
  const names = useGameDataStore((s) => s.names);
  const { art } = landscapeRow(find, planetClass, bodyClassName(planetClass, names), landscape);
  return (
    <Picture
      pictures={[landscapePicture(art)]}
      className="look-landscape"
      alt={t("entity.look.on_planet_screen")}
    />
  );
}

/**
 * The highlighted class, or a random one for null, as the body would be placed: a large picture,
 * what can be chosen of it, and then where it goes in the system with what it goes round, or that a
 * click will say.
 */
export function AddBodyDetail({
  system,
  pick,
  refused,
}: {
  system: number;
  pick: BodyClassPick | null;
  /** Why it can't be added. */
  refused: string | null;
}) {
  const t = useT();
  const shown = useAddBodyStore((s) => s.shown);
  const around = useAddBodyStore((s) => s.around);
  const later = useAddBodyStore(placedLater);
  const ring = useAddBodyStore((s) => s.ring);
  const setRing = useAddBodyStore((s) => s.setRing);
  const classes = useGameDataStore((s) => s.planetClasses);
  const names = useGameDataStore((s) => s.names);
  // The last picture stays while the next is made, but its size and ring are not the next one's.
  const planet = shown === null ? undefined : shownPlanet(shown);
  const own = shown?.ask.class === (pick?.key ?? null) ? planet : undefined;
  const name = pick?.name ?? t(RANDOM_BODY_LABEL);
  return (
    <div className="browse-detail ab-detail">
      <BodyPicture planet={planet} />
      <div className="browse-detail-name">{name}</div>
      <div className="muted">
        {pick === null ? t("edits.add_body.as_the_game_picks") : habitableLine(pick, classes)}
      </div>
      {refused !== null && <div className="pick-note warn">{refused}</div>}
      <div className="browse-facts ab-fields">
        {pick === null ? (
          own !== undefined && (
            <BrowseFact label={t("edits.add_body.this_one")}>
              {listed(
                [
                  bodyClassName(own.class, names),
                  t("edits.add_body.one_size", { size: String(own.size ?? 0) }),
                ],
                "comma",
              )}
            </BrowseFact>
          )
        ) : (
          <>
            <SizeField pick={pick} rolled={own?.size ?? null} />
            {takesRing(pick.key, around) && (
              <label className="browse-fact" title={t("entity.body_page.ring_hint")}>
                <span className="k">{t("entity.common.ring")}</span>
                <span className="edit-field edit-toggle ab-tick">
                  <input
                    type="checkbox"
                    checked={ring ?? own?.ring === true}
                    onChange={(e) => setRing(e.currentTarget.checked)}
                  />
                </span>
              </label>
            )}
            <LookRow planetClass={pick.key} />
          </>
        )}
      </div>
      <div className="ab-where">
        {later ? (
          <div className="ab-map ab-later muted">{t("edits.add_body.place_later")}</div>
        ) : (
          <StillCanvas
            subject={shown?.placed ?? null}
            mount={systemPicture}
            className="ab-map"
            label={t("edits.add_body.where")}
          />
        )}
        <AroundField system={system} around={around} />
      </div>
    </div>
  );
}
