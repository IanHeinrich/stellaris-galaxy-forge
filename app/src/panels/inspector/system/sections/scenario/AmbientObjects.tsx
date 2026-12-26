import type { AmbientObject } from "../../../../../generated/AmbientObject";
import type { AmbientPlace } from "../../../../../generated/AmbientPlace";
import { documentCapabilities } from "../../../../../lib/capabilities";
import {
  AT_A_RANDOM_SPOT,
  editableId,
  NO_AMBIENT_OBJECTS,
  originMark,
} from "../../../../../lib/megastructures/placedRows";
import { valueOf } from "../../../../../lib/read";
import { keyWords } from "../../../../../lib/text";
import { useFileSessionStore } from "../../../../../store/fileSessionStore";
import { useT } from "../../../../../store/app/languageStore";
import { ambientObjectEntry, useInspectorStore } from "../../../../../store/inspectorStore";
import { useShownRegistry } from "../../../../../store/gameData/registryReads";
import { Icon, OriginMark } from "../../../../parts";
import { useNamed } from "../../../../useNamed";
import { richMessage } from "../../../../richMessage";
import { InspectorList } from "../../../InspectorList";
import { byText } from "../../../listFilter";
import { DrillLink, DrillRow, Empty, Section } from "../../../parts";
import { openBody } from "../../../entity/bodies/openBody";
import { useSystemBodyNamer } from "../../../../useBodyName";

/** The body an ambient object is created at, opening its page. */
function AtBody({ system, body }: { system: number; body: number }) {
  const t = useT();
  const name = useSystemBodyNamer(system)(body) ?? `#${body}`;
  return (
    <span className="l2">
      {richMessage("system.ambient.at", {
        body: (
          // The row around it opens the object's page, so its click stops here.
          <span onClick={(e) => e.stopPropagation()}>
            <DrillLink
              title={t("system.ambient.open_body")}
              onOpen={() => openBody(system, body, name)}
            >
              {name}
            </DrillLink>
          </span>
        ),
      })}
    </span>
  );
}

/** Where an ambient object stands, under its name; nothing for one at a point of its own. */
function Where({ system, place }: { system: number; place: AmbientPlace }) {
  const t = useT();
  switch (place.place) {
    case "body":
      return <AtBody system={system} body={place.body} />;
    case "random":
      return <span className="l2">{t(AT_A_RANDOM_SPOT)}</span>;
    case "point":
      return null;
    default:
      return place satisfies never;
  }
}

/**
 * The ambient objects the initializer and the scenario's own block create: each by its type, where
 * it stands and where it comes from. With none, a line on how to add one where the document can.
 */
export function AmbientObjectSection({
  system,
  objects,
}: {
  system: number;
  objects: readonly AmbientObject[];
}) {
  const t = useT();
  const editable = useFileSessionStore((s) => documentCapabilities(s).ambient_objects);
  const named = useNamed(
    objects.map((o) => o.kind),
    keyWords,
  );
  const findView = valueOf(useShownRegistry("ambientObjects", objects.length > 0));
  const open = useInspectorStore((s) => s.open);
  return (
    <Section id="system.ambientObjects" title={t("system.ambient.title")} count={objects.length}>
      <InspectorList
        id="system.ambientObjects"
        items={objects}
        itemKey={(object, i) => editableId(object.origin) ?? `${object.kind}-${i}`}
        filter={{ pick: byText((object) => [named(object.kind)]) }}
        empty={<Empty>{t(NO_AMBIENT_OBJECTS)}</Empty>}
        row={(object) => {
          const mark = originMark(object.origin, editable);
          const id = editableId(object.origin);
          const name = named(object.kind);
          const portrait = findView?.(({ key }) => key === object.kind)?.portrait ?? null;
          return (
            <DrillRow
              requires="ambient_objects"
              inert={id === null}
              onOpen={() => id !== null && open(ambientObjectEntry(system, id, name))}
            >
              {portrait === null ? (
                <span className="pi ghost" aria-hidden="true" />
              ) : (
                <Icon className="pi" keys={[portrait]} />
              )}
              <span>
                <span className="l1">
                  {name}
                  {mark !== null && <OriginMark mark={mark} />}
                </span>
                <Where system={system} place={object.place} />
              </span>
            </DrillRow>
          );
        }}
      />
    </Section>
  );
}
