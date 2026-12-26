import type { Read } from "../../../lib/read";
import { useT } from "../../../store/app/languageStore";
import { ReadLine } from "../../ReadLine";
import { retrySystemContents } from "./useSystemContents";

/** In place of what a page shows of `system`'s contents: that they are being read, or why they couldn't be. */
export function SystemContentsLine({ system, read }: { system: number; read: Read<unknown> }) {
  const t = useT();
  return (
    <ReadLine
      read={read}
      waiting={t("system.tabs.reading_contents")}
      failed={(error) => t("system.tabs.contents_failed", { error })}
      className="muted ins-empty"
      onRetry={retrySystemContents(system)}
    />
  );
}
