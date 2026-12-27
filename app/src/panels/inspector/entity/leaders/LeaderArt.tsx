import { useGameDataStore } from "../../../../store/gameDataStore";
import { Icon } from "../../../parts";
import { useTextureFailed } from "../../../useTextureUrl";

/** A leader's portrait, asked for once it scrolls into view, else the icon of their class. */
export function LeaderArt({
  face,
  leaderClass,
  className,
}: {
  /** The portrait's texture key. */
  face: string | undefined;
  leaderClass: string;
  /** How the portrait is drawn. */
  className?: string;
}) {
  const classes = useGameDataStore((s) => s.leaderClasses);
  const missing = useTextureFailed(face ?? "");
  if (face !== undefined && !missing) return <Icon className={className} keys={[face]} lazy />;
  const icon = classes.get(leaderClass)?.icon;
  return <Icon keys={icon == null ? [] : [icon]} lazy />;
}
