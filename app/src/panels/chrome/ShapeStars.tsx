import { t } from "../../lib/i18n";
import { MIX_CLASS_HINT, SHAPE_OPTIONS } from "../../lib/shapes/shapeCopy";
import { firstMix, shortStarList, withTicks } from "../../lib/shapes/starList";
import type { StarChoice } from "../../lib/shapes/stars";
import { useGeneratorStore, type GeneratorStarClass } from "../../store/generatorStore";
import { useT } from "../../store/languageStore";
import { useStarPickerStore } from "../../store/starPickerStore";
import { useToolStore } from "../../store/toolStore";
import { Select, type SelectChoice } from "../Select";
import { useGeneratorData } from "../useGeneratorData";
import { useStarClassLabel } from "../useStarClassLabel";
import { CheckOption } from "./toolFields";

/** What the Stars drop-down's value starts with for one star class, before the class's key. */
const ONE_PREFIX = "one:";
/** The value of the drop-down's row that opens the star picker, which sets no stars itself. */
const MORE = "more";

/**
 * The Stars drop-down's choices, each with the stars it sets, or null for the one that opens the
 * star picker: Random, a mix, and the classes of `listed`. One class the game data lacks, as one
 * remembered from another install, is listed as chosen so the drop-down shows it.
 */
function starOptions(
  classes: readonly GeneratorStarClass[],
  listed: readonly GeneratorStarClass[],
  stars: StarChoice,
): Array<SelectChoice<string> & { stars: StarChoice | null }> {
  const lacked = stars.kind === "one" && !classes.some((c) => c.key === stars.class) ? stars : null;
  return [
    { value: "random", label: "chrome.shape.stars_random", stars: { kind: "random" } },
    { value: "mix", label: "chrome.shape.stars_mix", stars: firstMix(classes, stars) },
    ...listed.map((c) => ({
      value: ONE_PREFIX + c.key,
      text: c.label,
      stars: { kind: "one", class: c.key } as const,
    })),
    ...(lacked
      ? [
          {
            value: ONE_PREFIX + lacked.class,
            text: t("chrome.shape.star_lacking", { class: lacked.class }),
            stars: lacked,
          },
        ]
      : []),
    ...(classes.some((c) => !c.regular)
      ? [{ value: MORE, label: "chrome.shape.stars_more", stars: null } as const]
      : []),
  ];
}

/**
 * Which stars a save's shape rolls: the game's usual mix, one class for all, or a mix of the
 * ticked classes. It lists the base game's single stars and what is chosen; the star picker has
 * the rest. Shown once the generator's classes are read.
 */
export function StarsRow({ stars }: { stars: StarChoice }) {
  const t = useT();
  useGeneratorData();
  const classes = useGeneratorStore((s) => s.starClasses);
  const setShapeStars = useToolStore((s) => s.setShapeStars);
  const openPicker = useStarPickerStore((s) => s.open);
  const short = shortStarList(classes ?? [], stars);
  const label = useStarClassLabel(short.map((c) => c.key));
  if (classes === null) return null;
  const listed = short.map((c) => ({ ...c, label: label(c.key, c.label) }));
  const options = starOptions(classes, listed, stars);
  return (
    <>
      <label className="tool-option" title={t(SHAPE_OPTIONS.stars.hint)}>
        {t(SHAPE_OPTIONS.stars.label)}
        <Select
          value={stars.kind === "one" ? ONE_PREFIX + stars.class : stars.kind}
          choices={options}
          label={t(SHAPE_OPTIONS.stars.label)}
          onChange={(v) => {
            const picked = options.find((o) => o.value === v);
            if (picked?.stars) setShapeStars(picked.stars);
            else if (v === MORE) openPicker("one", stars.kind === "one" ? stars.class : null);
          }}
        />
      </label>
      {stars.kind === "mix" && (
        <div className="shape-mix">
          <div className="shape-mix-list">
            {listed.map((c) => (
              <CheckOption
                key={c.key}
                copy={{ text: c.label, hint: MIX_CLASS_HINT }}
                checked={stars.classes.includes(c.key)}
                onChange={(on) => setShapeStars(withTicks(stars.classes, [c.key], on))}
              />
            ))}
          </div>
          {classes.some((c) => !c.regular) && (
            <button
              type="button"
              title={t("chrome.shape.stars_more_hint")}
              onClick={() => openPicker("mix", null)}
            >
              {t("chrome.shape.stars_more")}
            </button>
          )}
        </div>
      )}
    </>
  );
}
