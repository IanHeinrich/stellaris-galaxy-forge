/**
 * Changing a save megastructure's type: the types the loaded game data lets it become, read when
 * its page shows, and the one op that changes it.
 */
import { useEffect, useState } from "react";
import * as ipc from "../../api/ipc";
import { documentCapabilities } from "../../lib/capabilities";
import { systemOfMegastructure } from "../../lib/megastructures/megastructureRemoval";
import { typeChoices, type TypeChoice } from "../../lib/megastructures/megastructureCopy";
import { useDetailsStore } from "../detailsStore";
import { applyOp } from "../editor/editorEdits";
import { useFileSessionStore } from "../fileSessionStore";
import { hasGameData, useGameDataStore } from "../gameDataStore";
import { namesRead } from "../gameData/gameDataStore.names";

/**
 * The types megastructure `id`, now of type `kind`, may change to, its own included; empty until
 * first read, without game data, or once a read fails. What was read last stays while they are
 * read again.
 */
export function useMegastructureTypeChoices(
  id: number,
  kind: string | undefined,
): readonly string[] {
  const gameData = useGameDataStore(hasGameData);
  const version = useGameDataStore((s) => s.version);
  const [read, setRead] = useState<{ id: number; kinds: readonly string[] } | null>(null);
  useEffect(() => {
    if (!gameData || kind === undefined) return;
    let live = true;
    const settle = (kinds: readonly string[]) => {
      if (live) setRead({ id, kinds });
    };
    ipc.getMegastructureTypeChoices(id).then(settle, () => settle([]));
    return () => {
      live = false;
    };
  }, [id, kind, gameData, version]);
  return gameData && kind !== undefined && read?.id === id ? read.kinds : [];
}

/** Changes megastructure `id` to type `kind`; resolves whether it applied. */
export function changeMegastructureType(id: number, kind: string): Promise<boolean> {
  return applyOp({ type: "SetMegastructureType", megastructure: id, kind });
}

/** What megastructure `id`'s Type field offers: its type and the types it may become. */
export interface TypeField {
  kind: string;
  choices: TypeChoice[];
}

const NO_NAMES: ReadonlyMap<string, string> = new Map();

/**
 * The names of `kinds`, asked for; none until all of them have been read, as some alone would word
 * one megastructure two ways. Read again, they stay until the new ones are here.
 */
function useNamesOfAll(kinds: readonly string[]): ReadonlyMap<string, string> {
  const names = useGameDataStore((s) => s.names);
  const loaded = useGameDataStore((s) => `${s.status}/${s.version}`);
  const [read, setRead] = useState<string | null>(null);
  const list = kinds.join("|");
  useEffect(() => {
    if (list === "") return;
    const asked = list.split("|");
    // A kind the game data has no name for changes nothing in `names`.
    void useGameDataStore
      .getState()
      .fetchNames(asked)
      .then(() => setRead((before) => (namesRead(asked) ? list : before)));
  }, [list, loaded]);
  return read === list || namesRead(kinds) ? names : NO_NAMES;
}

/** The type megastructure `id` has, as its system's details read it; undefined until read. */
function useMegastructureKind(id: number): string | undefined {
  return useDetailsStore((s) => {
    const system = systemOfMegastructure(s.details, id);
    return system === null
      ? undefined
      : s.details.get(system)?.megastructures.find((m) => m.id === id)?.kind;
  });
}

/**
 * The Type field of save megastructure `id`: every stage of its build chain and of the chains
 * linked to it, as the loaded game data lists them. Null where the document rewrites no
 * megastructure rows, as a save before Stellaris 4.0, or where it can become nothing else.
 */
export function useMegastructureTypeField(id: number): TypeField | null {
  const kind = useMegastructureKind(id);
  const types = useGameDataStore((s) => s.megastructureTypes);
  const editable = useFileSessionStore((s) => documentCapabilities(s).remove_megastructures);
  const kinds = useMegastructureTypeChoices(id, editable ? kind : undefined);
  const names = useNamesOfAll(kinds);
  if (!editable || kind === undefined || kinds.length < 2) return null;
  return { kind, choices: typeChoices(kinds, kind, types, names) };
}
