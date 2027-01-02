import { memo } from "react";
import { specialMarks, type LayoutAdd } from "../../lib/addSystem";
import { entryKey, entryName, type AddEntry, type SavedEntry } from "../../lib/addSystemRows";
import { useT } from "../../store/app/languageStore";
import { useAddSystemStore } from "../../store/pickers/addSystemStore";
import { LockGlyph } from "../Glyph";
import { PinStar } from "../specialPicker/Pin";
import { useRowFacts } from "./rowFacts";
import { SystemIcon } from "./SystemIcon";

type Special = Extract<AddEntry, { kind: "layout" | "cluster" }>;

/** What sets a special system apart in any galaxy: whether it is unique, and its DLC. */
export function SpecialTags({ entry, how }: { entry: Special; how: LayoutAdd["kind"] }) {
  const t = useT();
  const owner = entry.kind === "layout" ? entry.pick.layout : entry.pick.cluster;
  const marks = specialMarks(owner, entry.pick.summary, how);
  const dlc = owner.dlc?.name ?? "";
  return (
    <>
      {entry.kind === "layout" && entry.pick.layout.unique && (
        <span className="as-tag">{t("fields.add_system.unique")}</span>
      )}
      {marks.dlc === "tag" && (
        <span className="as-tag" title={dlc}>
          DLC
        </span>
      )}
      {marks.dlc === "lock" && (
        <LockGlyph
          className="as-lock"
          width={9}
          height={11}
          title={t("fields.special_picker.needs_dlc", { dlc })}
        />
      )}
    </>
  );
}

/** Whether the galaxy has a special system, and what sets it apart. */
function Tags({ entry }: { entry: Special }) {
  const t = useT();
  const owner = entry.kind === "layout" ? entry.pick.layout : entry.pick.cluster;
  return (
    <span className="as-tags">
      {specialMarks(owner, entry.pick.summary).inGalaxy && (
        <span className="as-tag warn">{t("fields.special_picker.in_galaxy")}</span>
      )}
      <SpecialTags entry={entry} how="built" />
    </span>
  );
}

/** What sets a saved system apart: that a mod it needs isn't loaded. */
function SavedTags({ entry }: { entry: SavedEntry }) {
  const t = useT();
  return (
    <span className="as-tags">
      {entry.pick.missing.length > 0 && (
        <span className="as-tag warn">{t("fields.saved_system.missing_mod")}</span>
      )}
    </span>
  );
}

/**
 * One row: its star as on the galaxy map, its name over what it holds, its tags and its pin. It is
 * drawn again only when its own entry changes, as the highlight runs down hundreds of them.
 */
export const AddRow = memo(function AddRow({ entry }: { entry: AddEntry }) {
  useT();
  const key = entryKey(entry);
  const name = entryName(entry);
  const facts = useRowFacts(entry).filter(Boolean);
  const pinned = useAddSystemStore((s) => s.pinned.includes(key));
  const togglePin = useAddSystemStore((s) => s.togglePin);
  return (
    <>
      <SystemIcon entry={entry} />
      <span className="as-name">
        {name}
        {facts.length > 0 && <span className="muted as-facts">{facts.join(" · ")}</span>}
      </span>
      {entry.kind === "layout" || entry.kind === "cluster" ? (
        <Tags entry={entry} />
      ) : entry.kind === "saved" ? (
        <SavedTags entry={entry} />
      ) : (
        <span />
      )}
      <PinStar name={name} pinned={pinned} onToggle={() => togglePin(key)} />
    </>
  );
});
