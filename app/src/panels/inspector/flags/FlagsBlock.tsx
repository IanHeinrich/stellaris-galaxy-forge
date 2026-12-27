import { Fragment, useEffect, useMemo, type ReactNode } from "react";
import type { Flag } from "../../../generated/Flag";
import type { FlagHolder } from "../../../generated/FlagHolder";
import type { FlagLevel } from "../../../generated/FlagLevel";
import { documentCapabilities } from "../../../lib/capabilities";
import { editsFlags, flagLevel, flagReadCard, flagWhen, holderKey } from "../../../lib/gameFlags";
import { useFileSessionStore } from "../../../store/fileSessionStore";
import { flagKey, removeFlag, selectSystemsWithFlag, useFlagStore } from "../../../store/flagStore";
import type { FlagTarget } from "../../../store/pickers/flagPickerStore";
import { hasGameData, useGameDataStore, useLoadedNow } from "../../../store/gameDataStore";
import { useT } from "../../../store/app/languageStore";
import { EditBlock, EditNote } from "../../EditField";
import { EntityPicker } from "../entity/picker/EntityPicker";
import { RemoveButton } from "../entity/RowParts";
import { FoldBlock } from "../FoldBlock";
import { HoverCard } from "../HoverCard";
import { HoverRow } from "../HoverRow";
import { InspectorList } from "../InspectorList";
import { FLAG_PICKER } from "./FlagPicker";
import { flagFilter, useFlagTemplates } from "./flagLists";
import "./flags.css";

/** A flag's name, free to break after each underscore rather than inside a word. */
export function BreakableName({ name }: { name: string }) {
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
export function FlagCard({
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
  const loaded = useLoadedNow();
  useEffect(() => requestView(level, asked), [requestView, level, asked, loaded]);
  // The template a dynamic flag was made from can't be told while the templates couldn't be read.
  const templates = useFlagStore((s) => s.templates.get(level));
  if (view === undefined) return null;
  const unread =
    view.kind === "ready" &&
    view.value === null &&
    template === null &&
    templates?.kind === "failed"
      ? templates
      : view;
  return <HoverCard id={cardId} item={flagReadCard(name, unread, template)} rowId={rowId} />;
}

/** The button that replaces the selection with every system that has flag `name`. */
export function SelectWithFlag({
  name,
  short = false,
  onSelect,
}: {
  name: string;
  /** Says only "Select", where the row it sits in names the flag. */
  short?: boolean;
  onSelect: () => void;
}) {
  const t = useT();
  return (
    <button
      type="button"
      className={short ? "link" : "dp-amount"}
      title={t("flags.select.title")}
      aria-label={t("flags.select.label", { name })}
      onClick={onSelect}
    >
      {short ? t("flags.select.short") : t("flags.select.long")}
    </button>
  );
}

/** One flag: its name, its date or timer with its Select where it has one, and its ✕. */
function FlagLine({
  flag,
  level,
  template,
  today,
  onRemove,
  onSelect,
}: {
  flag: Flag;
  level: FlagLevel;
  template: string | null;
  today: string | null;
  onRemove: (() => void) | null;
  onSelect: (() => void) | null;
}) {
  const t = useT();
  const ready = useGameDataStore(hasGameData);
  const { name } = flag;
  return (
    <HoverRow
      className="flag-row"
      label={onRemove === null ? name : undefined}
      focusable={onRemove === null}
      card={
        ready ? (cardId, rowId) => <FlagCard {...{ level, name, template, cardId, rowId }} /> : null
      }
    >
      {(describedBy) => (
        <>
          <span className="flag-name mono">
            <BreakableName name={name} />
          </span>
          <span className={flag.value.kind === "timed" ? "flag-when timed" : "flag-when"}>
            {flagWhen(flag.value, today)}
            {onSelect !== null && <SelectWithFlag name={name} short onSelect={onSelect} />}
          </span>
          {onRemove !== null && (
            <RemoveButton
              remove={{
                title: t("flags.row.remove_title"),
                label: t("flags.row.remove_label", { name }),
                run: onRemove,
                describedBy,
              }}
            />
          )}
        </>
      )}
    </HoverRow>
  );
}

/**
 * A holder's flags, each with its date or timer, its card and, where the document edits this
 * holder's flags, its ✕ and the Add flag picker. `hidden` leaves out flags another block shows,
 * and `notes` go above the rows. As a `section` of a page of many it starts folded.
 */
export function FlagsBlock({
  holder,
  name = null,
  flags,
  system,
  hidden,
  notes,
  section,
}: {
  holder: FlagHolder;
  /** What the holder is called, which the Add flag window says; the galaxy has none. */
  name?: string | null;
  flags: readonly Flag[];
  /** The system whose details an add's check is staled by; `null` for none. */
  system: number | null;
  hidden?: (name: string) => boolean;
  notes?: ReactNode;
  /** What the section is called on its page. */
  section?: string;
}) {
  const t = useT();
  const level = flagLevel(holder);
  const editable = useFileSessionStore((s) => editsFlags(documentCapabilities(s), holder.kind));
  const today = useFileSessionStore((s) => s.meta?.date ?? null);
  const templateOf = useFlagTemplates(level);
  const shown = hidden === undefined ? flags : flags.filter((flag) => !hidden(flag.name));
  const key = holderKey(holder);
  const heldNames = flags.map((flag) => flag.name).join("\n");
  const target = useMemo(
    (): FlagTarget => ({
      key,
      holders: [{ holder, names: heldNames === "" ? [] : heldNames.split("\n") }],
      name,
      level,
      system,
      sends: null,
    }),
    // The holder is named by its key, which a new object for the same holder keeps.
    // eslint-disable-next-line react-hooks/exhaustive-deps
    [key, name, level, heldNames, system],
  );
  if (!editable && shown.length === 0 && notes === undefined) return null;
  const count = shown.length;
  const rows = (
    <>
      {notes}
      {count === 0 && <EditNote>{t("flags.block.none")}</EditNote>}
      <div className="flag-list">
        <InspectorList
          id="flags"
          items={shown}
          itemKey={(flag) => flag.name}
          filter={flagFilter(shown, (flag) => flag.name)}
          row={(flag) => (
            <FlagLine
              flag={flag}
              level={level}
              template={templateOf(flag.name)}
              today={today}
              onRemove={editable ? () => void removeFlag(holder, flag.name) : null}
              onSelect={
                holder.kind === "system" ? () => void selectSystemsWithFlag(flag.name) : null
              }
            />
          )}
          add={editable && <EntityPicker kind={FLAG_PICKER} target={target} />}
        />
      </div>
    </>
  );
  if (section !== undefined) {
    return (
      <FoldBlock
        id={section}
        title={t("flags.block.script_title")}
        tail={count === 0 ? t("flags.block.none_held") : String(count)}
        folded
      >
        {rows}
      </FoldBlock>
    );
  }
  return (
    <EditBlock
      title={count === 0 ? t("flags.block.title") : t("flags.block.title_count", { n: count })}
    >
      {rows}
    </EditBlock>
  );
}
