import { useMemo, type CSSProperties, type ReactNode } from "react";
import type { StarClassView } from "../../generated/StarClassView";
import { pickCard } from "../../lib/addSystem";
import { isOrdinaryStarBody, starTypeRows } from "../../lib/details/starBody";
import { crisisVariantKeys, isInternalStarClass, starClassRows } from "../../lib/details/starClass";
import { ready, valueOf } from "../../lib/read";
import { chosenStars, withTicks } from "../../lib/shapes/starList";
import type { MessageKey } from "../../lib/i18n";
import { starGlyph } from "../../lib/visual/starGlyphs";
import { StillCanvas } from "../../map/still/StillCanvas";
import { closeUp, HOLE_WIDTH, starAlone, starPicture } from "../../map/system/picture/starAlone";
import { useCanEdit } from "../../store/fileSessionStore";
import { useGalaxyStore } from "../../store/galaxyStore";
import { bodyScalesOf, useGameDataStore } from "../../store/gameDataStore";
import { useGeneratorStore } from "../../store/gameData/generatorStore";
import { useT } from "../../store/app/languageStore";
import { requestRegistry, useRegistry } from "../../store/gameData/registryReads";
import {
  useStarPickerStore,
  type StarOffer,
  type StarPicking,
} from "../../store/pickers/starPickerStore";
import { useStarBuilderStore } from "../../store/pickers/starBuilderStore";
import { useToolStore } from "../../store/toolStore";
import { BrowseDialog } from "../browseDialog/BrowseDialog";
import type { TreeGroup } from "../browseDialog/GroupTree";
import { WindowFoot } from "../browseDialog/WindowFoot";
import { ReadLine } from "../ReadLine";
import { BrowseFact } from "../specialPicker/PickNotes";
import { StarRowIcon } from "../StarIcon";
import { useNamed } from "../useNamed";
import { useShortStarNames } from "./useShortStarNames";
import { useSingleStarClasses } from "../useSingleStarClasses";
import { useFirstMakeable } from "../useTextureUrl";
import { useStarNamedSummary } from "../useStarClassLabel";
import { useStarNames } from "./useStarNames";
import "./starPicker.css";

/** One star the picker lists, in the group `groupId` names whatever language `group` is in. */
interface StarRow {
  key: string;
  label: string;
  /** Its whole name, where `label` is shorter. */
  full?: string;
  group?: string;
  groupId: string;
  /** The class whose icon it shows; a star body no class is made of has none. */
  view: StarClassView | undefined;
}

/** Star classes as rows, each multiple star named by its bodies, in groups by star count. */
function useClassRows(keys: readonly string[]): StarRow[] {
  const views = useGameDataStore((s) => s.starClasses);
  const choices = useMemo(() => keys.flatMap((key) => views.get(key) ?? []), [keys, views]);
  const rows = starClassRows(choices, useStarNames(choices), crisisVariantKeys(views.values()));
  return rows.map(({ view, label, group, rank }) => ({
    key: view.key,
    label,
    group,
    groupId: String(rank),
    view,
  }));
}

/** Star bodies as rows by the short names the star slots have, the ordinary stars before the exotic ones. */
function useTypeRows(keys: readonly string[]): StarRow[] {
  const singles = useSingleStarClasses();
  const named = useNamed(keys);
  return starTypeRows(keys, useShortStarNames(keys, named)).map((row) => ({
    ...row,
    full: named(row.key),
    groupId: isOrdinaryStarBody(row.key) ? "stars" : "exotic",
    view: singles.get(row.key),
  }));
}

const NO_KEYS: readonly string[] = [];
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
  const classKeys = offer.kind === "rolled" ? rolledKeys : offer.keys;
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
      [row.label, row.key, row.full ?? ""].some((text) => text.toLowerCase().includes(needle)),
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

/** The icon of the class `view`, or a plain star for one with no picture or no class. */
function RowIcon({ view }: { view: StarClassView | undefined }) {
  const made = useFirstMakeable(view === undefined ? NO_KEYS : [view.texture_key]) === 0;
  return view !== undefined && made ? (
    <StarRowIcon view={view} />
  ) : (
    <span className="muted">★</span>
  );
}

function StarName({ row }: { row: StarRow }) {
  return (
    <>
      <span className="star-picker-icon">
        <RowIcon view={row.view} />
      </span>
      <span>{row.label}</span>
    </>
  );
}

/** The dialog's frame: the groups, the rows and what the caller puts beside and under them. */
function StarBrowser({
  title,
  browse,
  renderRow,
  onChoose,
  detail,
  foot,
}: {
  title: string;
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
      title={title}
      className="star-picker"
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

/** How many systems of the open save have a body of each class; null for a scenario. */
function useStarCounts(): ReadonlyMap<string, number> | null {
  const save = useCanEdit("added_systems");
  const systems = useGalaxyStore((s) => s.systems);
  return useMemo(() => {
    if (!save) return null;
    const counts = new Map<string, number>();
    for (const { bodies = [] } of systems.values()) {
      for (const cls of new Set(bodies.map((body) => body.class))) {
        counts.set(cls, (counts.get(cls) ?? 0) + 1);
      }
    }
    return counts;
  }, [save, systems]);
}

/** A star body's name, and how many systems of the save have it. */
function TypeName({ row, count }: { row: StarRow; count: number }) {
  const t = useT();
  return (
    <>
      <StarName row={row} />
      {count > 0 && (
        <span className="star-picker-count muted">{t("counts.system", { n: count })}</span>
      )}
    </>
  );
}

/** The highlighted star large, as the system view shows it, how many the save has and what the game says of it. */
function TypeDetail({ row, count }: { row: StarRow | undefined; count: number | null }) {
  const t = useT();
  const planetClasses = useGameDataStore((s) => s.planetClasses);
  const starClasses = useGameDataStore((s) => s.starClasses);
  const summary = useGameDataStore((s) => s.summary);
  const picks = valueOf(useGeneratorStore((s) => s.picks));
  const planetClass = row?.key;
  const starClass = row?.view?.key;
  const star = useMemo(
    () =>
      planetClass === undefined
        ? null
        : {
            planetClass,
            starClass: starClass ?? planetClass,
            view: planetClasses.get(planetClass),
          },
    [planetClass, starClass, planetClasses],
  );
  const system = useMemo(() => star && starAlone(star, bodyScalesOf({ summary })), [star, summary]);
  if (row === undefined || star === null) return <div className="browse-detail" />;
  const blackHole = starGlyph(star.starClass, starClasses).ring;
  const description = picks?.star_classes.find((p) => p.key === starClass)?.summary
    .star_description;
  return (
    <div className="browse-detail">
      <div
        className="star-picker-picture"
        style={{ "--closer": closeUp(star), "--hole": HOLE_WIDTH } as CSSProperties}
      >
        {blackHole && <span className="star-picker-hole" />}
        <div className="star-picker-light">
          <StillCanvas
            subject={system}
            mount={starPicture}
            className="star-picker-still"
            label={t("fields.add_system.picture", { name: row.label })}
          />
        </div>
      </div>
      <div className="browse-detail-head">
        <div className="browse-detail-name">{row.label}</div>
        <div className="muted mono">{row.key}</div>
      </div>
      {count !== null && (
        <div className="browse-facts">
          <BrowseFact label={t("fields.star_picker.systems")}>
            {t("counts.system", { n: count })}
          </BrowseFact>
        </div>
      )}
      {description && <p className="star-picker-description">{description}</p>}
    </div>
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
            <BrowseFact key={line.label} label={line.label}>
              {line.text}
            </BrowseFact>
          ))}
        </div>
      )}
    </div>
  );
}

/** What the window is called, and its button, by what it offers. */
const ONE_WORDS: Readonly<Record<StarOffer["kind"], { title: MessageKey; use: MessageKey }>> = {
  types: { title: "fields.star_picker.title_one", use: "fields.star_picker.use" },
  rolled: { title: "fields.star_picker.title_class", use: "fields.star_picker.use_class" },
  classes: { title: "fields.star_picker.title_class", use: "fields.star_picker.use_class" },
  sets: { title: "fields.star_picker.title_set", use: "fields.star_picker.use_set" },
};

/** Picks one star of those `picking` offers: `onPick` takes its key, and the picker closes. */
function PickedStar({ picking }: { picking: Extract<StarPicking, { kind: "one" }> }) {
  const t = useT();
  const { offer, onPick, use } = picking;
  const close = useStarPickerStore((s) => s.close);
  // It closes on the builder it was opened from, whose choices are still there.
  const inBuilder = useStarBuilderStore((s) => s.point !== null);
  const browse = useStarBrowse(offer);
  const counts = useStarCounts();
  const { row } = browse;
  const countOf = ({ key }: StarRow) => counts?.get(key) ?? 0;
  const choose = () => {
    if (row === undefined) return;
    close();
    onPick(row.key);
  };
  const details: Record<StarOffer["kind"], ReactNode> = {
    rolled: <StarDetail row={row} />,
    classes: undefined,
    sets: undefined,
    types: <TypeDetail row={row} count={counts && row ? countOf(row) : null} />,
  };
  return (
    <StarBrowser
      title={t(ONE_WORDS[offer.kind].title)}
      browse={browse}
      renderRow={(shown) =>
        offer.kind === "types" ? (
          <TypeName row={shown} count={countOf(shown)} />
        ) : (
          <StarName row={shown} />
        )
      }
      onChoose={choose}
      detail={details[offer.kind]}
      foot={
        <WindowFoot
          note={use === undefined ? row?.label : t("fields.star_picker.for", { name: use })}
          cancel={inBuilder ? t("fields.star_picker.back") : undefined}
          action={t(ONE_WORDS[offer.kind].use)}
          disabled={row === undefined}
          onCancel={close}
          onAct={choose}
        />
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

/** "Choose a star", over the map: what More stars… opens, wherever the app offers a star. */
export function StarPicker() {
  const picking = useStarPickerStore((s) => s.picking);
  switch (picking?.kind) {
    case undefined:
      return null;
    case "mix":
      return <MixStars />;
    case "one":
      return <PickedStar picking={picking} />;
  }
}
