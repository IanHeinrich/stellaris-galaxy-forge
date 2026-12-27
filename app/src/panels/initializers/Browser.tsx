import { useMemo, useState } from "react";
import {
  browserKey,
  browserPlacing,
  currentKeys,
  offersShuffle,
} from "../../lib/initializer/initializerBrowser";
import { initializerCounts } from "../../lib/initializer/initializerLabels";
import { initializerNameKeys } from "../../lib/initializer/initializerRows";
import { findsName } from "../../lib/initializer/initializerSearch";
import { bothRead, valueOf } from "../../lib/read";
import { clusterRefusal } from "../../lib/specialPicks";
import { useSystemNames } from "../../store/browserRows";
import { useGalaxyStore } from "../../store/galaxyStore";
import { useT } from "../../store/app/languageStore";
import {
  RANDOM_KEY,
  useBrowserEntries,
  useBrowserGroups,
  useInitializerBrowserStore,
  useVisibleEntries,
} from "../../store/pickers/initializerBrowserStore";
import { requestRegistry, useRegistry } from "../../store/gameData/registryReads";
import { useSpecialEntries } from "../addSystem/useAddEntries";
import { BrowseDialog } from "../browseDialog/BrowseDialog";
import { shownHighlight } from "../browseDialog/highlight";
import { HelpLink } from "../HelpLink";
import { ReadLine } from "../ReadLine";
import { PinButton } from "../specialPicker/Pin";
import { useNamed } from "../useNamed";
import "../addSystem/addSystem.css";
import "./browser.css";
import { Detail } from "./Detail";
import { Row } from "./Row";

/**
 * Asks, as the window opens, for the names of all the rows: the search reads them, and a row that
 * asked for its own as an arrow is held would have the map and the list drawn again for each.
 */
function useRowNames() {
  const list = valueOf(useRegistry("initializers"));
  const keys = useMemo(() => [...new Set(list?.flatMap(initializerNameKeys))], [list]);
  useNamed(keys);
}

function Browsing() {
  const t = useT();
  const close = useInitializerBrowserStore((s) => s.close);
  const query = useInitializerBrowserStore((s) => s.query);
  const setQuery = useInitializerBrowserStore((s) => s.setQuery);
  const group = useInitializerBrowserStore((s) => s.group);
  const setGroup = useInitializerBrowserStore((s) => s.setGroup);
  const highlighted = useInitializerBrowserStore((s) => s.highlighted);
  const highlight = useInitializerBrowserStore((s) => s.highlight);
  const togglePin = useInitializerBrowserStore((s) => s.togglePin);
  const assign = useInitializerBrowserStore((s) => s.assign);
  const shuffle = useInitializerBrowserStore((s) => s.shuffle);
  const targets = useInitializerBrowserStore((s) => s.targets);
  const mode = useInitializerBrowserStore((s) => s.mode);
  const pending = useInitializerBrowserStore((s) => s.pending);
  const defaultKey = useInitializerBrowserStore((s) => s.defaultKey);
  const setDefault = useInitializerBrowserStore((s) => s.setDefault);
  const pinnedKeys = useInitializerBrowserStore((s) => s.pinned);
  const readSpecial = useInitializerBrowserStore((s) => s.readSpecial);
  const specialRead = useInitializerBrowserStore((s) => s.special);
  const roll = useInitializerBrowserStore((s) => s.roll);
  const failed = useInitializerBrowserStore((s) => s.failed);
  /** The row a search or a group lit, which the player hasn't picked. */
  const [offered, setOffered] = useState<string | null>(null);

  const initializers = useRegistry("initializers");
  const read = bothRead(initializers, specialRead);
  const retry = () => {
    if (initializers.kind === "failed") requestRegistry("initializers");
    if (specialRead.kind === "failed") readSpecial();
  };
  const systems = useGalaxyStore((s) => s.systems);
  const targetNames = useSystemNames(targets);
  useRowNames();

  const entries = useBrowserEntries(useSpecialEntries(specialRead));
  const tree = useBrowserGroups(entries);
  const groups = useMemo(
    () => tree.map(({ entries, ...shown }) => ({ ...shown, count: entries.length })),
    [tree],
  );
  const visible = useVisibleEntries(entries, tree);
  const byKey = useMemo(() => new Map(visible.map((e) => [browserKey(e), e])), [visible]);
  const listed = useMemo(() => [...byKey.keys()], [byKey]);
  // Random leads all of them, as it does for a group that holds nothing to list.
  const all = !tree.some((g) => g.id === group);
  const searching = query.trim() !== "";
  const random = all && (!searching || findsName(t("overlays.menu.random"), query));
  const keys = useMemo(() => (random ? [RANDOM_KEY, ...listed] : listed), [listed, random]);
  const creating = mode === "create";
  // Picking Random takes a system's initializer away, so a search goes to it only where it finds
  // no initializer. With no search, only the player lights a row other than the one in use: systems
  // that differ have none, nor has one whose initializer the install lacks, so Enter alone never
  // changes them.
  const lit = shownHighlight(keys, highlighted, read.kind !== "ready");
  const current = useMemo(() => currentKeys(targets, systems), [targets, systems]);
  const unpicked = !creating && (lit === null || lit === offered) && group === null && !searching;
  const inUse = current.size === 1 ? keys.filter((key) => current.has(key)) : [];
  const found = unpicked ? inUse : searching && listed.length > 0 ? listed : keys;
  const pinnedNow = lit !== null && pinnedKeys.includes(lit);
  const entry = (lit === null ? undefined : byKey.get(lit)) ?? null;
  const cluster = entry?.kind === "cluster" ? entry.special.pick.cluster : null;
  const isDefault = lit !== null && lit === (defaultKey ?? RANDOM_KEY);
  const clearsDefault = lit === RANDOM_KEY || isDefault;

  const uses = useMemo(
    () => new Map(initializerCounts(systems.values()).map((c) => [c.key, c.count])),
    [systems],
  );
  const usesOf = (key: string) => {
    const placed = browserPlacing(key);
    if (placed.kind !== "cluster") return uses.get(key === RANDOM_KEY ? "" : key) ?? 0;
    const held = byKey.get(key);
    return held?.kind === "cluster" ? held.special.pick.cluster.in_galaxy : 0;
  };

  const blocked = cluster === null ? null : (failed ?? (roll && clusterRefusal(roll)));
  const pin = (key: string) => {
    if (key !== RANDOM_KEY) togglePin(key);
  };
  const choose = (keepOpen = false) => {
    if (lit !== null && blocked === null) void assign(keepOpen);
  };

  const spot = pending === null ? "" : `${pending.x.toFixed(2)}, ${pending.y.toFixed(2)}`;
  const title = creating
    ? t("fields.add_system.title")
    : targets.length === 1
      ? t("fields.initializers.change", { name: targetNames[0] })
      : t("fields.initializers.change_many", { n: targets.length });

  return (
    <BrowseDialog
      title={title}
      className="as ib"
      onClose={close}
      searchLabel={t("fields.initializers.search")}
      query={query}
      onQuery={setQuery}
      hint={
        <HelpLink
          place="initializers"
          anchor="filter-the-list"
          topic={t("fields.initializers.help_topic")}
        />
      }
      tree={{
        label: t("fields.add_system.groups"),
        groups,
        total: entries.length,
        selected: group,
        onSelect: setGroup,
      }}
      keys={keys}
      found={found}
      rows={{
        label: t("fields.add_system.list"),
        idPrefix: "ib-row-",
        rowClassName: "as-row",
        none: t("fields.add_system.nothing_found"),
        renderRow: (key) => (
          <Row entry={byKey.get(key) ?? null} used={usesOf(key)} current={current.has(key)} />
        ),
      }}
      unread={
        read.kind !== "ready" && (
          <ReadLine read={read} waiting={t("fields.add_system.reading")} onRetry={retry} />
        )
      }
      highlighted={lit}
      onHighlight={(key) => {
        setOffered(null);
        highlight(key);
      }}
      onFound={(key) => {
        setOffered(key);
        highlight(key);
      }}
      onChoose={(keepOpen, repeat) => {
        if (!repeat) choose(keepOpen);
      }}
      onPin={pin}
      detail={
        lit === null ? (
          <div className="browse-detail muted">
            {t("fields.special_picker.nothing_highlighted")}
          </div>
        ) : (
          <Detail
            entry={entry}
            uses={usesOf(lit)}
            own={targets.filter((id) => systems.get(id)?.initializer === lit).length}
            at={creating ? pending : null}
          />
        )
      }
      foot={
        <>
          <span className="muted browse-note">
            {!creating || lit === null
              ? ""
              : cluster
                ? t("fields.special_picker.new_systems_around", { n: cluster.layouts.length, spot })
                : t("fields.special_picker.new_system_at", { spot })}
          </span>
          <button
            type="button"
            disabled={lit === null || cluster !== null || (clearsDefault && defaultKey === null)}
            title={t("fields.initializers.default_title")}
            onClick={() => setDefault(clearsDefault ? null : lit)}
          >
            {t(
              clearsDefault
                ? "fields.initializers.clear_default"
                : "fields.initializers.set_default",
            )}
          </button>
          {lit !== null && offersShuffle(entry, failed) && (
            <button type="button" onClick={shuffle}>
              {t("fields.special_picker.shuffle")}
            </button>
          )}
          <PinButton
            pinned={pinnedNow}
            onToggle={lit === null || lit === RANDOM_KEY ? null : () => pin(lit)}
          />
          <button
            type="button"
            className="primary"
            disabled={lit === null || blocked !== null}
            title={blocked ?? undefined}
            onClick={() => choose()}
          >
            {t(creating ? "fields.special_picker.place" : "fields.initializers.use")}
          </button>
        </>
      }
    />
  );
}

/**
 * The initializer browser: the "Add a system" window of a scenario, whose systems the game makes
 * from their initializers, for a new system or for the ones it was opened over.
 */
export function InitializerBrowser() {
  const open = useInitializerBrowserStore((s) => s.open);
  return open ? <Browsing /> : null;
}
