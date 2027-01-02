import type { CSSProperties } from "react";
import type { BodyClassPick } from "../../../generated/BodyClassPick";
import type { PlanetSummary } from "../../../generated/PlanetSummary";
import { moonHosts, RANDOM_BODY_LABEL } from "../../../lib/addBody";
import { bodyLine } from "../../../lib/addBodyRows";
import { bodyClassName } from "../../../lib/details/labels";
import { landscapeRow } from "../../../lib/details/planetLandscape";
import { modelLabel } from "../../../lib/details/planetModel";
import { valueOf } from "../../../lib/read";
import { listed } from "../../../lib/text";
import { StillCanvas } from "../../../map/still/StillCanvas";
import { systemPicture } from "../../../map/system/picture/SystemPicture";
import { useT } from "../../../store/app/languageStore";
import { useSystemNames } from "../../../store/browserRows";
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
import { NumberField } from "../../chrome/tools/NumberField";
import { RadioButtons } from "../../chrome/tools/RadioButtons";
import { EditBlock, EditNote, EditRow, PickerField } from "../../EditField";
import { useSystemBodyNamer } from "../../useBodyName";
import { landscapePicture, planetPictures } from "../builders/look";
import { Picture } from "../builders/Picture";
import { useCentreName } from "../../useCentreName";

/** The value of the star among the bodies a new one can go round. */
const STAR = "star";

/** The size a planet fills its large picture at, and the least of the picture a small one fills. */
const FULL_SIZE = 30;
const LEAST_SCALE = 0.35;

/** How many times the class's largest size the slider runs to; a larger one is typed. */
const SLIDER_REACH = 2;

/** How much of its large picture a body of `size` fills, so a small one looks small beside a large one. */
const pictureScale = (size: number | null): number =>
  Math.min(1, Math.max(LEAST_SCALE, Math.sqrt((size ?? FULL_SIZE) / FULL_SIZE)));

/** What the body goes round: the star, or a planet that takes moons. Plain text where only the star can be. */
function AroundField({ system, around }: { system: number; around: number | null }) {
  const t = useT();
  const setAround = useAddBodyStore((s) => s.setAround);
  const planets = useDetailsStore((s) => s.details.get(system)?.planets);
  const planetClasses = useGameDataStore((s) => s.planetClasses);
  const starClasses = useGameDataStore((s) => s.starClasses);
  const nameOf = useSystemBodyNamer(system);
  const star = useCentreName(system) ?? t("entity.orbit.the_star");
  const hosts = moonHosts(planets ?? [], { planetClasses, starClasses });
  if (hosts.length === 0) return star;
  const items = [
    { key: STAR, label: star },
    ...hosts.map(({ id }) => ({ key: String(id), label: nameOf(id) ?? `#${id}` })),
  ];
  return (
    <PickerField
      label={t("edits.add_body.around")}
      current={items.find(({ key }) => key === String(around)) ?? items[0]}
      items={items}
      onPick={(key) => setAround(key === STAR ? null : Number(key))}
    />
  );
}

/** A random size, or one chosen on a slider with the sizes the game gives the class marked. */
function SizeRows({ pick, rolled }: { pick: BodyClassPick; rolled: number | null }) {
  const t = useT();
  const size = useAddBodyStore((s) => s.size);
  const setSize = useAddBodyStore((s) => s.setSize);
  const { min_size: min, max_size: max } = pick;
  const chosen = sizeOf(pick, size);
  const end = max * SLIDER_REACH;
  const along = (value: number) => (value - 1) / (end - 1);
  return (
    <>
      <EditRow label={t("core.field.size")}>
        <RadioButtons
          label={t("core.field.size")}
          choices={[
            { value: "random", label: t(RANDOM_BODY_LABEL) },
            { value: "chosen", label: t("edits.add_body.choose_size") },
          ]}
          value={chosen === null ? "random" : "chosen"}
          onPick={(way) => setSize(way === "random" ? null : (chosen ?? rolled ?? min))}
        />
      </EditRow>
      {chosen !== null && (
        <div className="ab-size">
          <input
            type="range"
            min={1}
            max={end}
            value={chosen}
            onChange={(e) => setSize(Number(e.currentTarget.value))}
            aria-label={t("core.field.size")}
            style={{ "--from": along(min), "--to": along(max) } as CSSProperties}
          />
          <NumberField
            label={t("core.field.size")}
            range={{ min: 1 }}
            value={chosen}
            onApply={setSize}
          />
          <span className="ab-usual">
            {min === max
              ? t("edits.add_body.size_in_game", { size: min })
              : t("edits.add_body.sizes_in_game", { min, max })}
          </span>
        </div>
      )}
    </>
  );
}

/** Whether it has a ring. */
function RingRow({ rolled }: { rolled: boolean }) {
  const t = useT();
  const ring = useAddBodyStore((s) => s.ring);
  const setRing = useAddBodyStore((s) => s.setRing);
  return (
    <EditRow label={t("entity.common.ring")}>
      <RadioButtons
        label={t("entity.common.ring")}
        choices={[
          { value: "no", label: t("details.spawn.ring_no") },
          { value: "yes", label: t("details.spawn.ring_yes") },
        ]}
        value={(ring ?? rolled) ? "yes" : "no"}
        onPick={(value) => setRing(value === "yes")}
      />
    </EditRow>
  );
}

/** What was chosen for how it looks, in a field that opens the page to change it. */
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
  const landscape =
    look.landscape === null
      ? null
      : landscapeRow(landscapes, planetClass, className, look.landscape);
  const said =
    landscape === null
      ? [look.model === null ? t(RANDOM_BODY_LABEL) : model]
      : [model, t("entity.look.set_landscape", { name: landscape.label })];
  return (
    <EditRow label={t("entity.look.label")}>
      <button
        type="button"
        className="edit-field ab-look"
        aria-haspopup="dialog"
        title={t("edits.add_body.choose_look")}
        onClick={openLook}
      >
        <span className="ab-look-said">{listed(said, "comma")}</span>
        {landscape !== null && (
          <Picture pictures={[landscapePicture(landscape.art)]} className="ab-landscape" alt="" />
        )}
        <span className="edit-field-icon" aria-hidden="true">
          ✎
        </span>
      </button>
    </EditRow>
  );
}

/** The large picture of the body shown, as the system view draws it, with what it is written on it. */
function BodyPicture({
  planet,
  name,
  line,
}: {
  planet: PlanetSummary | undefined;
  name: string;
  line: string;
}) {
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
      <div className="ab-caption">
        <div className="browse-detail-name">{name}</div>
        <div className="muted">{line}</div>
      </div>
    </div>
  );
}

/** Where the body goes, in words. */
function Where({ system, around }: { system: number; around: number | null }) {
  const t = useT();
  const { radius } = useAddBodyStore((s) => s.at);
  const [systemName] = useSystemNames([system]);
  const name = useCentreName(system) ?? systemName;
  const nameOf = useSystemBodyNamer(system);
  return around === null
    ? t("edits.add_body.orbit_note", { radius: String(Math.round(radius)), name })
    : t("edits.add_body.moon_note", { name: nameOf(around) ?? `#${around}` });
}

/** What it goes round, beside a picture of where, or a note that a click on the map will say. */
function OrbitBlock({ system }: { system: number }) {
  const t = useT();
  const placed = useAddBodyStore((s) => s.shown?.placed ?? null);
  const around = useAddBodyStore((s) => s.around);
  const later = useAddBodyStore(placedLater);
  const field = <AroundField system={system} around={around} />;
  return (
    <EditBlock title={t("entity.orbit.title")}>
      {later ? (
        <>
          <EditRow label={t("edits.add_body.around")}>{field}</EditRow>
          <EditNote>{t("edits.add_body.place_later")}</EditNote>
        </>
      ) : (
        <div className="edit-wide ab-where">
          <StillCanvas
            subject={placed}
            mount={systemPicture}
            className="ab-map"
            label={t("edits.add_body.where")}
          />
          <div className="ab-around">
            <span className="edit-label">{t("edits.add_body.around")}</span>
            <span className="edit-cell">{field}</span>
            <span className="edit-note">
              <Where system={system} around={around} />
            </span>
          </div>
        </div>
      )}
    </EditBlock>
  );
}

/**
 * The highlighted class, or a random one for null, as the body would be placed: a large picture,
 * then what can be chosen of it, which for a random one is nothing, and where it goes.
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
  const classes = useGameDataStore((s) => s.planetClasses);
  const names = useGameDataStore((s) => s.names);
  // The last picture stays while the next is made, but its size and ring are not the next one's.
  const planet = shown === null ? undefined : shownPlanet(shown);
  const own = shown?.ask.class === (pick?.key ?? null) ? planet : undefined;
  const line = () => {
    if (pick !== null) return bodyLine(pick, own?.size ?? null, classes);
    if (own === undefined) return t("edits.add_body.as_the_game_picks");
    const size = t("edits.add_body.one_size", { size: String(own.size ?? 0) });
    return listed([bodyClassName(own.class, names), size], "comma");
  };
  return (
    <div className="browse-detail ab-detail">
      <BodyPicture planet={planet} name={pick?.name ?? t(RANDOM_BODY_LABEL)} line={line()} />
      {refused !== null && <div className="pick-note warn">{refused}</div>}
      {pick !== null && (
        <EditBlock
          title={t(around === null ? "entity.body_page.planet" : "edits.add_body.moon_block")}
        >
          <SizeRows pick={pick} rolled={own?.size ?? null} />
          {takesRing(pick.key, around) && <RingRow rolled={own?.ring === true} />}
          <LookRow planetClass={pick.key} />
        </EditBlock>
      )}
      <OrbitBlock system={system} />
    </div>
  );
}
