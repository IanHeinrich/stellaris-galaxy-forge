import type { Bounds } from "../../../generated/Bounds";
import type { PlanetEditAdapter } from "../../../lib/details/picker";
import { typedNumber } from "../../../lib/text";
import { useT } from "../../../store/languageStore";
import { BoundsField } from "../../BoundsField";
import { TextField } from "../../EditField";
import { rangeText } from "./bodyFields";

/**
 * A body's size, sent to `edits`, which refuses what its source can't take: a range, a fraction
 * or less than 1. A refused size puts the field back. For several bodies of different sizes,
 * `mixed` leaves the field empty with their range in grey, and a typed size goes to them all.
 */
export function SizeField({
  edits,
  size,
  mixed = false,
  title,
}: {
  edits: PlanetEditAdapter;
  size: Bounds | null;
  mixed?: boolean;
  title?: string;
}) {
  const t = useT();
  const hint = title ?? t("entity.size.change");
  if (size === null) {
    return (
      <TextField
        kind="text"
        label={t("core.field.size")}
        sends="SetBodySize"
        value={t("entity.size.none")}
        disabledReason={t("entity.size.no_size")}
        onCommit={() => undefined}
      />
    );
  }
  if (mixed) {
    return (
      <TextField
        kind="text"
        label={t("core.field.size")}
        sends="SetBodySize"
        title={hint}
        value=""
        placeholder={t("entity.size.mixed", { range: rangeText(size) })}
        onCommit={(text) => {
          const typed = typedNumber(text);
          if (typed !== null) void edits.setSize({ min: typed, max: typed }, size.min);
        }}
      />
    );
  }
  return (
    <BoundsField
      label={t("core.field.size")}
      sends="SetBodySize"
      title={hint}
      value={size}
      ranges={edits.ranges}
      onCommit={(next) => void edits.setSize(next, size.min)}
    />
  );
}
