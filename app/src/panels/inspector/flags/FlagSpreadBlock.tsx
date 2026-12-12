import { useMemo } from "react";
import { documentCapabilities } from "../../../lib/capabilities";
import {
  editsFlags,
  FLAG_LEVELS,
  flagSpread,
  holderKey,
  holderNoun,
  type FlagHolderKind,
  type FlagSpread,
  type HeldFlags,
} from "../../../lib/gameFlags";
import { useFileSessionStore } from "../../../store/fileSessionStore";
import type { FlagTarget } from "../../../store/flagPickerStore";
import { selectSystemsWithFlag, setFlagOn, type FlagSends } from "../../../store/flagStore";
import { useGameDataStore } from "../../../store/gameDataStore";
import { EditBlock, EditNote } from "../../EditField";
import { PlanetPicker } from "../entity/PlanetPicker";
import { SpreadActions } from "../entity/RowParts";
import { useHoverCard } from "../useHoverCard";
import { FLAG_PICKER } from "./FlagPicker";
import { BreakableName, FlagCard, SelectWithFlag } from "./FlagsBlock";
import { useFlagFilter, useFlagTemplates, useFolded } from "./flagLists";

const byName = (spread: FlagSpread) => spread.name;

/** "9 of 24 have it". */
function haveLine(have: number, of: number): string {
  return `${have} of ${of} ${have === 1 ? "has" : "have"} it`;
}

/** One flag over several holders: its name, who has it, Add to the others, Remove and Select. */
function SpreadLine({
  spread,
  held,
  kind,
  template,
  sends,
}: {
  spread: FlagSpread;
  held: readonly HeldFlags[];
  kind: FlagHolderKind;
  template: string | null;
  sends: FlagSends;
}) {
  const { id, cardId, shown, describedBy, hover, focus } = useHoverCard();
  const ready = useGameDataStore((s) => s.status === "ready");
  const { name, have } = spread;
  const noun = holderNoun(kind);
  return (
    <div
      id={id}
      role="group"
      aria-label={name}
      aria-describedby={describedBy}
      {...hover}
      {...focus}
    >
      <div className="flag-row">
        <span className="flag-name mono">
          <BreakableName name={name} />
        </span>
        <span className="flag-when">{haveLine(have, held.length)}</span>
      </div>
      <div className="pl-spread-acts">
        <SpreadActions
          lacking={held.length - have}
          holders={have}
          addTitle={`Add ${name} to each ${noun} without it`}
          removeTitle={`Remove ${name} from each ${noun} that has it`}
          onAdd={() => void setFlagOn(held, name, true, sends)}
          onRemove={() => void setFlagOn(held, name, false, sends)}
        />
        {kind === "system" && (
          <SelectWithFlag name={name} onSelect={() => void selectSystemsWithFlag(name)} />
        )}
      </div>
      {shown && ready && (
        <FlagCard
          level={FLAG_LEVELS[kind]}
          name={name}
          template={template}
          cardId={cardId}
          rowId={id}
        />
      )}
    </div>
  );
}

/**
 * The flags of several holders of one `kind`, one row per flag any of them has, each saying how
 * many have it with Add to the others and Remove, and the Add flag picker, which adds to each
 * that lacks the flag. Each change is one edit sent through `sends`, which says what it did.
 * `held` keeps its identity while the holders and their flags stay the same.
 */
export function FlagSpreadBlock({
  kind,
  held,
  system,
  sends,
  hidden,
}: {
  kind: FlagHolderKind;
  held: readonly HeldFlags[];
  /** The system whose details an add's check is staled by; `null` for none. */
  system: number | null;
  sends: FlagSends;
  hidden?: (name: string) => boolean;
}) {
  const level = FLAG_LEVELS[kind];
  const editable = useFileSessionStore((s) => editsFlags(documentCapabilities(s), kind));
  const templateOf = useFlagTemplates(level);
  const spreads = useMemo(() => flagSpread(held, hidden), [held, hidden]);
  const { field, listed } = useFlagFilter(spreads, byName);
  const { rows, toggle } = useFolded(listed);
  const target = useMemo(
    (): FlagTarget => ({
      key: `${kind}s:${held.map((each) => holderKey(each.holder)).join(",")}`,
      holders: held,
      level,
      system,
      sends,
    }),
    [kind, held, level, system, sends],
  );
  if (!editable || held.length === 0) return null;
  return (
    <EditBlock title={spreads.length === 0 ? "Flags" : `Flags · ${spreads.length}`}>
      {field !== null && <div className="edit-wide">{field}</div>}
      {spreads.length === 0 && <EditNote>No flags.</EditNote>}
      {listed.length > 0 && (
        <div className="flag-list">
          {rows.map((spread) => (
            <SpreadLine
              key={spread.name}
              spread={spread}
              held={held}
              kind={kind}
              template={templateOf(spread.name)}
              sends={sends}
            />
          ))}
        </div>
      )}
      {toggle}
      <div className="edit-wide">
        <PlanetPicker kind={FLAG_PICKER} target={target} />
      </div>
    </EditBlock>
  );
}
