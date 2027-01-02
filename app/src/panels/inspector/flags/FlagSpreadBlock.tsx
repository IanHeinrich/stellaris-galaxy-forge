import { useMemo } from "react";
import type { MessageKey } from "../../../lib/i18n";
import { documentCapabilities } from "../../../lib/capabilities";
import {
  editsFlags,
  FLAG_LEVELS,
  flagSpread,
  holderKey,
  type FlagHolderKind,
  type FlagSpread,
  type HeldFlags,
} from "../../../lib/gameFlags";
import { useFileSessionStore } from "../../../store/fileSessionStore";
import type { FlagTarget } from "../../../store/pickers/flagPickerStore";
import { selectSystemsWithFlag, setFlagOn, type FlagSends } from "../../../store/flagStore";
import { hasGameData, useGameDataStore } from "../../../store/gameDataStore";
import { useT } from "../../../store/app/languageStore";
import { EditBlock, EditNote } from "../../EditField";
import { EntityPicker } from "../entity/picker/EntityPicker";
import { SpreadActions } from "../entity/RowParts";
import { HoverRow } from "../HoverRow";
import { InspectorList } from "../InspectorList";
import { FLAG_PICKER } from "./FlagPicker";
import { BreakableName, FlagCard, SelectWithFlag } from "./FlagsBlock";
import { flagFilter, useFlagTemplates } from "./flagLists";
import "./flags.css";

/** What a button over several holders of each kind says when it adds or removes the flag. */
const SPREAD_TITLES: Readonly<Record<FlagHolderKind, { add: MessageKey; remove: MessageKey }>> = {
  galaxy: { add: "flags.spread.add_galaxy", remove: "flags.spread.remove_galaxy" },
  system: { add: "flags.spread.add_system", remove: "flags.spread.remove_system" },
  body: { add: "flags.spread.add_body", remove: "flags.spread.remove_body" },
  country: { add: "flags.spread.add_country", remove: "flags.spread.remove_country" },
};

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
  const t = useT();
  const ready = useGameDataStore(hasGameData);
  const { name, have } = spread;
  const titles = SPREAD_TITLES[kind];
  return (
    <HoverRow
      label={name}
      card={
        ready
          ? (cardId, rowId) => (
              <FlagCard level={FLAG_LEVELS[kind]} {...{ name, template, cardId, rowId }} />
            )
          : null
      }
    >
      {() => (
        <>
          <div className="flag-row">
            <span className="flag-name mono">
              <BreakableName name={name} />
            </span>
            <span className="flag-when">
              {t("flags.spread.have", { n: have, total: held.length })}
            </span>
          </div>
          <div className="pl-spread-acts">
            <SpreadActions
              lacking={held.length - have}
              holders={have}
              addTitle={t(titles.add, { name })}
              removeTitle={t(titles.remove, { name })}
              onAdd={() => void setFlagOn(held, name, true, sends)}
              onRemove={() => void setFlagOn(held, name, false, sends)}
            />
            {kind === "system" && (
              <SelectWithFlag name={name} onSelect={() => void selectSystemsWithFlag(name)} />
            )}
          </div>
        </>
      )}
    </HoverRow>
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
  const t = useT();
  const level = FLAG_LEVELS[kind];
  const editable = useFileSessionStore((s) => editsFlags(documentCapabilities(s), kind));
  const templateOf = useFlagTemplates(level);
  const spreads = useMemo(() => flagSpread(held, hidden), [held, hidden]);
  const target = useMemo(
    (): FlagTarget => ({
      key: `${kind}s:${held.map((each) => holderKey(each.holder)).join(",")}`,
      holders: held,
      name: null,
      level,
      system,
      sends,
    }),
    [kind, held, level, system, sends],
  );
  if (!editable || held.length === 0) return null;
  return (
    <EditBlock
      title={
        spreads.length === 0
          ? t("flags.block.title")
          : t("flags.block.title_count", { n: spreads.length })
      }
    >
      {spreads.length === 0 && <EditNote>{t("flags.block.none")}</EditNote>}
      <div className="flag-list">
        <InspectorList
          id={`flags.${kind}`}
          items={spreads}
          itemKey={(spread) => spread.name}
          among={held.flatMap(({ names }) => names)}
          filter={flagFilter(spreads, (spread) => spread.name)}
          row={(spread) => (
            <SpreadLine
              spread={spread}
              held={held}
              kind={kind}
              template={templateOf(spread.name)}
              sends={sends}
            />
          )}
          add={<EntityPicker kind={FLAG_PICKER} target={target} />}
        />
      </div>
    </EditBlock>
  );
}
