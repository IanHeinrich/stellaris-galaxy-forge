import { useMemo } from "react";
import type { LayoutAdd } from "../../lib/addSystem";
import { allEntries, entryKey, SAVED_GROUP, visibleEntries } from "../../lib/addSystemRows";
import type { Pt } from "../../lib/geometry/pt";
import { clusterRefusal } from "../../lib/specialPicks";
import { useT } from "../../store/app/languageStore";
import { useCanEdit } from "../../store/fileSessionStore";
import { useAddSystemStore } from "../../store/pickers/addSystemStore";
import { importSystems } from "../../store/pickers/savedSystemActions";
import { useSavedSystemsStore } from "../../store/pickers/savedSystemsStore";
import { useStarBuilderStore } from "../../store/pickers/starBuilderStore";
import { BrowseDialog } from "../browseDialog/BrowseDialog";
import { ReadLine } from "../ReadLine";
import { SavedProblems, UnreadSystems } from "../savedSystems/SavedProblems";
import { PinButton } from "../specialPicker/Pin";
import { useAddSystemPreview } from "../useAddSystemPreview";
import { AddDetail } from "./AddDetail";
import { AddRow } from "./AddRow";
import { useAddGroups } from "./useAddEntries";
import "../panels.css";
import "./addSystem.css";

function Browsing({ at }: { at: Pt }) {
  const t = useT();
  const close = useAddSystemStore((s) => s.close);
  const query = useAddSystemStore((s) => s.query);
  const setQuery = useAddSystemStore((s) => s.setQuery);
  const group = useAddSystemStore((s) => s.group);
  const setGroup = useAddSystemStore((s) => s.setGroup);
  const highlighted = useAddSystemStore((s) => s.highlighted);
  const highlight = useAddSystemStore((s) => s.highlight);
  const pinnedKeys = useAddSystemStore((s) => s.pinned);
  const togglePin = useAddSystemStore((s) => s.togglePin);
  const place = useAddSystemStore((s) => s.place);
  const shuffle = useAddSystemStore((s) => s.shuffle);
  const roll = useAddSystemStore((s) => s.roll);
  const failed = useAddSystemStore((s) => s.failed);
  const openBuilder = useStarBuilderStore((s) => s.openAt);
  const how: LayoutAdd["kind"] = useCanEdit("create_systems") ? "script" : "built";
  const refusal = useAddSystemPreview(at.x, at.y);

  const problems = useSavedSystemsStore((s) => s.problems.length > 0);

  const { groups, read, retry, saved, retrySaved } = useAddGroups();
  const open = groups.find((g) => g.id === group);
  const mine = open?.id === SAVED_GROUP;
  const tree = useMemo(
    () => groups.map(({ entries, ...shown }) => ({ ...shown, count: entries.length })),
    [groups],
  );
  const total = useMemo(() => allEntries(groups).length, [groups]);
  const visible = useMemo(() => visibleEntries(groups, group, query), [groups, group, query]);
  const byKey = useMemo(() => new Map(visible.map((e) => [entryKey(e), e])), [visible]);
  const keys = useMemo(() => [...byKey.keys()], [byKey]);
  const entry =
    read.kind !== "ready" || highlighted === null ? null : (byKey.get(highlighted) ?? null);
  const lit = entry === null ? null : highlighted;
  const pinned = lit !== null && pinnedKeys.includes(lit);
  const cluster = entry?.kind === "cluster" ? entry.pick.cluster : null;
  // A cluster's own systems say why their places are refused.
  const refused = (cluster ? null : refusal?.reason) ?? failed;
  const blocked = refused ?? (roll && clusterRefusal(roll));
  const canPlace = entry !== null && blocked === null;
  // A scenario's system is one statement, which the game rolls: another seed changes nothing in it.
  const varies =
    how === "script" ? cluster !== null : entry?.kind !== "layout" || entry.pick.varies;
  // What is saved holds nothing random.
  const shuffles = entry !== null && entry.kind !== "saved" && (varies || failed !== null);
  const spot = `${at.x.toFixed(2)}, ${at.y.toFixed(2)}`;
  const choose = (repeat = false) => {
    if (canPlace && !repeat) void place();
  };

  return (
    <BrowseDialog
      title={t("fields.add_system.title")}
      className="as"
      onClose={close}
      searchLabel={t("fields.add_system.search")}
      query={query}
      onQuery={setQuery}
      hint={how === "built" && problems ? <SavedProblems /> : undefined}
      tree={{
        label: t("fields.add_system.groups"),
        groups: tree,
        total,
        selected: group,
        onSelect: setGroup,
        under:
          how === "built" ? (
            <>
              {mine && (
                <button type="button" className="as-build" onClick={() => void importSystems()}>
                  {t("fields.saved_system.import")}
                </button>
              )}
              <button
                type="button"
                className="as-build"
                onClick={() => {
                  close();
                  openBuilder(at);
                }}
              >
                {t("overlays.menu.build_stars")}
              </button>
            </>
          ) : undefined,
      }}
      keys={keys}
      rows={{
        label: t("fields.add_system.list"),
        idPrefix: "as-row-",
        rowClassName: "as-row",
        none:
          mine && open.entries.length === 0
            ? t("fields.saved_system.none")
            : t("fields.add_system.nothing_found"),
        after: mine && <UnreadSystems />,
        renderRow: (key) => {
          const row = byKey.get(key);
          return row === undefined ? null : <AddRow entry={row} how={how} />;
        },
      }}
      unread={
        read.kind !== "ready" ? (
          <ReadLine read={read} waiting={t("fields.add_system.reading")} onRetry={retry} />
        ) : (
          mine &&
          saved.kind !== "ready" && (
            <ReadLine read={saved} waiting={t("fields.add_system.reading")} onRetry={retrySaved} />
          )
        )
      }
      highlighted={lit}
      onHighlight={highlight}
      onChoose={(_keepOpen, repeat) => choose(repeat)}
      onPin={togglePin}
      detail={<AddDetail entry={entry} at={at} how={how} keys={keys} refused={refused} />}
      foot={
        <>
          <span className="muted browse-note">
            {entry === null
              ? ""
              : cluster
                ? t("fields.special_picker.new_systems_around", {
                    n: cluster.layouts.length,
                    spot,
                  })
                : t("fields.special_picker.new_system_at", { spot })}
          </span>
          {shuffles && (
            <button type="button" onClick={shuffle}>
              {t("fields.special_picker.shuffle")}
            </button>
          )}
          <PinButton pinned={pinned} onToggle={lit === null ? null : () => togglePin(lit)} />
          <button
            type="button"
            className="primary"
            disabled={!canPlace}
            title={blocked ?? undefined}
            onClick={() => choose()}
          >
            {t("fields.special_picker.place")}
          </button>
        </>
      }
    />
  );
}

/**
 * The "Add a system" window: every star and special system a new system can be, the highlighted one
 * shown as it would be placed at the right-clicked point.
 */
export function AddSystemWindow() {
  const point = useAddSystemStore((s) => s.point);
  return point === null ? null : <Browsing at={point} />;
}
