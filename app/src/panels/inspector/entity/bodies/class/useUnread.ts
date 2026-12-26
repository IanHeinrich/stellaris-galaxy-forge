import type { MessageKey } from "../../../../../lib/i18n";
import type { Read } from "../../../../../lib/read";
import { useGameDataStore } from "../../../../../store/gameDataStore";
import { useT } from "../../../../../store/languageStore";

/**
 * Why a field picking from the list `read` can't be used: `needsGameData` without any, `reading`
 * while the list is on its way, or why it couldn't be read. Undefined once it is here.
 */
export function useUnread(
  read: Read<unknown>,
  needsGameData: MessageKey,
  reading: MessageKey,
): string | undefined {
  const t = useT();
  const ready = useGameDataStore((s) => s.status === "ready");
  switch (read.kind) {
    case "ready":
      return undefined;
    case "failed":
      return t("common.read.failed", { message: read.message });
    case "waiting":
      return t(ready ? reading : needsGameData);
  }
}
