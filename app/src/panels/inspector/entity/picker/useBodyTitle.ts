import type { PickerTarget } from "../../../../lib/details/picker";
import { bodyName } from "../../../../lib/details/labels";
import type { MessageKey } from "../../../../lib/i18n";
import { useT } from "../../../../store/app/languageStore";
import { useGameDataStore } from "../../../../store/gameDataStore";

/** The title `key` with the name of the body `target` stands for; `null` for several. */
export function useBodyTitle({ body }: PickerTarget, key: MessageKey): string | null {
  const t = useT();
  const names = useGameDataStore((s) => s.names);
  return body === undefined ? null : t(key, { name: bodyName(body, names) });
}
