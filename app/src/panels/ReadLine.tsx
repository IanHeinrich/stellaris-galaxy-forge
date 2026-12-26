import type { Read } from "../lib/read";
import { useT } from "../store/languageStore";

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
      <button type="button" className="link" onClick={onRetry}>
        {t("entity.precursor.try_again")}
      </button>
    </div>
  );
}
