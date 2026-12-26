import type { ReactNode } from "react";
import type { AskOf, PageKind, ValueOf } from "../../../store/pages/kinds";
import { valueOf } from "../../../lib/read";
import { retryPage, usePage } from "../../../store/pages/usePage";
import { EditBlock } from "../../EditField";
import { ReadLine } from "../../ReadLine";

/**
 * A block of a page that stands on a read of its own: nothing while it is first read, and where it
 * couldn't be, its title over why, with a way to read it again. The rest of the page stays.
 */
export function PageBlock<K extends PageKind>({
  kind,
  ask,
  title,
  failed,
  children,
}: {
  kind: K;
  ask: AskOf<K>;
  title: string;
  /** Words why it couldn't be read. */
  failed: (error: string) => string;
  /** Draws what was read; a read that found nothing shows nothing. */
  children: (value: NonNullable<ValueOf<K>>) => ReactNode;
}) {
  const read = usePage(kind, ask);
  if (read.kind === "failed") {
    return (
      <EditBlock title={title}>
        <ReadLine
          read={read}
          waiting=""
          failed={failed}
          className="edit-note warn"
          onRetry={retryPage(kind, ask)}
        />
      </EditBlock>
    );
  }
  const value = valueOf(read);
  return value == null ? null : children(value);
}
