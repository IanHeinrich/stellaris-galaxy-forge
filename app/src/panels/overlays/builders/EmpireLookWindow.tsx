import { useEffect, useMemo, useState } from "react";
import type { CountryNode } from "../../../generated/CountryNode";
import {
  draftedCountry,
  empireLook,
  empireLookOp,
  lookWith,
  type LookDraft,
} from "../../../lib/empires/empireLook";
import { entityName, templateName } from "../../../lib/names";
import { useT } from "../../../store/app/languageStore";
import { applyOp } from "../../../store/editor/editorEdits";
import { useGalaxyStore } from "../../../store/galaxyStore";
import { useGameDataStore } from "../../../store/gameDataStore";
import { useEmpireLookStore } from "../../../store/pickers/empireLookStore";
import { BuilderDialog } from "../../browseDialog/BuilderDialog";
import { WindowFoot } from "../../browseDialog/WindowFoot";
import { chosen } from "./draft";
import { EmpireLookPanes } from "./EmpireLookPanes";
import { EmpireLookResult } from "./EmpireLookResult";

/** Saves what `draft` changes of empire `id`, as it is once the edits before this one have landed. */
const save = (id: number, draft: LookDraft) =>
  applyOp(() => {
    const country = useGalaxyStore.getState().countries.get(id);
    return country === undefined ? null : empireLookOp(country, draft);
  });

/**
 * The window on `country`, as it is now with what the player has chosen over it, so an edit made
 * meanwhile shows and Save sends the choices alone. It stays open where they are refused.
 */
function Shown({ country, onClose }: { country: CountryNode; onClose: () => void }) {
  const t = useT();
  const [draft, setDraft] = useState<LookDraft>({});
  const [saving, setSaving] = useState(false);
  const drafted = useMemo(() => draftedCountry(country, draft), [country, draft]);
  const { name } = lookWith(country, draft);
  const onChange = (part: LookDraft) => setDraft((held) => chosen(held, part, empireLook(country)));
  useGameDataStore((s) => s.names);
  const heading = entityName("country", country);
  const unread = templateName(country).trim() === "" ? heading : "";
  const unnamed = draft.name !== undefined && name.trim() === "";
  const unchanged = !unnamed && empireLookOp(country, draft) === null;
  const blocked = unnamed
    ? t("entity.country.needs_name")
    : unchanged
      ? t("entity.look.unchanged")
      : null;
  const submit = async () => {
    if (blocked !== null || saving) return;
    setSaving(true);
    if (await save(country.id, draft)) onClose();
    else setSaving(false);
  };
  return (
    <BuilderDialog
      title={
        heading === ""
          ? t("entity.country.edit_look")
          : t("entity.country.look_title", { name: heading })
      }
      className="look-window"
      onClose={onClose}
      onSubmit={() => void submit()}
      choices={<EmpireLookPanes country={country} draft={draft} onChange={onChange} />}
      result={
        <EmpireLookResult
          country={drafted}
          name={name}
          unread={unread}
          onRename={(typed) => onChange({ name: typed })}
        />
      }
      foot={
        <WindowFoot
          action={t("entity.look.save")}
          disabled={blocked !== null || saving}
          blocked={blocked}
          onCancel={onClose}
        />
      }
    />
  );
}

/** The window on empire `id`, which closes once the galaxy lists no such country. */
function OnEmpire({ id }: { id: number }) {
  const close = useEmpireLookStore((s) => s.close);
  const country = useGalaxyStore((s) => s.countries.get(id));
  const gone = country === undefined;
  useEffect(() => {
    if (gone) close();
  }, [gone, close]);
  return gone ? null : <Shown country={country} onClose={close} />;
}

/** The window that changes an empire's name, flag and colours, over the map. */
export function EmpireLookWindow() {
  const country = useEmpireLookStore((s) => s.country);
  return country === null ? null : <OnEmpire key={country} id={country} />;
}
