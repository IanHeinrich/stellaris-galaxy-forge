import type { ReactNode } from "react";
import { useT } from "../../store/app/languageStore";
import { PickerField } from "../EditField";
import type { IconPickerItem } from "../IconPicker";
import { Icon } from "../parts";
import "./addWindows.css";

/** A row of a window that adds something to a system: its picture or an empty square, its name and the lines under it. */
export function AddRow({
  portrait,
  name,
  end,
  children,
}: {
  /** The texture key of its picture. */
  portrait: string | null;
  name: string;
  /** Said at the row's right edge. */
  end?: string;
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
      {end !== undefined && <span className="add-place muted">{end}</span>}
    </>
  );
}

/** Where in the system the window adds, chosen among `spots`; their words alone where there is one. */
export function WherePicker({
  spots,
  current,
  onPick,
}: {
  spots: readonly IconPickerItem[];
  current: string;
  onPick: (key: string) => void;
}) {
  const t = useT();
  const shown = spots.find(({ key }) => key === current);
  if (shown === undefined) return null;
  if (spots.length === 1) return <WhereField where={shown.label} />;
  return (
    <div className="field">
      <span>{t("overlays.place.where")}</span>
      <PickerField
        label={t("overlays.place.where")}
        current={shown}
        items={spots}
        onPick={onPick}
      />
    </div>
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
