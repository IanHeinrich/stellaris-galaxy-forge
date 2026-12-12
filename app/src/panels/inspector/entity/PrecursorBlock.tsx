import { useEffect, useRef } from "react";
import type { CountryNode } from "../../../generated/CountryNode";
import type { EmpirePrecursor } from "../../../generated/EmpirePrecursor";
import {
  heldKey,
  heldName,
  NO_PRECURSOR_LABEL,
  notNearLine,
  OTHER_REASON,
  precursorNames,
  precursorOptions,
  PROGRESSED_REASON,
  regionNearEmpire,
  type PrecursorOption,
} from "../../../lib/empirePrecursors";
import { templateName } from "../../../lib/names";
import type { PrecursorChoice } from "../../../lib/precursors";
import { toCss } from "../../../lib/visual/color";
import { precursorColor } from "../../../lib/visual/precursorColors";
import {
  choosePrecursor,
  useEmpirePrecursors,
  useEmpirePrecursorStore,
} from "../../../store/empirePrecursorStore";
import { useGalaxyStore } from "../../../store/galaxyStore";
import { useOpenedPrecursors } from "../../../store/precursors";
import { EditBlock, EditNote, EditRow, PickerField } from "../../EditField";
import type { IconPickerItem } from "../../IconPicker";
import { LockedRow, Properties } from "../parts";
import { ConfirmLine } from "./ConfirmLine";

export const PRECURSOR_TITLE = "Precursor";
const NEEDS_GAME_DATA = "Load game data to give this empire a precursor";

function swatch(index: number) {
  return <span className="swatch" style={{ background: toCss(precursorColor(index)) }} />;
}

const NONE_ITEM: IconPickerItem = {
  key: "",
  label: NO_PRECURSOR_LABEL,
  icon: <span className="swatch swatch-none" />,
};

function optionItem(option: PrecursorOption): IconPickerItem {
  return {
    key: option.key,
    label: option.name,
    icon: swatch(option.index),
    disabledReason: option.disabledReason,
  };
}

/** A held precursor's swatch and name, as a locked or read-only row shows it. */
function HeldText({ name, index }: { name: string; index: number | undefined }) {
  return (
    <>
      {index !== undefined && swatch(index)} {name}
    </>
  );
}

/**
 * A human empire's precursor: a select of every precursor with a region in this save while it
 * has none or one Galaxy Forge gave it, else a locked row saying why it stays. An AI empire has
 * none to show.
 */
export function PrecursorBlock({ country }: { country: CountryNode }) {
  const read = useEmpirePrecursors();
  const regions = useOpenedPrecursors();
  const empire = read?.empires.find((e) => e.country === country.id);
  if (read === null || empire === undefined) return null;
  return (
    <PrecursorFields
      country={country}
      empire={empire}
      regions={regions}
      options={precursorOptions(regions, read.offers)}
    />
  );
}

function PrecursorFields({
  country,
  empire,
  regions,
  options,
}: {
  country: CountryNode;
  empire: EmpirePrecursor;
  regions: readonly PrecursorChoice[];
  options: readonly PrecursorOption[];
}) {
  const box = useRef<HTMLDivElement>(null);
  const focus = useEmpirePrecursorStore((s) => s.focus);
  const settle = useEmpirePrecursorStore((s) => s.settle);
  const systems = useGalaxyStore((s) => s.systems);
  const mine = focus !== null && focus.country === country.id ? focus : null;
  const nonce = mine?.nonce;
  useEffect(() => {
    if (nonce !== undefined) box.current?.scrollIntoView?.({ block: "nearest" });
  }, [nonce]);

  const { held } = empire;
  const names = precursorNames(regions);
  const indexOf = new Map(regions.map((region) => [region.key, region.index]));
  const empireName = templateName(country);
  const key = heldKey(held);

  if (held.kind === "progressed" || held.kind === "other") {
    const reason = held.kind === "progressed" ? PROGRESSED_REASON : OTHER_REASON;
    return (
      <div ref={box} className="precursor-block">
        <div className="edit-block-title">{PRECURSOR_TITLE}</div>
        <Properties>
          <LockedRow label={PRECURSOR_TITLE} reason={reason}>
            <HeldText
              name={heldName(held, names)}
              index={key === null ? undefined : indexOf.get(key)}
            />
          </LockedRow>
        </Properties>
        {held.kind === "other" && <EditNote>{reason}</EditNote>}
      </div>
    );
  }

  const pending = held.kind === "none" && mine?.chosen ? mine.chosen : null;
  const shown = pending ?? key;
  const items = [NONE_ITEM, ...options.map(optionItem)];
  const current = items.find((item) => item.key === (shown ?? "")) ?? NONE_ITEM;
  const describe = (from: string, to: string) =>
    `Changed ${empireName}'s precursor from ${names.get(from) ?? from} to ${names.get(to) ?? to}`;
  const pick = (picked: string) => {
    settle();
    void choosePrecursor(country.id, held, picked === "" ? null : picked, describe);
  };
  const near =
    shown === null || regionNearEmpire(systems, country.id, country.capital_system, shown);

  return (
    <div ref={box} className="precursor-block">
      <EditBlock title={PRECURSOR_TITLE}>
        <EditRow label={PRECURSOR_TITLE}>
          <PickerField
            label={PRECURSOR_TITLE}
            title="The precursor whose chain this empire follows"
            disabledReason={held.kind === "unread" ? NEEDS_GAME_DATA : undefined}
            current={current}
            items={items}
            onPick={pick}
          />
        </EditRow>
        {!near && shown !== null && <EditNote>{notNearLine(names.get(shown) ?? shown)}</EditNote>}
      </EditBlock>
      {pending !== null && (
        <ConfirmLine
          className="precursor-confirm"
          warnings={[]}
          confirmLabel={`Give ${names.get(pending) ?? pending}`}
          onConfirm={() => pick(pending)}
          onCancel={settle}
        />
      )}
    </div>
  );
}
