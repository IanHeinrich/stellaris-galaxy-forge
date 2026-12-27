import { useState } from "react";
import type { EntityAddr } from "../../../generated/EntityAddr";
import type { EntityKind } from "../../../generated/EntityKind";
import type { EntityNode } from "../../../generated/EntityNode";
import type { FieldSchema } from "../../../generated/FieldSchema";
import type { MessageRef } from "../../../generated/MessageRef";
import {
  capabilityFor,
  referenceText,
  rowMatches,
  scalarText,
  type ValueText,
} from "../../../lib/entities";
import { ENTITY_MESSAGES } from "../../../lib/entityMessages";
import { messageText, msg } from "../../../lib/i18n";
import { valueOf } from "../../../lib/read";
import { labelled, useInspectorStore } from "../../../store/inspectorStore";
import { useT } from "../../../store/app/languageStore";
import { retryPage, usePage } from "../../../store/pages/usePage";
import { FilterField } from "../../parts";
import { ReadLine } from "../../ReadLine";
import { LIST_FILTER_FROM } from "../InspectorList";
import { ChangedBadge, DrillLink, Empty, Properties, PropertyRow } from "../parts";
import { useEntitySchema, useOpenEntity } from "./useEntity";

interface DataRow {
  node: EntityNode;
  label: string;
  /** What `label` words, where the schema names the field. */
  message: MessageRef | null;
  field: FieldSchema | undefined;
  /** The kind this row's value names, from the schema or from the list it was drilled into. */
  reference: EntityKind | null;
  /** What the filter reads: a scalar's text, or a block's count. */
  text: string;
}

/** A keyless child carries its index (`#3`) as the last step of its path. */
function labelOf(node: EntityNode, field: FieldSchema | undefined): string {
  if (field !== undefined) return messageText(field.label);
  return node.key ?? node.path[node.path.length - 1] ?? "";
}

function rowOf(
  node: EntityNode,
  fields: Map<string, FieldSchema>,
  listOf: EntityKind | null,
): DataRow {
  const field = node.key === null ? undefined : fields.get(node.key);
  const reference =
    node.value.kind === "scalar"
      ? field?.ty === "reference"
        ? field.reference
        : node.key === null
          ? listOf
          : null
      : (field?.reference ?? null);
  return {
    node,
    label: labelOf(node, field),
    message: field?.label ?? null,
    field,
    reference,
    text: node.value.kind === "scalar" ? node.value.text : String(node.value.count),
  };
}

function ScalarCell({ row }: { row: DataRow }) {
  const opener = useOpenEntity();
  const t = useT();
  if (row.node.value.kind !== "scalar") return null;
  const { text, form } = row.node.value;
  const reference = row.reference;
  const shown: ValueText = reference ? referenceText(text, form) : scalarText(text, form);
  const addr: EntityAddr | null = reference === null ? null : { kind: reference, id: Number(text) };
  if (reference === null || addr === null || shown.title !== undefined || !opener.opens(addr)) {
    return (
      <span className="mono" title={shown.title}>
        {shown.text}
      </span>
    );
  }
  const label = msg(ENTITY_MESSAGES.reference[reference], { id: shown.text });
  return (
    <DrillLink
      requires={capabilityFor(reference)}
      title={t(ENTITY_MESSAGES.open[reference], { id: String(addr.id) })}
      onOpen={() => opener.open(addr, label)}
    >
      {shown.text}
    </DrillLink>
  );
}

/** A list or a block reads as its count and drills in, so no row ever nests another. */
function BlockCell({ row, parent }: { row: DataRow; parent: EntityAddr }) {
  const open = useInspectorStore((s) => s.open);
  const t = useT();
  if (row.node.value.kind === "scalar") return null;
  const { count } = row.node.value;
  return (
    <DrillLink
      title={t("entity.data.open", { name: row.label })}
      onOpen={() =>
        open({
          ref: { kind: "nodelist", parent, path: row.node.path, of: row.reference },
          ...labelled(row.message ?? row.label),
        })
      }
    >
      {count}
    </DrillLink>
  );
}

/**
 * Every node at this level as one row, in save order with duplicates kept: the honest view of
 * the bytes. The schema decides a row's label and control, never whether it appears.
 */
export function DataTab({
  addr,
  path,
  listOf = null,
}: {
  addr: EntityAddr;
  path: readonly string[];
  listOf?: EntityKind | null;
}) {
  const page = usePage("view", { addr, path });
  const view = valueOf(page);
  const fields = useEntitySchema(addr.kind);
  const [query, setQuery] = useState("");
  const t = useT();

  if (view === null) {
    return (
      <ReadLine
        read={page}
        waiting={t(ENTITY_MESSAGES.reading[addr.kind])}
        failed={(error) => t(ENTITY_MESSAGES.unreadable[addr.kind], { error })}
        className="muted ins-empty"
        onRetry={retryPage("view", { addr, path })}
      />
    );
  }

  const rows = view.nodes.map((node) => rowOf(node, fields, listOf));
  if (rows.length === 0) return <Empty>{t("entity.data.empty")}</Empty>;
  const needle = query.trim();
  const shown = rows.filter((row) => rowMatches(row.label, row.text, needle));
  return (
    <>
      {(rows.length >= LIST_FILTER_FROM || query !== "") && (
        <FilterField
          label={t("entity.data.filter", { n: rows.length })}
          value={query}
          onChange={setQuery}
        />
      )}
      <Properties>
        {shown.map((row) => (
          <PropertyRow
            key={row.node.path.join("/")}
            label={row.label}
            title={row.field?.derived === true ? t("entity.data.derived") : undefined}
          >
            {row.node.value.kind === "scalar" ? (
              <ScalarCell row={row} />
            ) : (
              <BlockCell row={row} parent={addr} />
            )}
            {row.field === undefined && (
              <span className="muted ins-raw">{t("entity.data.raw")}</span>
            )}
            {row.node.changed && <ChangedBadge />}
          </PropertyRow>
        ))}
      </Properties>
    </>
  );
}
