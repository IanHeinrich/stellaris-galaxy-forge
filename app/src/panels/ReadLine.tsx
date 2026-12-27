import type { Read } from "../lib/read";
import { useT } from "../store/app/languageStore";
import { EditNote } from "./EditField";
import { ENTER } from "./keys";
import { useFocusHandedOn } from "./useKeptFocus";

/** The button that reads again. It goes as the read starts, and hands the focus on as it does. */
function RetryButton({ onRetry }: { onRetry: () => void }) {
  const t = useT();
  // The line goes too once the read lands, so the focus goes to what the line stands in.
  const [ref, pressed] = useFocusHandedOn(1);
  return (
    <button
      ref={ref}
      type="button"
      className="link in-text"
      // A window's list and the map take Enter for themselves.
      onKeyDown={(e) => {
        if (e.key === ENTER) e.stopPropagation();
      }}
      onClick={() => {
        pressed();
        onRetry();
      }}
    >
      {t("entity.precursor.try_again")}
    </button>
  );
}

/**
 * What stands in the place of something not here: `waiting` while it is read, and why it couldn't
 * be with a way to read it again. `failed` words the failure where the thing isn't a list. Nothing
 * once it is here.
 */
export function ReadLine({
  read,
  waiting,
  failed,
  className = "muted",
  onRetry,
}: {
  read: Read<unknown>;
  waiting: string;
  failed?: (message: string) => string;
  className?: string;
  onRetry: () => void;
}) {
  const t = useT();
  if (read.kind === "ready") return null;
  if (read.kind === "waiting") return <div className={className}>{waiting}</div>;
  const { message } = read;
  return (
    <div className={className} role="status">
      {failed === undefined ? t("common.read.failed", { message }) : failed(message)}{" "}
      <RetryButton onRetry={onRetry} />
    </div>
  );
}

/** Why the list behind a field of an edit block couldn't be read, on a line of its own under the field. */
export function ReadNote({
  read,
  failed,
  onRetry,
}: {
  read: Read<unknown>;
  failed?: (message: string) => string;
  onRetry: () => void;
}) {
  if (read.kind !== "failed") return null;
  return (
    <EditNote>
      <ReadLine read={read} waiting="" failed={failed} onRetry={onRetry} />
    </EditNote>
  );
}
