import { useT } from "../../../store/app/languageStore";
import { useSaveSystemStore } from "../../../store/pickers/saveSystemStore";

/** The page's button that saves `system` to My systems, for a document that takes added systems. */
export function SaveSystemButton({ system }: { system: number }) {
  const t = useT();
  const openFor = useSaveSystemStore((s) => s.openFor);
  return (
    <button type="button" className="ins-save-system" onClick={() => openFor(system)}>
      {t("overlays.menu.save_system")}
    </button>
  );
}
