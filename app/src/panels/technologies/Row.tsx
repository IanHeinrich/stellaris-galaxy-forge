import { memo } from "react";
import {
  rowLine,
  statusText,
  type ListedTechnology,
  type TechnologyRow,
} from "../../lib/technologies/technologies";
import { useT } from "../../store/app/languageStore";
import { Icon } from "../parts";

/** A technology's icon, in the size of `className`. */
export function TechnologyIcon({
  def,
  className = "tech-icon",
}: {
  def: TechnologyRow["def"];
  className?: string;
}) {
  return <Icon className={className} keys={def.icon === null ? [] : [def.icon]} lazy />;
}

/** One technology in the list: its name over why it is listed, its tier, and how it stands. */
export const Row = memo(function Row({ row }: { row: ListedTechnology }) {
  const t = useT();
  const { def, standing } = row;
  return (
    <>
      <TechnologyIcon def={def} />
      <span className="tech-names">
        <span className="tech-name">{def.name}</span>
        <span className="muted tech-line">{rowLine(row)}</span>
      </span>
      <span className="muted tech-tier">{t("technologies.list.tier", { tier: def.tier })}</span>
      <span className={`tech-status ${standing?.status ?? ""}`}>{statusText(row)}</span>
    </>
  );
});
