import { useT } from "../../../../store/app/languageStore";
import { useEmpireLookStore } from "../../../../store/pickers/empireLookStore";

/** The button that opens the window for an empire's name, flag and colours. */
export function EditLook({ country }: { country: number }) {
  const t = useT();
  return (
    <button
      type="button"
      className="ins-head-edit"
      onClick={() => useEmpireLookStore.getState().open(country)}
    >
      {t("entity.country.edit_look")}
    </button>
  );
}
