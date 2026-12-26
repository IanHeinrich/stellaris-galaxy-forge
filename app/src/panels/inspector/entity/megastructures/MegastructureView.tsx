import { documentCapabilities } from "../../../../lib/capabilities";
import { MEGASTRUCTURE_ICON_KEY } from "../../../../lib/details/icons";
import { megastructureName } from "../../../../lib/megastructures/megastructureLabels";
import { editableId, originOf } from "../../../../lib/megastructures/placedRows";
import { systemOfMegastructure } from "../../../../lib/megastructures/megastructureRemoval";
import { openSystem } from "../../../../store/commands";
import { useDetailsStore } from "../../../../store/detailsStore";
import { useFileSessionStore } from "../../../../store/fileSessionStore";
import { useGalaxyStore } from "../../../../store/galaxyStore";
import { useGameDataStore } from "../../../../store/gameDataStore";
import { useT } from "../../../../store/languageStore";
import { useInspectorStore, type Entry } from "../../../../store/inspectorStore";
import {
  useMegastructureKind,
  useMegastructureTypeField,
} from "../../../../store/megastructureType";
import { Icon } from "../../../parts";
import { Empty, LinkRow, Properties, PropertyRow } from "../../parts";
import { ChildView } from "../ChildView";
import { EntityView } from "../EntityView";
import { MegastructurePosition } from "./MegastructurePosition";
import { MegastructureTypeField } from "./MegastructureTypeField";
import { RemovalAction } from "../RemovalAction";

/** The path of a row's `type` among its Overview facts. */
const TYPE_FACT = "type";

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
 * A save's megastructure: the generic entity view, titled by its type as it stands, its type and
 * its position where it has one, its deletion. The Type field replaces the Overview's Type row.
 */
function SaveMegastructure({ entry, id }: { entry: Entry; id: number }) {
  const tab = useInspectorStore((s) => s.tab);
  const removable = useFileSessionStore((s) => documentCapabilities(s).remove_megastructures);
  const kind = useMegastructureKind(id);
  const names = useGameDataStore((s) => s.names);
  const field = useMegastructureTypeField(id);
  const titled = kind === undefined ? entry : { ...entry, label: megastructureName(kind, names) };
  if (tab !== "overview") return <EntityView entry={titled} />;
  return (
    <>
      <EntityView
        entry={titled}
        hidden={field === null ? undefined : [TYPE_FACT]}
        fields={
          <>
            {field !== null && <MegastructureTypeField id={id} field={field} />}
            <MegastructurePosition id={id} />
          </>
        }
      />
      {removable && <DeleteAction id={id} name={titled.label} />}
    </>
  );
}

/**
 * A ruin a scenario system's own block places: its position where it has one, then what it is,
 * and its deletion where the editor edits it as it stands.
 */
function ScenarioMegastructure({ id, label }: { id: number; label: string }) {
  const system = useDetailsStore((s) => systemOfMegastructure(s.details, id));
  const row = useDetailsStore((s) =>
    system === null ? undefined : s.details.get(system)?.megastructures.find((m) => m.id === id),
  );
  const t = useT();
  const systemName = useGalaxyStore((s) => s.systemName);
  const names = useGameDataStore((s) => s.names);
  const removable = useFileSessionStore(
    (s) => documentCapabilities(s).add_megastructures === "ruins",
  );
  const head = (
    <div className="ins-head">
      <Icon className="gi" keys={[MEGASTRUCTURE_ICON_KEY]} glyph="◈" />
      <span className="name">{label}</span>
    </div>
  );
  if (system === null || row === undefined) {
    return (
      <>
        {head}
        <Empty>{t("entity.megastructure.not_in_system")}</Empty>
      </>
    );
  }
  return (
    <>
      {head}
      <div className="ins-sub muted">
        {t("entity.megastructure.in_system", { system: systemName(system) })}
      </div>
      <MegastructurePosition id={id} />
      <div className="edit-block-title ins-about">{t("entity.common.about")}</div>
      <Properties>
        <PropertyRow label={t("core.field.type")}>{megastructureName(row.kind, names)}</PropertyRow>
        <LinkRow
          label={t("core.field.system")}
          title={t("entity.common.open_system_page")}
          onOpen={() => openSystem(system)}
        >
          {systemName(system)}
        </LinkRow>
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
  if (capabilities.details) return <SaveMegastructure entry={entry} id={ref.id} />;
  if (capabilities.place_structures)
    return <ScenarioMegastructure id={ref.id} label={entry.label} />;
  return <ChildView entry={entry} />;
}
