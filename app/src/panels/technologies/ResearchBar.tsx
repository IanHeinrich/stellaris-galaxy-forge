import type { ResearchArea } from "../../generated/ResearchArea";
import { thousands } from "../../lib/text";
import { useT } from "../../store/app/languageStore";
import "./technologies.css";

/**
 * How far along a technology is, against what it costs before the galaxy's settings and the
 * empire's size change that; its points alone where the cost isn't known.
 */
export function ResearchBar({
  area,
  progress,
  cost,
}: {
  area: ResearchArea;
  progress: number;
  cost: number | null;
}) {
  const t = useT();
  const points = Math.floor(progress);
  if (cost === null || cost <= 0) {
    return (
      <span className="muted">
        {t("technologies.now.points", { n: points, count: thousands(points) })}
      </span>
    );
  }
  return (
    <span
      className={`tech-bar ${area}`}
      title={t("technologies.now.of_base", { points: thousands(points), cost: thousands(cost) })}
    >
      <span style={{ width: `${Math.min(100, (progress / cost) * 100)}%` }} />
    </span>
  );
}
