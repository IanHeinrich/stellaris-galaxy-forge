import { useState, type FormEvent } from "react";
import { useT } from "../../store/app/languageStore";
import { renameSystem } from "../../store/pickers/savedSystemActions";
import { useSavedSystemsStore, type Renaming } from "../../store/pickers/savedSystemsStore";
import { Dialog, DialogFrame } from "../Dialog";
import { NameInput } from "./NameInput";
import "../browseDialog/browse.css";
import "../panels.css";
import "./savedSystems.css";

/** The dialog that renames one of My systems, over the "Add a system" window. */
export function RenameSystemDialog() {
  const renaming = useSavedSystemsStore((s) => s.renaming);
  return renaming === null ? null : <RenameForm key={renaming.id} renaming={renaming} />;
}

function RenameForm({ renaming }: { renaming: Renaming }) {
  const t = useT();
  const cancel = useSavedSystemsStore((s) => s.cancelRename);
  const [name, setName] = useState(renaming.name);
  const title = t("fields.saved_system.rename_title", { name: renaming.name });
  const submit = (e: FormEvent) => {
    e.preventDefault();
    if (name.trim() !== "") void renameSystem(name);
  };
  return (
    <Dialog
      className="dialog saved-dialog"
      scrim="launch over-window"
      label={title}
      onClose={cancel}
      onDismiss={cancel}
    >
      <DialogFrame
        title={title}
        bodyClassName="saved-body"
        onSubmit={submit}
        actions={
          <>
            <button type="button" onClick={cancel}>
              {t("fields.saved_system.cancel")}
            </button>
            <button type="submit" className="primary" disabled={name.trim() === ""}>
              {t("fields.saved_system.rename")}
            </button>
          </>
        }
      >
        <NameInput
          label={t("fields.saved_system.name")}
          value={name}
          disabled={false}
          onChange={setName}
        />
        {renaming.failed !== null && (
          <div className="error-box" role="alert">
            {renaming.failed}
          </div>
        )}
      </DialogFrame>
    </Dialog>
  );
}
