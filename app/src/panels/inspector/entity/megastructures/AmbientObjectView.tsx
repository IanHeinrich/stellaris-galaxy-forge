import {
  AMBIENT_OBJECTS_NEED_GAME_DATA,
  ambientObjectsUnread,
  inGameLines,
} from "../../../../lib/megastructures/ambientObjectAdd";
import { documentCapabilities } from "../../../../lib/capabilities";
import {
  ambientObjectPoint,
  mainStarPoint,
  placedAmbientObject,
} from "../../../../lib/megastructures/ambientObjects";
import { ambientObjectFieldIntent, type PositionField } from "../../../../lib/details/orbitIntent";
import { editableId } from "../../../../lib/megastructures/placedRows";
import { valueOf } from "../../../../lib/read";
import { useFileSessionStore } from "../../../../store/fileSessionStore";
import { useT } from "../../../../store/app/languageStore";
import { useGalaxyStore } from "../../../../store/galaxyStore";
import type { Entry } from "../../../../store/inspectorStore";
import { hasGameData, useGameDataStore } from "../../../../store/gameDataStore";
import { requestRegistry, useShownRegistry } from "../../../../store/gameData/registryReads";
import { useSystemGeometry } from "../../../../store/galaxy/systemGeometry";
import { Icon } from "../../../parts";
import { PageHead } from "../../PageHead";
import { BlockTitle, Empty, Properties, PropertyRow, SystemLinkRow } from "../../parts";
import { useGeometryEdit } from "../../useGeometryEdit";
import { RemovalAction } from "../RemovalAction";
import { SystemContentsLine } from "../SystemContentsLine";
import { useSystemContents } from "../useSystemContents";
import { PositionBlock } from "../PositionBlock";
import { listed } from "../../../../lib/text";
import { ReadLine } from "../../../ReadLine";

/**
 * The Position block of ambient object `id` of `system`, measured from the system's main star as
 * the game places it; nothing where it stands at no point or may not be moved. Each commit is the
 * move a drag in the system view sends.
 */
function AmbientObjectPosition({ system, id }: { system: number; id: number }) {
  const { frame, editing } = useSystemGeometry(system);
  const { send, note } = useGeometryEdit(system);
  const star = mainStarPoint(frame.layout, frame.details);
  const object = placedAmbientObject(frame.details, id);
  const at = object === undefined ? null : ambientObjectPoint(object, star);
  if (at === null || !editing.ambientObjects.has(id)) return null;
  const commit = (field: PositionField, typed: number) =>
    send(({ frame: now }) => {
      const main = mainStarPoint(now.layout, now.details);
      const current = placedAmbientObject(now.details, id);
      const from = current === undefined ? null : ambientObjectPoint(current, main);
      return from === null ? null : ambientObjectFieldIntent(system, id, from, main, field, typed);
    });
  return (
    <PositionBlock centre={star} at={at} about="main_star" onCommit={commit}>
      {note()}
    </PositionBlock>
  );
}

/**
 * An ambient object a scenario system's own block places: its picture and name, its position,
 * what the game does with it, and its deletion where the editor edits it as it stands.
 */
export function AmbientObjectView({ entry }: { entry: Entry }) {
  const ref = entry.ref;
  const system = ref.kind === "ambient_object" ? ref.system : null;
  const id = ref.kind === "ambient_object" ? ref.id : null;
  const contents = useSystemContents(system);
  const { frame } = useSystemGeometry(system);
  const ready = useGameDataStore(hasGameData);
  const read = useShownRegistry("ambientObjects");
  const systemName = useGalaxyStore((s) => s.systemName);
  const t = useT();
  const removable = useFileSessionStore((s) => documentCapabilities(s).ambient_objects);
  const object = id === null ? undefined : placedAmbientObject(frame.details, id);
  const view = object && valueOf(read)?.(({ key }) => key === object.kind);
  const name = entry.label;
  if (system === null || id === null || contents.kind === "failed" || object === undefined) {
    return (
      <>
        <PageHead name={name} />
        {system !== null && contents.kind !== "ready" ? (
          <SystemContentsLine system={system} read={contents} />
        ) : (
          <Empty>{t("entity.ambient.not_in_system")}</Empty>
        )}
      </>
    );
  }
  return (
    <>
      <PageHead name={name} sub={t("entity.ambient.in_system", { system: systemName(system) })} />
      {view?.portrait != null && <Icon className="ins-ambient-picture" keys={[view.portrait]} />}
      {!ready && <div className="muted">{t(AMBIENT_OBJECTS_NEED_GAME_DATA)}</div>}
      {read.kind === "failed" && (
        <ReadLine
          read={read}
          waiting=""
          failed={ambientObjectsUnread}
          onRetry={() => requestRegistry("ambientObjects")}
        />
      )}
      <AmbientObjectPosition system={system} id={id} />
      <BlockTitle>{t("entity.common.about")}</BlockTitle>
      <Properties>
        {view !== undefined && (
          <PropertyRow label={t("entity.ambient.in_game")}>
            {listed(inGameLines(view), "comma")}
          </PropertyRow>
        )}
        <SystemLinkRow system={system} />
      </Properties>
      {removable && editableId(object.origin) !== null && (
        <RemovalAction target={{ kind: "ambientObject", system, id, name }} />
      )}
    </>
  );
}
