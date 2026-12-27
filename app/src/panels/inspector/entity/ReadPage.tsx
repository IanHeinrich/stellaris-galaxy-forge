import type { ReactNode } from "react";
import { ENTITY_MESSAGES } from "../../../lib/entityMessages";
import type { EntityKind } from "../../../generated/EntityKind";
import type { Read } from "../../../lib/read";
import { useInspectorStore, type Entry } from "../../../store/inspectorStore";
import { useT } from "../../../store/app/languageStore";
import { ReadLine } from "../../ReadLine";
import { EntityView } from "./EntityView";

/**
 * The frame of a page with an Overview of its own: `children` once what it stands on is `read`, and
 * until then its `head` over a line that says so, or why it couldn't be read with a way to read it
 * again. Every other tab is the generic entity view.
 */
export function ReadPage<T>({
  entry,
  kind,
  read,
  head,
  onRetry,
  children,
}: {
  entry: Entry;
  /** What the page is about, as the line names it. */
  kind: EntityKind;
  read: Read<T>;
  head: ReactNode;
  onRetry: () => void;
  children: (value: T) => ReactNode;
}) {
  const t = useT();
  const tab = useInspectorStore((s) => s.tab);
  if (tab !== "overview") return <EntityView entry={entry} />;
  if (read.kind === "ready") return children(read.value);
  return (
    <>
      {head}
      <ReadLine
        read={read}
        waiting={t(ENTITY_MESSAGES.reading[kind])}
        failed={(error) => t(ENTITY_MESSAGES.unreadable[kind], { error })}
        className="muted ins-empty"
        onRetry={onRetry}
      />
    </>
  );
}
