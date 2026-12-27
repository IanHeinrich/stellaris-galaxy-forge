import type { FormEvent } from "react";
import type { SavedSystemPick } from "../../generated/SavedSystemPick";
import { starText } from "../../lib/addSystem";
import { valueOf } from "../../lib/read";
import { keptPlanets, leftText, namedAlready, savedName } from "../../lib/savedSystems";
import { dayText, listed } from "../../lib/text";
import { useT } from "../../store/app/languageStore";
import { useGameDataStore } from "../../store/gameDataStore";
import { useSavedSystemsStore } from "../../store/pickers/savedSystemsStore";
import { useSaveSystemStore, type Kept } from "../../store/pickers/saveSystemStore";
import { Dialog, DialogFrame } from "../Dialog";
import { BrowseFact } from "../specialPicker/PickNotes";
import { useStarNamedSummary } from "../useStarClassLabel";
import { NameInput } from "./NameInput";
import "../browseDialog/browse.css";
import "../panels.css";
import "./savedSystems.css";

/** What of the system is saved, and what stays in this save. */
function KeptFacts({ kept }: { kept: Kept }) {
  const t = useT();
  const { star_classes, planets, comes_with } = useStarNamedSummary(kept.summary);
  const planted = (comes_with ?? []).map((planting) => planting.name);
  return (
    <>
      <BrowseFact label={t("edits.pick_card.star")}>
        {starText(star_classes.map((c) => c.name))}
      </BrowseFact>
      <BrowseFact label={t("edits.pick_card.planets")}>
        {keptPlanets(planets.max, kept.moons)}
      </BrowseFact>
      {planted.length > 0 && (
        <BrowseFact label={t("edits.pick_card.comes_with")}>{listed(planted, "comma")}</BrowseFact>
      )}
      {kept.left.length > 0 && (
        <BrowseFact label={t("fields.saved_system.stays_behind")}>{leftText(kept.left)}</BrowseFact>
      )}
    </>
  );
}

/**
 * Cancel and Save, or Cancel, Keep both and Replace for a name `taken` already. Enter takes Keep
 * both there, which loses nothing.
 */
function Actions({ taken, ready }: { taken: SavedSystemPick | null; ready: boolean }) {
  const t = useT();
  const cancel = useSaveSystemStore((s) => s.cancel);
  const save = useSaveSystemStore((s) => s.save);
  return (
    <>
      <button type="button" onClick={cancel}>
        {t("fields.saved_system.cancel")}
      </button>
      {taken === null ? (
        <button type="submit" className="primary" disabled={!ready}>
          {t("fields.saved_system.save")}
        </button>
      ) : (
        <>
          <button type="submit" disabled={!ready}>
            {t("fields.saved_system.keep_both")}
          </button>
          <button
            type="button"
            className="primary"
            disabled={!ready}
            onClick={() => void save(taken.id)}
          >
            {t("fields.saved_system.replace")}
          </button>
        </>
      )}
    </>
  );
}

function SaveForm() {
  const t = useT();
  const read = useSaveSystemStore((s) => s.kept);
  const typed = useSaveSystemStore((s) => s.name);
  const setName = useSaveSystemStore((s) => s.setName);
  const saving = useSaveSystemStore((s) => s.saving);
  const failed = useSaveSystemStore((s) => s.failed);
  const save = useSaveSystemStore((s) => s.save);
  const list = useSavedSystemsStore((s) => s.list);
  const names = useGameDataStore((s) => s.names);
  const kept = valueOf(read);
  const name = typed ?? (kept === null ? "" : savedName(names, kept.name));
  const taken = namedAlready(valueOf(list) ?? [], names, name);
  const ready = kept !== null && !saving && name.trim() !== "";
  const problem = failed ?? (read.kind === "failed" ? read.message : null);
  const submit = (e: FormEvent) => {
    e.preventDefault();
    if (ready) void save();
  };
  return (
    <DialogFrame
      title={t("fields.saved_system.save_title")}
      bodyClassName="saved-body"
      onSubmit={submit}
      actions={<Actions taken={taken} ready={ready} />}
    >
      {read.kind === "waiting" && <div className="muted">{t("fields.saved_system.reading")}</div>}
      {kept !== null && (
        <>
          <NameInput
            label={t("fields.saved_system.name")}
            value={name}
            disabled={saving}
            onChange={setName}
          />
          <KeptFacts kept={kept} />
        </>
      )}
      {taken !== null && (
        <div className="muted" role="status">
          {t("fields.saved_system.taken", {
            name: savedName(names, taken.name),
            day: dayText(taken.saved, "past"),
          })}
        </div>
      )}
      {problem !== null && (
        <div className="error-box" role="alert">
          {problem}
        </div>
      )}
    </DialogFrame>
  );
}

/** The "Save to My systems" dialog: the name a system gets, what is saved of it and what isn't. */
export function SaveSystemDialog() {
  const t = useT();
  const system = useSaveSystemStore((s) => s.system);
  const cancel = useSaveSystemStore((s) => s.cancel);
  if (system === null) return null;
  return (
    <Dialog
      className="dialog saved-dialog"
      scrim="launch over-window"
      label={t("fields.saved_system.save_title")}
      onClose={cancel}
      onDismiss={cancel}
    >
      <SaveForm key={system} />
    </Dialog>
  );
}
