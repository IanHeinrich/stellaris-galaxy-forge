import { useMemo } from "react";
import { t } from "../../lib/i18n";
import { valueOf } from "../../lib/read";
import { MIX_CLASS_HINT, SHAPE_OPTIONS } from "../../lib/shapes/shapeCopy";
import { firstMix, otherTicked, withTicks } from "../../lib/shapes/starList";
import type { StarChoice } from "../../lib/shapes/stars";
import { type GeneratorStarClass } from "../../store/gameData/generatorStore";
import { useT } from "../../store/app/languageStore";
import { requestRegistry, useRegistry } from "../../store/gameData/registryReads";
import { useToolStore } from "../../store/toolStore";
import { ReadLine } from "../ReadLine";
import type { SelectChoice } from "../Select";
import { useOpenStarPicker, useRegularStar } from "../starPicker/useMoreStars";
import { useStarClassLabel } from "../useStarClassLabel";
import { useGameDataStore } from "../../store/gameDataStore";
import { CheckOption } from "./toolFields";
import { SelectField } from "./tools/SelectField";

/** What the Stars drop-down's value starts with for one star class, before the class's key. */
const ONE_PREFIX = "one:";
/** The value of the drop-down's row that opens the star picker, which sets no stars itself. */
const MORE = "more";

/** A generator's class, and whether the short lists show it. */
type OfferedStar = GeneratorStarClass & { regular: boolean };

/**
 * The Stars drop-down's choices, each with the stars it sets, or null for the one that opens the
 * star picker: Random, a mix, and the classes of `listed`. One class the game data lacks, as one
 * remembered from another install, is listed as chosen so the drop-down shows it.
 */
function starOptions(
  classes: readonly OfferedStar[],
  listed: readonly OfferedStar[],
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
    ...(classes.length > listed.length
      ? [
          {
            value: MORE,
            text: t("fields.star_picker.more", { count: classes.length - listed.length }),
            stars: null,
          },
        ]
      : []),
  ];
}

/** The mix's boxes: the regular stars, and the way to the rest, which says how many of them are ticked. */
function MixBoxes({ classes, ticked }: { classes: readonly OfferedStar[]; ticked: string[] }) {
  const t = useT();
  const setShapeStars = useToolStore((s) => s.setShapeStars);
  const openPicker = useOpenStarPicker();
  const regular = classes.filter((c) => c.regular);
  const more = classes.length - regular.length;
  const others = otherTicked(classes, ticked);
  return (
    <div className="shape-mix">
      {regular.map((c) => (
        <CheckOption
          key={c.key}
          copy={{ text: c.label, hint: MIX_CLASS_HINT }}
          checked={ticked.includes(c.key)}
          onChange={(on) => setShapeStars(withTicks(ticked, [c.key], on))}
        />
      ))}
      {more > 0 && (
        <button
          type="button"
          className="shape-mix-more"
          title={t("fields.star_picker.more_hint")}
          onClick={() => openPicker({ kind: "mix" })}
        >
          {others > 0
            ? t("chrome.shape.mix_more", { count: others })
            : t("fields.star_picker.more", { count: more })}
        </button>
      )}
    </div>
  );
}

/**
 * Which stars a save's shape rolls: the game's usual mix, one class for all, or a mix of the
 * ticked classes. It lists the regular stars and the one chosen; the star picker has the rest.
 * Until the generator's classes are read, its label stands beside why they aren't here.
 */
export function StarsRow({ stars }: { stars: StarChoice }) {
  const t = useT();
  const gameData = useGameDataStore((s) => s.status === "ready");
  const read = useRegistry("rolledStarClasses");
  const rolled = valueOf(read);
  const setShapeStars = useToolStore((s) => s.setShapeStars);
  const regular = useRegularStar("rolled");
  const openPicker = useOpenStarPicker();
  const chosen = stars.kind === "one" ? stars.class : null;
  const classes = useMemo(
    () => rolled?.map((c) => ({ ...c, regular: regular(c.key) })) ?? null,
    [rolled, regular],
  );
  const short = classes?.filter((c) => c.regular || c.key === chosen) ?? [];
  const label = useStarClassLabel(short.map((c) => c.key));
  if (classes === null) {
    if (!gameData) return null;
    return (
      <div className="tool-option" title={t(SHAPE_OPTIONS.stars.hint)}>
        {t(SHAPE_OPTIONS.stars.label)}
        <ReadLine
          read={read}
          waiting=""
          className="muted shape-unread"
          onRetry={() => requestRegistry("rolledStarClasses")}
        />
      </div>
    );
  }
  const listed = short.map((c) => ({ ...c, label: label(c.key, c.label) }));
  const options = starOptions(classes, listed, stars);
  return (
    <>
      <label className="tool-option" title={t(SHAPE_OPTIONS.stars.hint)}>
        {t(SHAPE_OPTIONS.stars.label)}
        <SelectField
          value={chosen === null ? stars.kind : ONE_PREFIX + chosen}
          choices={options}
          label={t(SHAPE_OPTIONS.stars.label)}
          onChange={(v) => {
            const picked = options.find((o) => o.value === v);
            if (picked?.stars) setShapeStars(picked.stars);
            else if (v === MORE) {
              const onPick = (key: string) => setShapeStars({ kind: "one", class: key });
              openPicker({ kind: "one", offer: { kind: "rolled" }, onPick }, chosen);
            }
          }}
        />
      </label>
      {stars.kind === "random" && (
        <div className="muted tool-hint shape-odds">{t("overlays.menu.random_odds")}</div>
      )}
      {stars.kind === "mix" && <MixBoxes classes={classes} ticked={stars.classes} />}
    </>
  );
}
