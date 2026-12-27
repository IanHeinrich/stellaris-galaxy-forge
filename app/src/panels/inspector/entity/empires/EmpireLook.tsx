import type { CountryNode } from "../../../../generated/CountryNode";
import { templateName } from "../../../../lib/names";
import { useT } from "../../../../store/app/languageStore";
import { applyOp } from "../../../../store/editor/editorEdits";
import { EditBlock, EditRow, TextField } from "../../../EditField";
import { usePageFold } from "../../usePageFold";
import { FlagFields, MapColorFields } from "./EmpireFlagBlock";

export const LOOK = "country.look";

/** A save empire's name, as the game shows it: what the player types is written as it stands. */
function NameFields({ country }: { country: CountryNode }) {
  const t = useT();
  const shown = templateName(country);
  const rename = (typed: string) => {
    const name = typed.trim();
    if (name !== "" && name !== shown) applyOp({ type: "RenameEmpire", country: country.id, name });
  };
  return (
    <EditBlock title={t("entity.country.empire")}>
      <EditRow label={t("core.field.name")}>
        <TextField
          kind="text"
          label={t("entity.country.empire_name")}
          title={t("entity.country.empire_name_hint")}
          value={shown}
          onCommit={rename}
        />
      </EditRow>
    </EditBlock>
  );
}

/** The button that opens an empire's name, flag and map colours to edit. */
export function EditLook() {
  const t = useT();
  const [folded, toggle] = usePageFold(LOOK, true);
  return (
    <button type="button" className="ins-head-edit" aria-expanded={!folded} onClick={toggle}>
      {t("entity.country.edit_look")}
    </button>
  );
}

/** What `EditLook` opens, in place on the page. */
export function LookFields({ country }: { country: CountryNode }) {
  const [folded] = usePageFold(LOOK, true);
  if (folded) return null;
  return (
    <>
      <NameFields country={country} />
      <FlagFields country={country} />
      <MapColorFields country={country} />
    </>
  );
}
