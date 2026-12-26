import { useMemo } from "react";
import type { PlanetMoveTargets } from "../../../../../generated/PlanetMoveTargets";
import type { PlanetMoveWarning } from "../../../../../generated/PlanetMoveWarning";
import { refusalLine, warningLine, warningLines } from "../../../../../lib/planetMove";
import { messageText, type MessageKey } from "../../../../../lib/i18n";
import { valueOf, type Read } from "../../../../../lib/read";
import { useT } from "../../../../../store/languageStore";
import { usePlanetMoveStore, usePlanetTargets } from "../../../../../store/planetMoveStore";
import { EditNote } from "../../../../EditField";
import { ReadLine } from "../../../../ReadLine";
import { useWarningNames } from "../../../../useCut";
import { SystemChoiceRow } from "../../SystemChoiceRow";

/** What the field says while the core is first asked where the planet may go. */
export const READING_TARGETS: MessageKey = "entity.system_field.reading_targets";

/** What the field says when the core could not say where the planet may go. */
export const TARGETS_FAILED: MessageKey = "entity.system_field.targets_failed";

/** A warning line and every warning behind it, for under the field. */
interface Note {
  line: string;
  all: string;
}

/**
 * The System field: planet `id`, standing in `system`, moved to another system picked by name,
 * nearest first. Each row names the owner, with a mark where the game would hand something over.
 */
export function PlanetSystemField({ id, system }: { id: number; system: number }) {
  const read = usePlanetTargets(id);
  return <SystemChoice id={id} system={system} read={read} />;
}

/** The field for the targets as they were `read`. */
export function SystemChoice({
  id,
  system,
  read,
}: {
  id: number;
  system: number;
  read: Read<PlanetMoveTargets>;
}) {
  const t = useT();
  const targets = valueOf(read);
  const followPlanet = usePlanetMoveStore((s) => s.followPlanet);
  const movePlanet = usePlanetMoveStore((s) => s.movePlanet);
  const names = useWarningNames();
  const moved = usePlanetMoveStore((s) => (s.lastMove?.planet === id ? s.lastMove.warnings : null));
  const offered = useMemo(() => targets?.systems.map((target) => target.system) ?? [], [targets]);

  const byId = new Map(targets?.systems.map((target) => [target.system, target]) ?? []);
  const noteOn = (warnings: readonly PlanetMoveWarning[]): Note | null => {
    const line = warningLine(warnings, names);
    return line === null ? null : { line, all: warningLines(warnings, names).join("\n") };
  };
  const warningsOf = (to: number) => byId.get(to)?.warnings ?? [];
  const picked = moved === null ? null : noteOn(moved);

  const refusal = targets === null ? null : refusalLine(targets.refused);
  const disabledReason =
    read.kind === "waiting"
      ? t(READING_TARGETS)
      : read.kind === "failed"
        ? t(TARGETS_FAILED)
        : refusal === null
          ? undefined
          : messageText(refusal);
  const note = (active: number | null) => {
    const shown = active === null ? picked : noteOn(warningsOf(active));
    return shown === null ? null : <span title={shown.all}>⚠ {shown.line}</span>;
  };
  return (
    <>
      <SystemChoiceRow
        system={system}
        targets={offered}
        disabledReason={disabledReason}
        title={t("entity.system_field.find_hint")}
        mark={(to) => warningsOf(to).length > 0 && <span className="warn">⚠ </span>}
        note={note}
        onPick={(to) => void movePlanet(id, to, warningsOf(to))}
      />
      {read.kind === "failed" && (
        <EditNote>
          <ReadLine
            read={read}
            waiting=""
            failed={() => t(TARGETS_FAILED)}
            onRetry={() => followPlanet(id)}
          />
        </EditNote>
      )}
    </>
  );
}
