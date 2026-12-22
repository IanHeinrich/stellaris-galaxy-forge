import { EditButton } from "../EditControls";
import { useMemo } from "react";
import { pickCard, specialMarks, type AddRefusal, type LayoutAdd } from "../../lib/addSystem";
import type { Pt } from "../../lib/geometry/pt";
import {
  clusterRefusal,
  memberName,
  rolledSystems,
  specialKey,
  specialLabel,
  specialSends,
  type ClusterRollState,
  type NewSystems,
  type SpecialEntry,
} from "../../lib/specialPicks";
import { specialStars, systemReach } from "../../lib/multiStar";
import { useGameDataStore } from "../../store/gameDataStore";
import { useGeneratorStore } from "../../store/generatorStore";
import { useT } from "../../store/languageStore";
import { useCanEdit } from "../../store/fileSessionStore";
import {
  useHighlightedSpecial,
  useSpecialPickerStore,
  useSpecialTree,
  useVisibleSpecials,
} from "../../store/specialPickerStore";
import { BrowseDialog } from "../browseDialog/BrowseDialog";
import { LockGlyph } from "../Glyph";
import { useAddSystemPreview } from "../useAddSystemPreview";
import { useNewSystemPreview } from "../useNewSystemPreview";
import { StarDiagram } from "../StarDiagram";
import { isTurnedOff } from "../useKnownProblem";
import { useNamed } from "../useNamed";
import { useStarNamedSummary } from "../useStarClassLabel";
import "./specialPicker.css";
import { listed } from "../../lib/text";

const DIAGRAM_PX = 160;
const DIAGRAM_STAR_PX = 32;

/** A layout of several stars drawn stars only, each with the art of its class's star in that place. */
function SpecialStars({ entry }: { entry: SpecialEntry }) {
  const starClasses = useGameDataStore((s) => s.starClasses);
  const diagram = entry.kind === "layout" ? entry.pick.diagram : undefined;
  const first = entry.pick.summary.star_classes[0]?.key;
  const stars =
    diagram === undefined || diagram.stars.length < 2
      ? []
      : specialStars(
          first === undefined ? undefined : starClasses.get(first),
          diagram.stars.length,
        );
  const named = useNamed(stars);
  const reach = useGeneratorStore((s) => systemReach(s.arrangements));
  if (diagram === undefined || stars.length === 0) return null;
  return (
    <div className="sp-diagram">
      <StarDiagram
        diagram={diagram}
        stars={stars}
        size={DIAGRAM_PX}
        starSize={DIAGRAM_STAR_PX}
        labels={stars.map(named)}
        reach={reach}
      />
    </div>
  );
}

/** One row: its name, a cluster's count of systems, its marks and its pin. */
function Row({ entry, how }: { entry: SpecialEntry; how: LayoutAdd["kind"] }) {
  const t = useT();
  const pinned = useSpecialPickerStore((s) => s.pinned);
  const togglePin = useSpecialPickerStore((s) => s.togglePin);
  const key = specialKey(entry);
  const label = specialLabel(entry);
  const owner = entry.kind === "layout" ? entry.pick.layout : entry.pick.cluster;
  const marks = specialMarks(owner, entry.pick.summary.max_instances, how);
  const dlc = owner.dlc?.name ?? "";
  const pin = pinned.includes(key);
  return (
    <>
      <span className="sp-label">{label}</span>
      <span className="sp-marks">
        {entry.kind === "cluster" && (
          <span className="sp-count">
            {t("counts.system", { n: entry.pick.cluster.layouts.length })}
          </span>
        )}
        {marks.inGalaxy && (
          <span
            className="warn"
            role="img"
            aria-label={t("fields.special_picker.in_galaxy")}
            title={t("fields.special_picker.in_galaxy")}
          >
            ⚠
          </span>
        )}
        {marks.dlc === "tag" && (
          <span className="sp-dlc" title={dlc}>
            DLC
          </span>
        )}
        {marks.dlc === "lock" && (
          <LockGlyph
            className="sp-lock"
            width={9}
            height={11}
            title={t("fields.special_picker.needs_dlc", { dlc })}
          />
        )}
      </span>
      <button
        type="button"
        tabIndex={-1}
        className={`link sp-pin${pin ? " on" : ""}`}
        aria-label={t(
          pin ? "fields.special_picker.unpin_named" : "fields.special_picker.pin_named",
          {
            name: label,
          },
        )}
        title={t(pin ? "fields.special_picker.unpin_titled" : "fields.special_picker.pin_titled")}
        onMouseDown={(e) => e.stopPropagation()}
        onClick={() => togglePin(key)}
      >
        {pin ? "★" : "☆"}
      </button>
    </>
  );
}

/** Why a cluster's systems can't go where they were rolled, each by name, or why they weren't rolled. */
function ClusterRefusals({ roll }: { roll: ClusterRollState | null }) {
  const t = useT();
  if (roll === null || roll.kind === "rolling") return null;
  if (roll.kind === "failed") return <div className="sp-note warn">{roll.reason}</div>;
  const refused = roll.roll.members.flatMap(({ name, refused: reason }) =>
    reason === null ? [] : [{ name, reason }],
  );
  return (
    <>
      {refused.map((member, i) => (
        <div key={i} className="sp-note warn">
          {t("fields.special_picker.refused", member)}
        </div>
      ))}
      {refused.length > 0 && (
        <div className="sp-note muted">{t("fields.special_picker.shuffle_or_move")}</div>
      )}
    </>
  );
}

/**
 * What the highlighted row holds, what it comes with and without, and the option for that; for a
 * cluster, its systems as rolled.
 */
function Detail({
  entry,
  refusal,
  roll,
  how,
}: {
  entry: SpecialEntry | null;
  refusal: AddRefusal | null;
  roll: ClusterRollState | null;
  how: LayoutAdd["kind"];
}) {
  const t = useT();
  const extras = useSpecialPickerStore((s) => s.extras);
  const setExtras = useSpecialPickerStore((s) => s.setExtras);
  const join = useSpecialPickerStore((s) => s.join);
  const setJoin = useSpecialPickerStore((s) => s.setJoin);
  const summary = useStarNamedSummary(entry?.pick.summary);
  if (entry === null || summary === undefined) {
    return (
      <div className="browse-detail">
        <div className="muted">{t("fields.special_picker.nothing_highlighted")}</div>
      </div>
    );
  }
  const cluster = entry.kind === "cluster" ? entry.pick.cluster : null;
  const label = specialLabel(entry);
  const card = pickCard(
    summary,
    cluster ? { storyKept: cluster.story_kept } : label,
    how === "built" ? { kind: "built", extras } : { kind: "script" },
  );
  return (
    <div className="browse-detail">
      <div className="browse-detail-head">
        <div className="browse-detail-name">{label}</div>
        <div className="muted mono">
          {entry.kind === "cluster"
            ? entry.pick.cluster.layouts.join(" + ")
            : entry.pick.layout.key}
        </div>
      </div>
      <SpecialStars entry={entry} />
      <div className="browse-facts">
        {card.lines.map((line) => (
          <div key={line.label} className="browse-fact">
            <span className="k">{line.label}</span>
            <span>{line.text}</span>
          </div>
        ))}
        {roll?.kind === "rolled" && (
          <div className="browse-fact">
            <span className="k">{t("fields.special_picker.systems")}</span>
            <span>
              {listed(
                roll.roll.members.map((m) => memberName(m, how)),
                "comma",
              )}
            </span>
          </div>
        )}
      </div>
      {card.unique && (
        <div className={card.unique.warn ? "sp-note warn" : "sp-note muted"}>
          {card.unique.text}
        </div>
      )}
      {card.clusterSystems && <div className="sp-note muted">{card.clusterSystems}</div>}
      {card.storyKept && <div className="sp-note warn">{card.storyKept}</div>}
      {card.missingDlc && <div className="sp-note muted">{card.missingDlc}</div>}
      {cluster ? (
        <ClusterRefusals roll={roll} />
      ) : (
        refusal && <div className="sp-note warn">{refusal.reason}</div>
      )}
      <label className="sp-extras">
        <input type="checkbox" checked={join} onChange={(e) => setJoin(e.currentTarget.checked)} />
        {t("fields.special_picker.join")}
      </label>
      {how === "built" && (summary.comes_with ?? []).length > 0 && (
        <label className="sp-extras">
          <input
            type="checkbox"
            checked={extras}
            onChange={(e) => setExtras(e.currentTarget.checked)}
          />
          {t("fields.special_picker.extras")}
        </label>
      )}
    </div>
  );
}

/** What the highlighted row would add at `at`: a cluster as rolled, or one system. */
function useSpecialAdded(
  entry: SpecialEntry | null,
  roll: ClusterRollState | null,
  at: Pt,
  refused: string | null,
): NewSystems | null {
  const { x, y } = at;
  return useMemo((): NewSystems | null => {
    if (entry === null) return null;
    if (entry.kind === "cluster") return roll?.kind === "rolled" ? rolledSystems(roll.roll) : null;
    return { places: [{ x, y, star_class: null, refused }], lanes: [] };
  }, [entry, roll, x, y, refused]);
}

function Browsing({ at, anchor, perUnit }: { at: Pt; anchor: Pt; perUnit: Pt }) {
  const t = useT();
  const close = useSpecialPickerStore((s) => s.close);
  const query = useSpecialPickerStore((s) => s.query);
  const setQuery = useSpecialPickerStore((s) => s.setQuery);
  const group = useSpecialPickerStore((s) => s.group);
  const setGroup = useSpecialPickerStore((s) => s.setGroup);
  const highlighted = useSpecialPickerStore((s) => s.highlighted);
  const highlight = useSpecialPickerStore((s) => s.highlight);
  const pinnedKeys = useSpecialPickerStore((s) => s.pinned);
  const togglePin = useSpecialPickerStore((s) => s.togglePin);
  const place = useSpecialPickerStore((s) => s.place);
  const shuffle = useSpecialPickerStore((s) => s.shuffle);
  const roll = useSpecialPickerStore((s) => s.roll);
  const read = useSpecialPickerStore((s) => s.entries !== null);
  const how: LayoutAdd["kind"] = useCanEdit("create_systems") ? "script" : "built";
  const refusal = useAddSystemPreview(at.x, at.y);

  const tree = useSpecialTree();
  const groups = useMemo(
    () => tree.map((g) => ({ id: g.id, label: g.label, count: g.entries.length })),
    [tree],
  );
  const total = useMemo(() => new Set(tree.flatMap((g) => g.entries.map(specialKey))).size, [tree]);
  const visible = useVisibleSpecials(tree);
  const byKey = useMemo(() => new Map(visible.map((p) => [specialKey(p), p])), [visible]);
  const keys = useMemo(() => visible.map(specialKey), [visible]);
  const entry = useHighlightedSpecial(visible);
  const cluster = entry?.kind === "cluster" ? entry.pick.cluster : null;
  const join = useSpecialPickerStore((s) => s.join);
  const added = useSpecialAdded(entry, roll, at, refusal?.reason ?? null);
  const { preview, area } = useNewSystemPreview(added, join, at, anchor, perUnit);
  const pinnedNow = highlighted !== null && pinnedKeys.includes(highlighted);
  const blocked = cluster ? clusterRefusal(roll) : (refusal?.reason ?? null);
  const canPlace = entry !== null && blocked === null;
  const spot = `${at.x.toFixed(2)}, ${at.y.toFixed(2)}`;
  const extras = useSpecialPickerStore((s) => s.extras);
  const types = useGameDataStore((s) => s.megastructureTypes);
  const joined = preview !== null && preview.pairs.length > 0;
  const sends = entry && specialSends(entry, how, { joined, extras, types });
  const choose = () => {
    if (canPlace && !isTurnedOff(sends)) void place();
  };

  return (
    <BrowseDialog
      label={t("fields.special_picker.dialog_label")}
      className="sp"
      beside={area}
      onClose={close}
      searchLabel={t("fields.special_picker.search")}
      query={query}
      onQuery={setQuery}
      tree={{
        label: t("fields.special_picker.groups"),
        groups,
        total,
        selected: group,
        onSelect: setGroup,
      }}
      keys={keys}
      rows={{
        label: t("fields.special_picker.list"),
        idPrefix: "sp-row-",
        rowClassName: "sp-row",
        renderRow: (key) => {
          const row = byKey.get(key);
          return row === undefined ? null : <Row entry={row} how={how} />;
        },
      }}
      waiting={read ? undefined : t("fields.special_picker.reading")}
      highlighted={highlighted}
      onHighlight={highlight}
      onChoose={choose}
      onPin={togglePin}
      detail={<Detail entry={entry} refusal={refusal} roll={roll} how={how} />}
      foot={
        <>
          <span className="sp-summary">
            {entry === null
              ? ""
              : cluster
                ? t("fields.special_picker.new_systems_around", {
                    n: cluster.layouts.length,
                    spot,
                  })
                : t("fields.special_picker.new_system_at", { spot })}
          </span>
          <span className="muted sp-hints">{t("fields.special_picker.hints")}</span>
          <button
            type="button"
            className={`sp-pin-button${pinnedNow ? " on" : ""}`}
            disabled={highlighted === null}
            title="Ctrl+D"
            onClick={() => {
              if (highlighted !== null) togglePin(highlighted);
            }}
          >
            {t(
              pinnedNow ? "fields.special_picker.unpin_button" : "fields.special_picker.pin_button",
            )}
          </button>
          {cluster && (
            <button type="button" className="sp-shuffle" onClick={shuffle}>
              {t("fields.special_picker.shuffle")}
            </button>
          )}
          <EditButton
            sends={sends}
            className="sp-place primary"
            disabled={!canPlace}
            title={blocked ?? undefined}
            onClick={choose}
          >
            {t("fields.special_picker.place")}
          </EditButton>
        </>
      }
    />
  );
}

/**
 * The Special picker: the game's special systems in a browse dialog beside the right-clicked
 * point of a save, the highlighted one placed there.
 */
export function SpecialPicker() {
  const open = useSpecialPickerStore((s) => s.open);
  const at = useSpecialPickerStore((s) => s.at);
  const anchor = useSpecialPickerStore((s) => s.anchor);
  const perUnit = useSpecialPickerStore((s) => s.perUnit);
  return open && at !== null && anchor !== null ? (
    <Browsing at={at} anchor={anchor} perUnit={perUnit} />
  ) : null;
}
