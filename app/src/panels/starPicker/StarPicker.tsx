import { useMemo, type ReactNode } from "react";
import type { StarClassView } from "../../generated/StarClassView";
import { pickCard } from "../../lib/addSystem";
import { isOrdinaryStarBody, starTypeRows } from "../../lib/details/starBody";
import {
  crisisVariantKeys,
  isInternalStarClass,
  starClassNameKeys,
  starClassRows,
} from "../../lib/details/starClass";
import type { Rect } from "../../lib/menuAim";
import { ready, valueOf } from "../../lib/read";
import { chosenStars, withTicks } from "../../lib/shapes/starList";
import type { NewSystems } from "../../lib/specialPicks";
import { useGameDataStore } from "../../store/gameDataStore";
import { useGeneratorStore } from "../../store/gameData/generatorStore";
import { useT } from "../../store/app/languageStore";
import { requestRegistry, useRegistry } from "../../store/gameData/registryReads";
import {
  useStarPickerStore,
  type StarOffer,
  type StarPicking,
} from "../../store/pickers/starPickerStore";
import { addRandomSystemAt } from "../../store/editor/systemAddEdits";
import { useToolStore } from "../../store/toolStore";
import { BrowseDialog } from "../browseDialog/BrowseDialog";
import type { TreeGroup } from "../browseDialog/GroupTree";
import { ReadLine } from "../ReadLine";
import { StarRowIcon } from "../StarIcon";
import { useAddSystemPreview } from "../useAddSystemPreview";
import { useNamed } from "../useNamed";
import { useNewSystemPreview } from "../useNewSystemPreview";
import { useSingleStarClasses } from "../useSingleStarClasses";
import { useStarNamedSummary } from "../useStarClassLabel";
import "./starPicker.css";

/** One star the picker lists, in the group `groupId` names whatever language `group` is in. */
interface StarRow {
  key: string;
  label: string;
  group?: string;
  groupId: string;
  /** The class whose icon it shows; a star body no class is made of has none. */
  view: StarClassView | undefined;
}

/** Star classes as rows, each multiple star named by its bodies, in groups by star count. */
function useClassRows(keys: readonly string[]): StarRow[] {
  const views = useGameDataStore((s) => s.starClasses);
  const classes = valueOf(useRegistry("rolledStarClasses"));
  const choices = useMemo(() => keys.flatMap((key) => views.get(key) ?? []), [keys, views]);
  const named = useNamed(starClassNameKeys(choices));
  // Two classes of one name are told apart by the generator, as "Class O Star (sc_o)".
  const names = new Map(classes?.map((c) => [c.key, c.label]));
  const rows = starClassRows(
    choices,
    (key) => names.get(key) ?? named(key),
    crisisVariantKeys(views.values()),
  );
  return rows.map(({ view, label, group, rank }) => ({
    key: view.key,
    label,
    group,
    groupId: String(rank),
    view,
  }));
}

/** Star bodies as rows, the ordinary stars before the exotic ones. */
function useTypeRows(keys: readonly string[]): StarRow[] {
  const singles = useSingleStarClasses();
  const named = useNamed(keys);
  return starTypeRows(keys, named).map((row) => ({
    ...row,
    groupId: isOrdinaryStarBody(row.key) ? "stars" : "exotic",
    view: singles.get(row.key),
  }));
}

const NO_KEYS: readonly string[] = [];
/** The map's scale where the opener gives none, so the dialog clears only the point. */
const NO_EXTENT = { x: 0, y: 0 };
const ROLLED: StarOffer = { kind: "rolled" };

/**
 * The rows of `offer` with every group, and those the search and the picked group leave. Classes a
 * mod keeps for its scripts, unnamed and by the hundred, show only once their group is picked.
 */
function useStarBrowse(offer: StarOffer) {
  const { query, group, highlighted } = useStarPickerStore();
  const rolledRead = useRegistry("rolledStarClasses", offer.kind === "rolled");
  const rolled = valueOf(rolledRead);
  const rolledKeys = useMemo(() => rolled?.map((c) => c.key) ?? NO_KEYS, [rolled]);
  const classKeys = offer.kind === "classes" ? offer.keys : rolledKeys;
  const every = [
    ...useClassRows(offer.kind === "types" ? NO_KEYS : classKeys),
    ...useTypeRows(offer.kind === "types" ? offer.keys : NO_KEYS),
  ];
  const groups = new Map<string, TreeGroup>();
  for (const { groupId: id, group: label = "" } of every) {
    groups.set(id, { id, label, count: (groups.get(id)?.count ?? 0) + 1 });
  }
  const needle = query.trim().toLowerCase();
  const inGroup = (row: StarRow) =>
    group === null ? !isInternal(row.view) : row.groupId === group;
  const shown = every.filter(
    (row) =>
      inGroup(row) &&
      (row.label.toLowerCase().includes(needle) || row.key.toLowerCase().includes(needle)),
  );
  const byKey = new Map(shown.map((row) => [row.key, row]));
  return {
    offer,
    groups: [...groups.values()],
    total: every.filter((row) => !isInternal(row.view)).length,
    byKey,
    /** The highlighted row, which every action is for; undefined while the list doesn't show it. */
    row: highlighted === null ? undefined : byKey.get(highlighted),
    read: offer.kind === "rolled" ? rolledRead : ready(null),
  };
}

function isInternal(view: StarClassView | undefined): boolean {
  return view !== undefined && isInternalStarClass(view);
}

function StarName({ row }: { row: StarRow }) {
  return (
    <>
      <span className="star-picker-icon">{row.view && <StarRowIcon view={row.view} />}</span>
      <span>{row.label}</span>
    </>
  );
}

/** The dialog's frame: the groups, the rows and what the caller puts beside and under them. */
function StarBrowser({
  title,
  beside,
  browse,
  renderRow,
  onChoose,
  detail,
  foot,
}: {
  title: string;
  beside?: Rect;
  browse: ReturnType<typeof useStarBrowse>;
  renderRow: (row: StarRow) => ReactNode;
  onChoose: () => void;
  detail?: ReactNode;
  foot: ReactNode;
}) {
  const t = useT();
  const { query, group, setQuery, setGroup, highlight, close } = useStarPickerStore();
  return (
    <BrowseDialog
      label={title}
      className="star-picker"
      beside={beside}
      onClose={close}
      searchLabel={t("fields.star_picker.search")}
      query={query}
      onQuery={setQuery}
      tree={{
        label: t("fields.star_picker.groups"),
        groups: browse.groups,
        total: browse.total,
        selected: group,
        onSelect: setGroup,
      }}
      keys={[...browse.byKey.keys()]}
      rows={{
        label: t("fields.star_picker.list"),
        idPrefix: "star-row-",
        rowClassName: "star-picker-row",
        renderRow: (key) => {
          const row = browse.byKey.get(key);
          return row === undefined ? null : renderRow(row);
        },
      }}
      unread={
        browse.read.kind !== "ready" && (
          <ReadLine
            read={browse.read}
            waiting={t("fields.star_picker.reading")}
            onRetry={() => requestRegistry("rolledStarClasses")}
          />
        )
      }
      highlighted={browse.row?.key ?? null}
      onHighlight={highlight}
      onChoose={onChoose}
      detail={detail}
      foot={foot}
    />
  );
}

/** What a system of the highlighted star holds, as the Add system menu's cards say it. */
function StarDetail({ row }: { row: StarRow | undefined }) {
  const picks = useGeneratorStore((s) => s.picks);
  const refreshPicks = useGeneratorStore((s) => s.refreshPicks);
  const summary = valueOf(picks)?.star_classes.find((p) => p.key === row?.key)?.summary;
  const named = useStarNamedSummary(summary);
  if (row === undefined) return <div className="browse-detail" />;
  return (
    <div className="browse-detail">
      <div className="browse-detail-head">
        <div className="browse-detail-name">{row.label}</div>
        <div className="muted mono">{row.key}</div>
      </div>
      <ReadLine read={picks} waiting="" onRetry={refreshPicks} />
      {named && (
        <div className="browse-facts">
          {pickCard(named, row.label).lines.map((line) => (
            <div key={line.label} className="browse-fact">
              <span className="k">{line.label}</span>
              <span>{line.text}</span>
            </div>
          ))}
        </div>
      )}
    </div>
  );
}

/** Picks one star: `onPick` takes its key, unless `blocked` says why it can't, and the picker closes. */
function OneStar({
  browse,
  title,
  action,
  beside,
  blocked = null,
  summary,
  onPick,
}: {
  browse: ReturnType<typeof useStarBrowse>;
  title: string;
  /** The button that picks the highlighted star. */
  action: string;
  beside?: Rect;
  blocked?: string | null;
  /** The foot's text in place of the highlighted star's name. */
  summary?: string;
  onPick: (star: string) => void;
}) {
  const close = useStarPickerStore((s) => s.close);
  const { offer, row } = browse;
  const choose = () => {
    if (row === undefined || blocked !== null) return;
    close();
    onPick(row.key);
  };
  return (
    <StarBrowser
      title={title}
      beside={beside}
      browse={browse}
      renderRow={(shown) => <StarName row={shown} />}
      onChoose={choose}
      detail={offer.kind === "rolled" ? <StarDetail row={row} /> : undefined}
      foot={
        <>
          <span className={`star-picker-summary ${blocked === null ? "muted" : "warn"}`}>
            {blocked ?? summary ?? row?.label}
          </span>
          <button
            type="button"
            className="primary"
            disabled={row === undefined || blocked !== null}
            onClick={choose}
          >
            {action}
          </button>
        </>
      }
    />
  );
}

/** Ticks the stars a shape's mix rolls among, each as it is pressed. */
function MixStars() {
  const t = useT();
  const close = useStarPickerStore((s) => s.close);
  const stars = useToolStore((s) => s.pendingShape?.stars ?? s.shapeMemory.stars);
  const setShapeStars = useToolStore((s) => s.setShapeStars);
  const rolled = valueOf(useRegistry("rolledStarClasses"));
  const browse = useStarBrowse(ROLLED);
  const listed = [...browse.byKey.keys()];
  const ticked = chosenStars(stars);
  const tick = (which: readonly string[], on: boolean) =>
    setShapeStars(withTicks(ticked, which, on));
  return (
    <StarBrowser
      title={t("fields.star_picker.title_mix")}
      browse={browse}
      renderRow={(row) => (
        // The list takes a double click as a pick, which here would tick a third time.
        <label onDoubleClick={(e) => e.stopPropagation()}>
          <input
            type="checkbox"
            tabIndex={-1}
            checked={ticked.includes(row.key)}
            onChange={(e) => tick([row.key], e.target.checked)}
          />
          <StarName row={row} />
        </label>
      )}
      onChoose={() => {
        const { row } = browse;
        if (row !== undefined) tick([row.key], !ticked.includes(row.key));
      }}
      foot={
        <>
          <span className="star-picker-summary muted">
            {t("fields.star_picker.ticked", {
              n: rolled?.filter((c) => ticked.includes(c.key)).length ?? 0,
            })}
          </span>
          <button type="button" disabled={listed.length === 0} onClick={() => tick(listed, true)}>
            {t("fields.star_picker.tick_listed")}
          </button>
          <button type="button" disabled={listed.length === 0} onClick={() => tick(listed, false)}>
            {t("fields.star_picker.untick_listed")}
          </button>
          <button type="button" className="primary" onClick={close}>
            {t("fields.star_picker.done")}
          </button>
        </>
      }
    />
  );
}

/** Picks the star of a new system beside the right-clicked point, which the map shows in that star's colour. */
function AddedStar({ picking }: { picking: Extract<StarPicking, { kind: "add" }> }) {
  const t = useT();
  const { at, anchor, perUnit = NO_EXTENT } = picking;
  const { x, y } = at;
  const browse = useStarBrowse(ROLLED);
  const star = browse.row?.key ?? null;
  const refused = useAddSystemPreview(x, y)?.reason ?? null;
  const added = useMemo(
    (): NewSystems => ({ places: [{ x, y, star_class: star, refused }], lanes: [] }),
    [x, y, star, refused],
  );
  const { area } = useNewSystemPreview(added, false, at, anchor, perUnit);
  return (
    <OneStar
      browse={browse}
      title={t("fields.star_picker.title_add")}
      action={t("fields.star_picker.place")}
      beside={area}
      blocked={refused}
      summary={t("fields.special_picker.new_system_at", {
        spot: `${x.toFixed(2)}, ${y.toFixed(2)}`,
      })}
      onPick={(picked) => void addRandomSystemAt(x, y, picked)}
    />
  );
}

/** Picks one star of those `picking` offers, for the field or menu that opened the picker. */
function PickedStar({ picking }: { picking: Extract<StarPicking, { kind: "one" }> }) {
  const t = useT();
  return (
    <OneStar
      browse={useStarBrowse(picking.offer)}
      title={t("fields.star_picker.title_one")}
      action={t("fields.star_picker.use")}
      onPick={picking.onPick}
    />
  );
}

/** The star picker, over the map: what More stars… opens, wherever the app offers a star. */
export function StarPicker() {
  const picking = useStarPickerStore((s) => s.picking);
  switch (picking?.kind) {
    case undefined:
      return null;
    case "mix":
      return <MixStars />;
    case "add":
      return <AddedStar picking={picking} />;
    case "one":
      return <PickedStar picking={picking} />;
  }
}
