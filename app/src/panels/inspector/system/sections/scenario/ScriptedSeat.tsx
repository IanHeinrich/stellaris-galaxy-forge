import type { SpawnScript } from "../../../../../generated/SpawnScript";
import type { SystemNode } from "../../../../../generated/SystemNode";
import {
  PLAIN_SPAWN_KINDS,
  RESERVED_SPAWN_KINDS,
  canBeWeighted,
  isReservedKey,
  paintKindDescription,
  paintKindKey,
  reservedSeatName,
  scriptForKind,
  seatSummary,
  weightedDescription,
  weightedScript,
} from "../../../../../lib/paint";
import { useEditorStore } from "../../../../../store/editorStore";
import { useCanEdit } from "../../../../../store/fileSessionStore";
import { useGalaxyStore } from "../../../../../store/galaxyStore";
import { useT } from "../../../../../store/languageStore";
import { EditInput, EditSelect } from "../../../../EditControls";
import { openLocalClusterWorkshop, openReservedSpawnsWorkshop } from "../../../../paintMod";
import { richMessage } from "../../../../richMessage";

/** `k`'s label, marked "in use" when a system other than the one being edited already holds it. */
function optionLabel(
  k: { key: string; label: string },
  others: ReturnType<typeof seatSummary>,
  t: ReturnType<typeof useT>,
) {
  const inUse =
    k.key === "sol"
      ? others.sol
      : isReservedKey(k.key) && others.reserved.includes(reservedSeatName(k.key));
  return inUse ? t("system.seat.in_use", { label: k.label }) : k.label;
}

/** `system`'s seat with its holder's weight turned `on`; none where its seat cannot carry one. */
function reweighed(system: SystemNode, on: boolean): SpawnScript | undefined {
  const script = system.spawn_script;
  if (script === null || !canBeWeighted(script.paint_a_galaxy.kind)) return undefined;
  return weightedScript(system, on);
}

/**
 * The seat a Paint a Galaxy spawn system offers, as its script names it, and whether it carries
 * the weight for its holder. The mod seats players by these kinds, so the kind is what a change
 * writes; the weight the script resolves to is the mod's to compute.
 */
export function ScriptedSeat({ system }: { system: SystemNode }) {
  const t = useT();
  const setSeat = useEditorStore((s) => s.setSeat);
  const editable = useCanEdit("create_systems");
  const systems = useGalaxyStore((s) => s.systems);
  const script = system.spawn_script;
  if (script === null) return null;
  const { kind, player } = script.paint_a_galaxy;
  const reserved = typeof kind !== "string";
  const sol = kind === "sol";
  const others = seatSummary([...systems.values()].filter((other) => other.id !== system.id));
  return (
    <>
      <div className="ins-spawn-point">
        <label>
          {t("system.seat.seat")}
          <EditSelect
            sends="SetSpawnScript"
            aria-label={t("system.seat.kind_label")}
            value={paintKindKey(script)}
            disabled={!editable}
            onChange={(e) => {
              const key = e.currentTarget.value;
              void setSeat(system.id, (s) => scriptForKind(key, s));
            }}
          >
            {PLAIN_SPAWN_KINDS.map((k) => (
              <option key={k.key} value={k.key}>
                {optionLabel(k, others, t)}
              </option>
            ))}
            <optgroup label={t("system.seat.reserved_group")}>
              {RESERVED_SPAWN_KINDS.map((k) => (
                <option key={k.key} value={k.key}>
                  {optionLabel(k, others, t)}
                </option>
              ))}
            </optgroup>
          </EditSelect>
        </label>
      </div>
      <div className="muted ins-hint">
        {paintKindDescription(script)}
        {reserved && (
          <>
            {" "}
            {richMessage("system.seat.trait_from", {
              submod: (
                <button type="button" className="link" onClick={openReservedSpawnsWorkshop}>
                  {t("system.seat.reserved_submod")}
                </button>
              ),
            })}
          </>
        )}
        {sol && (
          <>
            {" "}
            {richMessage("system.seat.neighbours", {
              mod: (
                <button type="button" className="link" onClick={openLocalClusterWorkshop}>
                  {t("system.seat.local_cluster")}
                </button>
              ),
            })}
          </>
        )}
      </div>
      {canBeWeighted(kind) && (
        <>
          <div className="ins-spawn-point">
            <label>
              <EditInput
                sends="SetSpawnScript"
                type="checkbox"
                checked={player}
                disabled={!editable}
                onChange={() => void setSeat(system.id, (s) => reweighed(s, !player))}
              />
              {others.player ? t("system.seat.weighted_in_use") : t("system.seat.weighted")}
            </label>
          </div>
          {player && <div className="muted ins-hint">{weightedDescription(kind)}</div>}
        </>
      )}
    </>
  );
}
