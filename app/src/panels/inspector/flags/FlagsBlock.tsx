import { Fragment, useEffect, useMemo, useState, type ReactNode } from "react";
import type { Flag } from "../../../generated/Flag";
import type { FlagHolder } from "../../../generated/FlagHolder";
import type { FlagLevel } from "../../../generated/FlagLevel";
import { documentCapabilities } from "../../../lib/capabilities";
import {
  editsFlags,
  flagCard,
  flagLevel,
  flagTemplate,
  flagWhen,
  holderKey,
} from "../../../lib/gameFlags";
import { useFileSessionStore } from "../../../store/fileSessionStore";
import { flagKey, removeFlag, useFlagStore } from "../../../store/flagStore";
import type { FlagTarget } from "../../../store/flagPickerStore";
import { useGameDataStore } from "../../../store/gameDataStore";
import { EditBlock, EditNote } from "../../EditField";
import { PlanetPicker } from "../entity/PlanetPicker";
import { RemoveButton } from "../entity/RowParts";
import { HoverCard } from "../HoverCard";
import { useHoverCard } from "../useHoverCard";
import { FLAG_PICKER } from "./FlagPicker";
import { useFlagFilter } from "./flagLists";

const byName = (flag: Flag) => flag.name;

/** How many flags a block lists before the rest wait behind Show all. */
export const FLAGS_FOLDED = 12;

/** A flag's name, free to break after each underscore rather than inside a word. */
function BreakableName({ name }: { name: string }) {
  const parts = name.split("_");
  return (
    <>
      {parts.map((part, i) => (
        <Fragment key={i}>
          {part}
          {i < parts.length - 1 && (
            <>
              _<wbr />
            </>
          )}
        </Fragment>
      ))}
    </>
  );
}

/** The card of a flag row: what the catalogue read of the flag, once it has. */
function FlagCard({
  level,
  name,
  template,
  cardId,
  rowId,
}: {
  level: FlagLevel;
  name: string;
  /** The catalogue name a dynamic flag was made from; `null` for any other. */
  template: string | null;
  cardId: string;
  rowId: string;
}) {
  const asked = template ?? name;
  const key = flagKey(level, asked);
  const view = useFlagStore((s) => s.views.get(key));
  const requestView = useFlagStore((s) => s.requestView);
  useEffect(() => requestView(level, asked), [requestView, level, asked]);
  if (view === undefined) return null;
  return <HoverCard id={cardId} item={flagCard(name, view, template)} rowId={rowId} />;
}

/** One flag: its name, its date or timer, and its ✕. */
function FlagLine({
  flag,
  level,
  template,
  today,
  onRemove,
}: {
  flag: Flag;
  level: FlagLevel;
  template: string | null;
  today: string | null;
  onRemove: (() => void) | null;
}) {
  const { id, cardId, shown, describedBy, hover, focus } = useHoverCard();
  const ready = useGameDataStore((s) => s.status === "ready");
  const focusable = onRemove === null;
  return (
    <div
      id={id}
      className="flag-row"
      role={focusable ? "group" : undefined}
      aria-label={focusable ? flag.name : undefined}
      tabIndex={focusable ? 0 : undefined}
      aria-describedby={focusable ? describedBy : undefined}
      {...hover}
      {...focus}
    >
      <span className="flag-name mono">
        <BreakableName name={flag.name} />
      </span>
      <span className={flag.value.kind === "timed" ? "flag-when timed" : "flag-when"}>
        {flagWhen(flag.value, today)}
      </span>
      {onRemove !== null && (
        <RemoveButton
          className="flag-remove"
          remove={{
            title: "Remove this flag",
            label: `Remove ${flag.name}`,
            run: onRemove,
            describedBy,
          }}
        />
      )}
      {shown && ready && (
        <FlagCard level={level} name={flag.name} template={template} cardId={cardId} rowId={id} />
      )}
    </div>
  );
}

/**
 * A holder's flags, each with its date or timer, its card and, where the document edits this
 * holder's flags, its ✕ and the Add flag picker. `hidden` leaves out flags another block shows,
 * and `notes` go above the rows.
 */
export function FlagsBlock({
  holder,
  flags,
  system,
  hidden,
  notes,
}: {
  holder: FlagHolder;
  flags: readonly Flag[];
  /** The system whose details an add's check is staled by; `null` for none. */
  system: number | null;
  hidden?: (name: string) => boolean;
  notes?: ReactNode;
}) {
  const level = flagLevel(holder);
  const editable = useFileSessionStore((s) => editsFlags(documentCapabilities(s), holder.kind));
  const today = useFileSessionStore((s) => s.meta?.date ?? null);
  const ready = useGameDataStore((s) => s.status === "ready");
  const templates = useFlagStore((s) => s.templates.get(level));
  const requestTemplates = useFlagStore((s) => s.requestTemplates);
  useEffect(() => {
    if (ready) requestTemplates(level);
  }, [ready, requestTemplates, level]);
  const shown = hidden === undefined ? flags : flags.filter((flag) => !hidden(flag.name));
  const { field, listed } = useFlagFilter(shown, byName);
  const [all, setAll] = useState(false);
  const folds = listed.length > FLAGS_FOLDED;
  const rows = folds && !all ? listed.slice(0, FLAGS_FOLDED) : listed;
  const key = holderKey(holder);
  const heldNames = flags.map((flag) => flag.name).join("\n");
  const target = useMemo(
    (): FlagTarget => ({
      key,
      holder,
      level,
      held: heldNames === "" ? [] : heldNames.split("\n"),
      system,
    }),
    // The holder is named by its key, which a new object for the same holder keeps.
    // eslint-disable-next-line react-hooks/exhaustive-deps
    [key, level, heldNames, system],
  );
  if (!editable && shown.length === 0 && notes === undefined) return null;
  return (
    <EditBlock title={shown.length === 0 ? "Flags" : `Flags · ${shown.length}`}>
      {notes}
      {field !== null && <div className="edit-wide">{field}</div>}
      {shown.length === 0 && <EditNote>No flags.</EditNote>}
      {listed.length > 0 && (
        <div className="flag-list">
          {rows.map((flag) => (
            <FlagLine
              key={flag.name}
              flag={flag}
              level={level}
              template={templates === undefined ? null : flagTemplate(flag.name, templates)}
              today={today}
              onRemove={editable ? () => void removeFlag(holder, flag.name) : null}
            />
          ))}
        </div>
      )}
      {folds && (
        <div className="edit-wide">
          <button type="button" className="link" onClick={() => setAll(!all)}>
            {all ? "Show fewer" : `Show all ${listed.length}`}
          </button>
        </div>
      )}
      {editable && (
        <div className="edit-wide">
          <PlanetPicker kind={FLAG_PICKER} target={target} />
        </div>
      )}
    </EditBlock>
  );
}
