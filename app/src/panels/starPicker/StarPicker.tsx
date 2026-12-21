import { useEffect, useMemo } from "react";
import { shapePath } from "../../lib/placement/rules";
import { crisisVariantKeys, starClassNameKeys, starClassRows } from "../../lib/details/starClass";
import { chosenStars, withTicks } from "../../lib/shapes/starList";
import type { StarChoice } from "../../lib/shapes/stars";
import { useFileSessionStore } from "../../store/fileSessionStore";
import { useGameDataStore } from "../../store/gameDataStore";
import { useGeneratorStore, type GeneratorStarClass } from "../../store/generatorStore";
import { useT } from "../../store/languageStore";
import { useStarPickerStore } from "../../store/starPickerStore";
import { useToolStore } from "../../store/toolStore";
import { BrowseDialog } from "../browseDialog/BrowseDialog";
import type { TreeGroup } from "../browseDialog/GroupTree";
import { StarRowIcon } from "../StarIcon";
import { useNamed } from "../useNamed";
import "./starPicker.css";

/** The generator's classes as rows, each multiple star named by its bodies, in groups by star count. */
function useStarRows(classes: readonly GeneratorStarClass[]) {
  const views = useGameDataStore((s) => s.starClasses);
  const choices = useMemo(() => classes.flatMap((c) => views.get(c.key) ?? []), [classes, views]);
  const named = useNamed(starClassNameKeys(choices));
  // Two classes of one name are told apart by the generator, as "Class O Star (sc_o)".
  const names = new Map(classes.map((c) => [c.key, c.label]));
  return starClassRows(
    choices,
    (key) => names.get(key) ?? named(key),
    crisisVariantKeys(views.values()),
  );
}

function Picking({
  picking,
  classes,
  stars,
}: {
  picking: "one" | "mix";
  classes: readonly GeneratorStarClass[];
  stars: StarChoice;
}) {
  const t = useT();
  const { query, group, highlighted, setQuery, setGroup, highlight, close } = useStarPickerStore();
  const setShapeStars = useToolStore((s) => s.setShapeStars);
  const rows = useStarRows(classes);
  const groups = new Map<string, TreeGroup>();
  for (const { rank, group: label } of rows) {
    const id = String(rank);
    groups.set(id, { id, label, count: (groups.get(id)?.count ?? 0) + 1 });
  }
  const needle = query.trim().toLowerCase();
  const shown = rows.filter(
    (row) =>
      (group === null || String(row.rank) === group) &&
      (row.label.toLowerCase().includes(needle) || row.view.key.toLowerCase().includes(needle)),
  );
  const keys = shown.map((row) => row.view.key);
  const byKey = new Map(shown.map((row) => [row.view.key, row]));
  const ticked = chosenStars(stars);
  const mix = picking === "mix";
  const tick = (which: readonly string[], on: boolean) =>
    setShapeStars(withTicks(ticked, which, on));
  const row = highlighted === null ? undefined : byKey.get(highlighted);
  const choose = () => {
    if (row === undefined) return;
    if (mix) return tick([row.view.key], !ticked.includes(row.view.key));
    setShapeStars({ kind: "one", class: row.view.key });
    close();
  };
  return (
    <BrowseDialog
      label={t(mix ? "fields.star_picker.title_mix" : "fields.star_picker.title_one")}
      className="star-picker"
      onClose={close}
      searchLabel={t("fields.star_picker.search")}
      query={query}
      onQuery={setQuery}
      tree={{
        label: t("fields.star_picker.groups"),
        groups: [...groups.values()],
        total: rows.length,
        selected: group,
        onSelect: setGroup,
      }}
      keys={keys}
      rows={{
        label: t("fields.star_picker.list"),
        idPrefix: "star-row-",
        rowClassName: "star-picker-row",
        renderRow: (key) => {
          const shownRow = byKey.get(key);
          if (shownRow === undefined) return null;
          const name = (
            <>
              <span className="star-picker-icon">
                <StarRowIcon view={shownRow.view} />
              </span>
              <span>{shownRow.label}</span>
            </>
          );
          if (!mix) return name;
          return (
            // The list takes a double click as a pick, which here would tick a third time.
            <label onDoubleClick={(e) => e.stopPropagation()}>
              <input
                type="checkbox"
                tabIndex={-1}
                checked={ticked.includes(key)}
                onChange={(e) => tick([key], e.target.checked)}
              />
              {name}
            </label>
          );
        },
      }}
      highlighted={highlighted}
      onHighlight={highlight}
      onChoose={choose}
      foot={
        mix ? (
          <>
            <span className="star-picker-summary muted">
              {t("fields.star_picker.ticked", {
                n: classes.filter((c) => ticked.includes(c.key)).length,
              })}
            </span>
            <button type="button" disabled={keys.length === 0} onClick={() => tick(keys, true)}>
              {t("fields.star_picker.tick_listed")}
            </button>
            <button type="button" disabled={keys.length === 0} onClick={() => tick(keys, false)}>
              {t("fields.star_picker.untick_listed")}
            </button>
            <button type="button" className="primary" onClick={close}>
              {t("fields.star_picker.done")}
            </button>
          </>
        ) : (
          <>
            <span className="star-picker-summary muted">{row?.label}</span>
            <button type="button" className="primary" disabled={row === undefined} onClick={choose}>
              {t("fields.star_picker.use")}
            </button>
          </>
        )
      }
    />
  );
}

/**
 * Every star class a save's shape can roll, in a browse dialog: one to use for all its systems, or
 * the ones a mix ticks. The Shape tool's Stars field opens it, and leaving the tool closes it.
 */
export function StarPicker() {
  const picking = useStarPickerStore((s) => s.picking);
  const classes = useGeneratorStore((s) => s.starClasses);
  const stars = useToolStore((s) => s.pendingShape?.stars ?? s.shapeMemory.stars);
  const shaping = useToolStore((s) => s.tool === "shape");
  const rolled = useFileSessionStore((s) => shapePath(s.capabilities) === "rolled");
  const close = useStarPickerStore((s) => s.close);
  const usable = shaping && rolled;
  // The tool rail stays in reach beside the dialog, and coming back to the tool must not reopen it.
  useEffect(() => {
    if (!usable) close();
  }, [usable, close]);
  if (picking === null || classes === null || !usable) return null;
  return <Picking picking={picking} classes={classes} stars={stars} />;
}
