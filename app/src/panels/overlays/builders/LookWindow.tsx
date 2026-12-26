import { useState } from "react";
import { useT } from "../../../store/app/languageStore";
import { BuilderDialog } from "../../browseDialog/BuilderDialog";
import { WindowFoot } from "../../browseDialog/WindowFoot";
import type { LookParts, PlanetLook } from "./look";
import { LookPanes } from "./LookPanes";
import { LookResult } from "./LookResult";

const sameLook = (a: PlanetLook, b: PlanetLook) =>
  a.model === b.model && a.landscape === b.landscape && a.ring === b.ring;

/**
 * The window that changes how the planet `name` looks, starting from its look now, `current`.
 * `onSave` answers whether the look was kept, and the window stays open where it wasn't.
 */
export function LookWindow({
  name,
  planetClass,
  seed,
  parts,
  current,
  onSave,
  onClose,
}: {
  name: string;
  planetClass: string;
  seed: number;
  parts: LookParts;
  current: PlanetLook;
  onSave: (look: PlanetLook) => Promise<boolean>;
  onClose: () => void;
}) {
  const t = useT();
  const [look, setLook] = useState(current);
  const [saving, setSaving] = useState(false);
  const unchanged = sameLook(look, current);
  const save = async () => {
    if (unchanged || saving) return;
    setSaving(true);
    if (await onSave(look)) onClose();
    else setSaving(false);
  };
  const shown = { planetClass, seed, parts, value: look, onChange: setLook };
  return (
    <BuilderDialog
      title={t("entity.look.title", { name })}
      className="look-window"
      onClose={onClose}
      onSubmit={() => void save()}
      choices={<LookPanes {...shown} />}
      result={<LookResult {...shown} />}
      foot={
        <WindowFoot
          action={t("entity.look.save")}
          disabled={unchanged || saving}
          blocked={unchanged ? t("entity.look.unchanged") : null}
          onCancel={onClose}
        />
      }
    />
  );
}
