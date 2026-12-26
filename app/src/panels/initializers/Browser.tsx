import { useMemo } from "react";
import { currentKeys } from "../../lib/initializer/initializerBrowser";
import { initializerCounts } from "../../lib/initializer/initializerLabels";
import { findsName } from "../../lib/initializer/initializerSearch";
import { valueOf } from "../../lib/read";
import { useSystemNames } from "../../store/browserRows";
import { useGalaxyStore } from "../../store/galaxyStore";
import { useT } from "../../store/app/languageStore";
import {
  RANDOM_KEY,
  useBrowserGroups,
  useInitializerBrowserStore,
  useVisibleEntries,
} from "../../store/pickers/initializerBrowserStore";
import { requestRegistry, useRegistry } from "../../store/gameData/registryReads";
import { BrowseDialog } from "../browseDialog/BrowseDialog";
import { shownHighlight } from "../browseDialog/highlight";
import { HelpLink } from "../HelpLink";
import { ReadLine } from "../ReadLine";
import "./browser.css";
import { Detail } from "./Detail";
import { Row } from "./Row";

const PREFIX_HINT = "usage: · mod: · class: · flag: · planets:>5";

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
  const targets = useInitializerBrowserStore((s) => s.targets);
  const mode = useInitializerBrowserStore((s) => s.mode);
  const pending = useInitializerBrowserStore((s) => s.pending);
  const defaultKey = useInitializerBrowserStore((s) => s.defaultKey);
  const setDefault = useInitializerBrowserStore((s) => s.setDefault);
  const pinnedKeys = useInitializerBrowserStore((s) => s.pinned);

  const read = useRegistry("initializers");
  const systems = useGalaxyStore((s) => s.systems);
  const targetNames = useSystemNames(targets);

  const tree = useBrowserGroups();
  const groups = useMemo(
    () => tree.map((g) => ({ id: g.id, label: g.label, count: g.entries.length })),
    [tree],
  );
  const entries = useVisibleEntries(tree);
  const byKey = useMemo(() => new Map(entries.map((entry) => [entry.name, entry])), [entries]);
  const listed = useMemo(() => entries.map((entry) => entry.name), [entries]);
  const keys = useMemo(() => (group === null ? [RANDOM_KEY, ...listed] : listed), [listed, group]);
  // Random is listed whatever is typed. Picking it takes a system's initializer away, so a search
  // goes to it by its own name alone, and only where it finds no initializer.
  const searched = listed.length > 0 || !findsName(t("fields.initializers.random"), query);
  const found = query.trim() !== "" && searched ? listed : keys;
  const lit = shownHighlight(keys, highlighted, read.kind !== "ready");
  const pinnedNow = lit !== null && pinnedKeys.includes(lit);
  const isDefault = lit !== null && lit === (defaultKey ?? RANDOM_KEY);
  const clearsDefault = lit === RANDOM_KEY || isDefault;

  const uses = useMemo(
    () => new Map(initializerCounts(systems.values()).map((c) => [c.key, c.count])),
    [systems],
  );
  const current = useMemo(() => currentKeys(targets, systems), [targets, systems]);
  const entry = (lit === null ? undefined : byKey.get(lit)) ?? null;

  const pin = (key: string) => {
    if (key !== RANDOM_KEY) togglePin(key);
  };

  const creating = mode === "create";
  const at = pending === null ? "" : `${pending.x.toFixed(2)}, ${pending.y.toFixed(2)}`;
  const summary = creating
    ? t("fields.initializers.new_system_at", { at })
    : targets.length === 1
      ? t("fields.initializers.assign_to", { name: targetNames[0] })
      : t("fields.initializers.assign_to_many", { n: targets.length });

  return (
    <BrowseDialog
      label={t("fields.initializers.dialog_label")}
      className="ib"
      onClose={close}
      searchLabel={t("fields.initializers.search")}
      query={query}
      onQuery={setQuery}
      hint={
        <>
          {PREFIX_HINT}{" "}
          <HelpLink place="initializers" topic={t("fields.initializers.help_topic")} />
        </>
      }
      tree={{
        label: t("fields.initializers.groups"),
        groups,
        total: valueOf(read)?.length ?? 0,
        selected: group,
        onSelect: setGroup,
      }}
      keys={keys}
      found={found}
      rows={{
        label: t("fields.initializers.list"),
        idPrefix: "ib-row-",
        rowClassName: "ib-row",
        renderRow: (key) => (
          <Row
            entry={byKey.get(key) ?? null}
            used={uses.get(key === RANDOM_KEY ? "" : key) ?? 0}
            current={current.has(key)}
          />
        ),
      }}
      unread={
        read.kind !== "ready" && (
          <ReadLine
            read={read}
            waiting={t("fields.initializers.reading")}
            onRetry={() => requestRegistry("initializers")}
          />
        )
      }
      highlighted={lit}
      onHighlight={highlight}
      onChoose={(keepOpen) => void assign(keepOpen)}
      onPin={pin}
      detail={
        lit === null ? (
          <div className="browse-detail" />
        ) : (
          <Detail entry={entry} uses={entry === null ? 0 : (uses.get(entry.name) ?? 0)} />
        )
      }
      foot={
        <>
          <span className="ib-summary">{summary}</span>
          <span className="muted ib-hints">
            {t(creating ? "fields.initializers.hints_create" : "fields.initializers.hints_assign")}
          </span>
          <button
            type="button"
            className={`ib-default-button${isDefault ? " on" : ""}`}
            disabled={lit === null || (clearsDefault && defaultKey === null)}
            title={t("fields.initializers.default_title")}
            onClick={() => setDefault(clearsDefault ? null : lit)}
          >
            {t(
              clearsDefault
                ? "fields.initializers.clear_default"
                : "fields.initializers.set_default",
            )}
          </button>
          <button
            type="button"
            className={`ib-pin-button${pinnedNow ? " on" : ""}`}
            disabled={lit === null || lit === RANDOM_KEY}
            title="Ctrl+D"
            onClick={() => {
              if (lit !== null) pin(lit);
            }}
          >
            {t(pinnedNow ? "fields.initializers.unpin_button" : "fields.initializers.pin_button")}
          </button>
          <button
            type="button"
            className="ib-assign primary"
            disabled={lit === null}
            onClick={() => void assign()}
          >
            {t(creating ? "fields.initializers.create" : "fields.initializers.assign")}
          </button>
        </>
      }
    />
  );
}

/** The initializer browser: a large overlay for choosing what a scenario's systems spawn. */
export function InitializerBrowser() {
  const open = useInitializerBrowserStore((s) => s.open);
  return open ? <Browsing /> : null;
}
