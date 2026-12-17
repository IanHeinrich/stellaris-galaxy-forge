/**
 * Changing a save megastructure's type: the types the loaded game data lets it become, read when
 * its page shows, and the one op that changes it.
 */
import { useEffect, useState } from "react";
import * as ipc from "../api/ipc";
import { useEditorStore } from "./editorStore";
import { useGameDataStore } from "./gameDataStore";

/**
 * The types megastructure `id`, now of type `kind`, may change to, its own included; empty
 * while reading, without game data, or once a read fails.
 */
export function useMegastructureTypeChoices(
  id: number,
  kind: string | undefined,
): readonly string[] {
  const ready = useGameDataStore((s) => s.status === "ready");
  const [read, setRead] = useState<{ key: string; kinds: readonly string[] } | null>(null);
  const key = `${id}:${kind ?? ""}`;
  useEffect(() => {
    if (!ready || kind === undefined) return;
    let live = true;
    const settle = (kinds: readonly string[]) => {
      if (live) setRead({ key, kinds });
    };
    ipc.getMegastructureTypeChoices(id).then(settle, () => settle([]));
    return () => {
      live = false;
    };
  }, [id, kind, key, ready]);
  return ready && read?.key === key ? read.kinds : [];
}

/** Changes megastructure `id` to type `kind`; resolves whether it applied. */
export function changeMegastructureType(id: number, kind: string): Promise<boolean> {
  return useEditorStore
    .getState()
    .applyOp({ type: "SetMegastructureType", megastructure: id, kind });
}
