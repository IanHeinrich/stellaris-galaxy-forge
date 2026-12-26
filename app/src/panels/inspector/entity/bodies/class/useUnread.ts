import type { MessageKey } from "../../../../../lib/i18n";
import type { Read } from "../../../../../lib/read";
import { hasGameData, useGameDataStore } from "../../../../../store/gameDataStore";
import { useT } from "../../../../../store/app/languageStore";

/**
 * Why a field picking from the list `read` can't be used: `needsGameData` without any, `reading`
 * while the list is on its way, or why it couldn't be read. Undefined once it is here, and where
 * the list can't be had but the body has a choice of its own to take off, as `clearable` says.
 */
export function useUnread(
  read: Read<unknown>,
  needsGameData: MessageKey,
  reading: MessageKey,
  clearable: boolean,
): string | undefined {
  const t = useT();
  const ready = useGameDataStore(hasGameData);
  switch (read.kind) {
    case "ready":
      return undefined;
    case "failed":
      return clearable ? undefined : t("common.read.failed", { message: read.message });
    case "waiting":
      if (ready) return t(reading);
      return clearable ? undefined : t(needsGameData);
  }
}
