import type { ReactNode } from "react";
import { useT } from "../../store/app/languageStore";
import { Icon } from "../parts";
import "./overlays.css";

/** A row of a window that adds something to a system: its picture or an empty square, its name and the lines under it. */
export function AddRow({
  portrait,
  name,
  children,
}: {
  /** The texture key of its picture. */
  portrait: string | null;
  name: string;
  children?: ReactNode;
}) {
  return (
    <>
      {portrait === null ? (
        <span className="add-portrait" />
      ) : (
        <Icon className="add-portrait" keys={[portrait]} lazy />
      )}
      <span className="add-entry">
        <span className="add-name">{name}</span>
        {children}
      </span>
    </>
  );
}

/** The spot the system view's menu was opened at, which the window adds to. */
export function WhereField({ where }: { where: string }) {
  const t = useT();
  return (
    <div className="field">
      <span>{t("overlays.place.where")}</span>
      <output>{where}</output>
    </div>
  );
}
