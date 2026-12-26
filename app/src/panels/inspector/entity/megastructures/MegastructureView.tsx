import { useMemo } from "react";
import type { Fact } from "../../../../generated/Fact";
import { NULL_ID } from "../../../../generated/constants";
import { documentCapabilities } from "../../../../lib/capabilities";
import { MEGASTRUCTURE_ICON_KEY } from "../../../../lib/details/icons";
import { messageText } from "../../../../lib/i18n";
import { megastructureName } from "../../../../lib/megastructures/megastructureLabels";
import { editableId, originOf } from "../../../../lib/megastructures/placedRows";
import { systemOfMegastructure } from "../../../../lib/megastructures/megastructureRemoval";
import { valueOf } from "../../../../lib/read";
import { useDetailsStore } from "../../../../store/detailsStore";
import { useFileSessionStore } from "../../../../store/fileSessionStore";
import { useGalaxyStore } from "../../../../store/galaxyStore";
import { useGameDataStore } from "../../../../store/gameDataStore";
import { useT } from "../../../../store/app/languageStore";
import { useInspectorStore, type Entry } from "../../../../store/inspectorStore";
import { usePage } from "../../../../store/pages/usePage";
import { useMegastructureTypeField } from "../../../../store/megastructures/megastructureType";
import { Icon } from "../../../parts";
import { useSystemBodyNamer } from "../../../useBodyName";
import { PageHead } from "../../PageHead";
import { BlockTitle, Empty, Properties, PropertyRow, SystemLinkRow } from "../../parts";
import { ChildView } from "../ChildView";
import { EntityView } from "../EntityView";
import { MegastructurePosition } from "./MegastructurePosition";
import { MegastructureTypeField } from "./MegastructureTypeField";
import { RemovalAction } from "../RemovalAction";
import { SystemContentsLine } from "../SystemContentsLine";
import { useSystemContents } from "../useSystemContents";

/** The path of a row's `type` among its Overview facts. */
const TYPE_FACT = "type";
/** The path of its system there, joined with `/`. */
const SYSTEM_FACT = "coordinate/origin";
const ROOT: readonly string[] = [];

/**
 * The system the core says megastructure `id` is in, so a page opened by a link has the fields that
 * wait for the system's contents. While the core is asked, it is the one last known to hold it.
 */
function useMegastructureSystem(id: number): number | null {
  const addr = useMemo(() => ({ kind: "megastructure" as const, id }), [id]);
  const view = valueOf(usePage("view", { addr, path: ROOT }));
  const held = useDetailsStore((s) => systemOfMegastructure(s.details, id));
  const fact = view?.overview.find((f) => f.path?.join("/") === SYSTEM_FACT);
  return fact?.link?.id ?? held;
}

/** The names behind the ids and keys the core gives of a megastructure of `system`. */
function useMegastructureWords(system: number | null): (fact: Fact) => string {
  const countryName = useGalaxyStore((s) => s.countryName);
  const systemName = useGalaxyStore((s) => s.systemName);
  const names = useGameDataStore((s) => s.names);
  const bodyNamed = useSystemBodyNamer(system ?? NULL_ID);
  return ({ link, path, value }) => {
    const text = messageText(value);
    if (path?.join("/") === TYPE_FACT) return megastructureName(text, names);
    if (link?.kind === "country") return countryName(link.id);
    if (link?.kind === "system") return systemName(link.id);
    if (link?.kind === "planet") return bodyNamed(link.id) ?? text;
    return text;
  };
}

/** Deletes megastructure `id`, named `name`, or the ring world it belongs to, whole. */
function DeleteAction({ id, name }: { id: number; name: string }) {
  const system = useDetailsStore((s) => systemOfMegastructure(s.details, id));
  const row = useDetailsStore((s) =>
    system === null
      ? undefined
      : s.details.get(system)?.megastructures.find((m) => m.id === id)?.kind,
  );
  return <RemovalAction target={{ kind: "megastructure", system, id, name, row: row ?? "" }} />;
}

/**
 * A save's megastructure: the generic entity view, its type and its position where it has one, its
 * deletion. The Type field replaces the Overview's Type row.
 */
function SaveMegastructure({ entry, id }: { entry: Entry; id: number }) {
  const tab = useInspectorStore((s) => s.tab);
  const removable = useFileSessionStore((s) => documentCapabilities(s).remove_megastructures);
  const field = useMegastructureTypeField(id);
  const system = useMegastructureSystem(id);
  const read = useMegastructureWords(system);
  const contents = useSystemContents(tab === "overview" ? system : null);
  if (tab !== "overview") return <EntityView entry={entry} />;
  return (
    <>
      <EntityView
        entry={entry}
        hidden={field === null ? undefined : [TYPE_FACT]}
        read={read}
        fields={
          <>
            {field !== null && <MegastructureTypeField id={id} field={field} />}
            {system !== null && contents.kind === "failed" ? (
              <SystemContentsLine system={system} read={contents} />
            ) : (
              <MegastructurePosition id={id} />
            )}
          </>
        }
      />
      {removable && <DeleteAction id={id} name={entry.label} />}
    </>
  );
}

/**
 * A ruin a scenario system's own block places: its position where it has one, then what it is,
 * and its deletion where the editor edits it as it stands.
 */
function ScenarioMegastructure({ id, label }: { id: number; label: string }) {
  const system = useDetailsStore((s) => systemOfMegastructure(s.details, id));
  const contents = useSystemContents(system);
  const row = valueOf(contents)?.megastructures.find((m) => m.id === id);
  const t = useT();
  const systemName = useGalaxyStore((s) => s.systemName);
  const names = useGameDataStore((s) => s.names);
  const removable = useFileSessionStore(
    (s) => documentCapabilities(s).add_megastructures === "ruins",
  );
  const icon = <Icon className="gi" keys={[MEGASTRUCTURE_ICON_KEY]} glyph="◈" />;
  if (system === null || row === undefined) {
    return (
      <>
        <PageHead name={label} icon={icon} />
        {system !== null && contents.kind === "failed" ? (
          <SystemContentsLine system={system} read={contents} />
        ) : (
          <Empty>{t("entity.megastructure.not_in_system")}</Empty>
        )}
      </>
    );
  }
  return (
    <>
      <PageHead
        name={label}
        icon={icon}
        sub={t("entity.megastructure.in_system", { system: systemName(system) })}
      />
      <MegastructurePosition id={id} />
      <BlockTitle>{t("entity.common.about")}</BlockTitle>
      <Properties>
        <PropertyRow label={t("core.field.type")}>{megastructureName(row.kind, names)}</PropertyRow>
        <SystemLinkRow system={system} />
      </Properties>
      {removable && editableId(originOf(row)) !== null && (
        <RemovalAction target={{ kind: "ruin", system, id, name: label }} />
      )}
    </>
  );
}

/**
 * A megastructure: a save's from its entity, a scenario's own ruin from its system's details, or
 * the placeholder where the document holds neither.
 */
export function MegastructureView({ entry }: { entry: Entry }) {
  const capabilities = useFileSessionStore(documentCapabilities);
  const ref = entry.ref;
  if (ref.kind !== "megastructure") return <EntityView entry={entry} />;
  if (capabilities.place_structures) {
    return <ScenarioMegastructure id={ref.id} label={entry.label} />;
  }
  if (capabilities.details) return <SaveMegastructure entry={entry} id={ref.id} />;
  return <ChildView entry={entry} />;
}
