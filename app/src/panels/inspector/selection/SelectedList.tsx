import type { ReactNode } from "react";
import type { CapabilityFlag } from "../../../lib/capabilities";
import { t } from "../../../lib/i18n";
import { useInspectorStore, type Entry } from "../../../store/inspectorStore";
import { InspectorList } from "../InspectorList";
import { byText } from "../listFilter";
import { HeadClose } from "../PageHead";
import { DrillLink, Section } from "../parts";

/**
 * The bodies or fleets selected in a system's view: each by name, opening its page, with what
 * `noteOf` says of it and a × that drops it from the selection.
 */
export function SelectedList({
  id,
  title,
  ids,
  requires,
  openTitle,
  nameOf,
  noteOf,
  entryOf,
  onDrop,
}: {
  id: string;
  title: string;
  ids: readonly number[];
  /** What the document needs for their pages. */
  requires: CapabilityFlag | undefined;
  openTitle: string;
  nameOf: (id: number) => string;
  noteOf: (id: number) => ReactNode;
  entryOf: (id: number, name: string) => Entry;
  onDrop: (id: number) => void;
}) {
  const open = useInspectorStore((s) => s.open);
  return (
    <Section id={id} title={title} count={ids.length}>
      <InspectorList
        id={id}
        items={ids}
        itemKey={(one) => one}
        filter={{ pick: byText((one) => [nameOf(one)]) }}
        row={(one) => {
          const name = nameOf(one);
          const note = noteOf(one);
          return (
            <div className="ins-line ins-body-pick">
              <span>
                <DrillLink
                  requires={requires}
                  title={openTitle}
                  onOpen={() => open(entryOf(one, name))}
                >
                  {name}
                </DrillLink>
                {note !== null && <span className="muted"> · {note}</span>}
              </span>
              <HeadClose
                title={t("selection.bodies.remove", { name })}
                onClose={() => onDrop(one)}
              />
            </div>
          );
        }}
      />
    </Section>
  );
}
