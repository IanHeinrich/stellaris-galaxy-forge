import type { ReactNode } from "react";
import type { ContentsRow } from "../../../generated/ContentsRow";
import type { EntityAddr } from "../../../generated/EntityAddr";
import type { EntityView as EntityViewData } from "../../../generated/EntityView";
import type { Fact } from "../../../generated/Fact";
import type { MessageRef } from "../../../generated/MessageRef";
import { capabilityFor, iconKeys, kindWords } from "../../../lib/entities";
import { ENTITY_MESSAGES } from "../../../lib/entityMessages";
import { messageText } from "../../../lib/i18n";
import { valueOf } from "../../../lib/read";
import { entityAddr, labelled, useInspectorStore, type Entry } from "../../../store/inspectorStore";
import { useT } from "../../../store/app/languageStore";
import { retryPage, usePage } from "../../../store/pages/usePage";
import { DataTab } from "./DataTab";
import { Icon } from "../../parts";
import { ReadLine } from "../../ReadLine";
import { PageHead } from "../PageHead";
import { ChangedBadge, DrillLink, DrillRow, Empty, Properties, PropertyRow } from "../parts";
import { SourceTab } from "./SourceTab";
import "./entity.css";
import { useOpenEntity } from "./useEntity";

/** The root level of an entity; a drill asks for its own level instead of nesting. */
const ROOT: readonly string[] = [];

/** The paths whose node an op rewrote, so a curated fact can carry the same badge. */
function changedPaths(view: EntityViewData): Set<string> {
  return new Set(view.nodes.filter((node) => node.changed).map((node) => node.path.join("/")));
}

function Head({
  label,
  addr,
  view,
  chips,
}: {
  label: string;
  addr: EntityAddr;
  view: EntityViewData | null;
  chips?: ReactNode;
}) {
  const t = useT();
  return (
    <PageHead
      name={label}
      id={addr.id}
      badges={
        <>
          {chips}
          {view?.dirty === true && <ChangedBadge title={t("entity.view.rewritten")} />}
        </>
      }
      sub={kindWords(addr.kind)}
    />
  );
}

/** How a page words an Overview fact: empty while a name is on its way, and null to leave its row out. */
export type FactReader = (fact: Fact) => string | null;

function FactRow({
  fact,
  value,
  label,
  changed,
}: {
  fact: Fact;
  value: string;
  /** What the page its value opens is called until it is read. */
  label: string | MessageRef;
  changed: boolean;
}) {
  const opener = useOpenEntity();
  const t = useT();
  const link = fact.link !== null && opener.opens(fact.link) ? fact.link : null;
  return (
    <PropertyRow label={messageText(fact.label)}>
      {fact.icon !== null && <Icon className="gi" keys={iconKeys(fact.icon)} glyph="" />}
      {link === null || value === "" ? (
        value
      ) : (
        <DrillLink
          requires={capabilityFor(link.kind)}
          title={t(ENTITY_MESSAGES.open[link.kind], { id: String(link.id) })}
          onOpen={() => opener.open(link, label)}
        >
          {value}
        </DrillLink>
      )}
      {changed && <ChangedBadge />}
    </PropertyRow>
  );
}

/** The curated facts of `view`, but those at the paths `hidden` names, joined with `/`. */
function Overview({
  view,
  hidden,
  read,
}: {
  view: EntityViewData;
  hidden?: readonly string[];
  read?: FactReader;
}) {
  const t = useT();
  const changed = changedPaths(view);
  const shown = view.overview.filter(
    (fact) => fact.path === null || !(hidden ?? []).includes(fact.path.join("/")),
  );
  const row = (fact: Fact, i: number) => {
    const value = read === undefined ? messageText(fact.value) : read(fact);
    if (value === null) return null;
    return (
      <FactRow
        key={`${fact.label.key}-${i}`}
        fact={fact}
        value={value}
        label={read === undefined ? fact.value : value}
        changed={fact.path !== null && changed.has(fact.path.join("/"))}
      />
    );
  };
  if (view.overview.length === 0) {
    return <Empty>{t(ENTITY_MESSAGES.noOverview[view.addr.kind])}</Empty>;
  }
  return <Properties>{shown.map(row)}</Properties>;
}

function ContentsRowView({ row, addr }: { row: ContentsRow; addr: EntityAddr }) {
  useT();
  const label = messageText(row.label);
  const open = useInspectorStore((s) => s.open);
  const opener = useOpenEntity();
  const body = (
    <>
      <span className="l1">{label}</span>
      <span className="muted">{row.count}</span>
    </>
  );
  const link = row.link !== null && opener.opens(row.link) ? row.link : null;
  const path = row.path;
  if (link !== null) {
    return (
      <DrillRow
        className="ins-drow"
        requires={capabilityFor(link.kind)}
        onOpen={() => opener.open(link, row.label)}
      >
        {body}
      </DrillRow>
    );
  }
  if (path !== null && row.count > 0) {
    return (
      <DrillRow
        className="ins-drow"
        requires={row.of === null ? undefined : capabilityFor(row.of)}
        onOpen={() =>
          open({
            ref: { kind: "nodelist", parent: addr, path, of: row.of },
            ...labelled(row.label),
          })
        }
      >
        {body}
      </DrillRow>
    );
  }
  return <div className="ins-drow static">{body}</div>;
}

function Contents({ view }: { view: EntityViewData }) {
  const t = useT();
  if (view.contents.length === 0) {
    return <Empty>{t(ENTITY_MESSAGES.listsNothing[view.addr.kind])}</Empty>;
  }
  return (
    <>
      {view.contents.map((row, i) => (
        <ContentsRowView key={`${row.label.key}-${i}`} row={row} addr={view.addr} />
      ))}
    </>
  );
}

function EntityBody({
  addr,
  label,
  system,
  chips,
  fields,
  hidden,
  read,
}: {
  addr: EntityAddr;
  label: string;
  system?: number;
  chips?: ReactNode;
  fields?: ReactNode;
  hidden?: readonly string[];
  read?: FactReader;
}) {
  const tab = useInspectorStore((s) => s.tab);
  const page = usePage("view", { addr, path: ROOT });
  const view = valueOf(page);
  const t = useT();
  if (tab === "data") {
    return (
      <>
        <Head label={label} addr={addr} view={view} />
        <DataTab addr={addr} path={ROOT} />
      </>
    );
  }
  if (tab === "source") {
    return (
      <>
        <Head label={label} addr={addr} view={view} />
        <SourceTab addr={addr} system={system} />
      </>
    );
  }
  return (
    <>
      <Head label={label} addr={addr} view={view} chips={chips} />
      {fields}
      {view === null ? (
        <ReadLine
          read={page}
          waiting={t(ENTITY_MESSAGES.reading[addr.kind])}
          failed={(error) => t(ENTITY_MESSAGES.unreadable[addr.kind], { error })}
          className="muted ins-empty"
          onRetry={retryPage("view", { addr, path: ROOT })}
        />
      ) : tab === "contents" ? (
        <Contents view={view} />
      ) : (
        <Overview view={view} hidden={hidden} read={read} />
      )}
    </>
  );
}

/**
 * One entity, whatever its kind: the curated Overview, what it contains, every field the save
 * wrote and its own text. A list inside it opens as a level of its own, so nothing nests. A
 * page's own `fields` go above its Overview.
 */
export function EntityView({
  entry,
  chips,
  fields,
  hidden,
  read,
}: {
  entry: Entry;
  /** What the page says of the entity beside its name. */
  chips?: ReactNode;
  fields?: ReactNode;
  /** The Overview facts the page's `fields` show themselves, by their path joined with `/`, left out. */
  hidden?: readonly string[];
  /** How an Overview fact's value reads; as the save has it by default. */
  read?: FactReader;
}) {
  const t = useT();
  const ref = entry.ref;
  const addr = entityAddr(ref);
  if (addr === null)
    return <Empty>{t("entity.view.nothing_to_show", { name: entry.label })}</Empty>;
  if (ref.kind === "nodelist") {
    return (
      <>
        <PageHead name={entry.label} id={`${addr.kind} #${addr.id}`} />
        <DataTab addr={addr} path={ref.path} listOf={ref.of} />
      </>
    );
  }
  const system = ref.kind === "body" ? ref.system : undefined;
  return (
    <EntityBody
      addr={addr}
      label={entry.label}
      system={system}
      chips={chips}
      fields={fields}
      hidden={hidden}
      read={read}
    />
  );
}
