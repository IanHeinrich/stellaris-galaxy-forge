import type { Entry } from "../../../store/inspectorStore";
import { useT } from "../../../store/app/languageStore";
import { Placeholder } from "../parts";

/** What an entity the open document cannot answer for shows in place of its body. */
export function ChildView({ entry }: { entry: Entry }) {
  const t = useT();
  return (
    <>
      <div className="ins-head">
        <span className="name">{entry.label}</span>
      </div>
      <Placeholder>{t("entity.child.no_entities")}</Placeholder>
    </>
  );
}
