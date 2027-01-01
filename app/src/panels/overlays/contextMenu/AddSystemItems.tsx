import type { StarClassPick } from "../../../store/gameData/generatorStore";
import { SAVED_GROUP, SPECIAL_GROUP } from "../../../lib/addSystemRows";
import { useT } from "../../../store/app/languageStore";
import { useAddSystemStore } from "../../../store/pickers/addSystemStore";
import { useStarBuilderStore } from "../../../store/pickers/starBuilderStore";
import { addRandomSystemAt } from "../../../store/editor/systemAddEdits";
import { ReadLine } from "../../ReadLine";
import { useAddSystemPreview } from "../../useAddSystemPreview";
import { useRegularStar } from "../../starPicker/useMoreStars";
import { useGeneratorData } from "../../useGeneratorData";
import { MenuItem } from "./MenuItem";
import { PickItem } from "./PickCard";
import { Submenu } from "./Submenu";

/** The regular stars, each rolling a system around it. */
export function StarClassItems({
  x,
  y,
  stars,
}: {
  x: number;
  y: number;
  stars: readonly StarClassPick[];
}) {
  const isRegular = useRegularStar("rolled");
  return stars
    .filter((c) => isRegular(c.key))
    .map((c, i) => (
      <PickItem
        key={c.key}
        className={i === 0 ? "menu-item context-menu-separated" : "menu-item"}
        title={c.label}
        summary={c.summary}
        run={() => addRandomSystemAt(x, y, c.key)}
      >
        {c.label}
      </PickItem>
    ));
}

/**
 * The ways to every other system: the window, at the group last used, at the special ones or at My
 * systems, and the builder.
 */
export function MoreSystemsItems({ x, y }: { x: number; y: number }) {
  const t = useT();
  const openWindow = useAddSystemStore((s) => s.openAt);
  const openBuilder = useStarBuilderStore((s) => s.openAt);
  return (
    <>
      <MenuItem className="menu-item context-menu-separated" run={() => openWindow({ x, y })}>
        {t("overlays.menu.more_systems")}
      </MenuItem>
      <MenuItem className="menu-item" run={() => openWindow({ x, y }, SPECIAL_GROUP)}>
        {t("overlays.menu.special")}
      </MenuItem>
      <MenuItem className="menu-item" run={() => openWindow({ x, y }, SAVED_GROUP)}>
        {t("overlays.menu.saved_systems")}
      </MenuItem>
      <MenuItem className="menu-item" run={() => openBuilder({ x, y })}>
        {t("overlays.menu.build_stars")}
      </MenuItem>
    </>
  );
}

/**
 * What "Add system here" offers: any ordinary system, one around a regular star, each with its
 * card once the picks for this save are read, and the ways to every other.
 */
function Rolls({
  x,
  y,
  data: { picks, stars, read, retry },
}: {
  x: number;
  y: number;
  data: ReturnType<typeof useGeneratorData>;
}) {
  const t = useT();
  return (
    <>
      <PickItem
        className="menu-item"
        title={t("overlays.menu.random")}
        hint={t("overlays.menu.random_odds")}
        summary={picks?.random}
        run={() => addRandomSystemAt(x, y)}
      >
        {t("overlays.menu.random")}
      </PickItem>
      <StarClassItems x={x} y={y} stars={stars} />
      {read.kind === "failed" && (
        <ReadLine read={read} waiting="" className="context-menu-note muted" onRetry={retry} />
      )}
      <MoreSystemsItems x={x} y={y} />
    </>
  );
}

/**
 * What the menu on a save's empty space offers for a new system there. A spot the core would
 * refuse keeps the entry, disabled, with the reason under it; the map draws the spawn buffer
 * around the spot while the menu is open.
 */
export function AddSystemItems({
  x,
  y,
  separated = false,
}: {
  x: number;
  y: number;
  /** Ruled off from the entries above it. */
  separated?: boolean;
}) {
  const t = useT();
  const data = useGeneratorData(true);
  const refusal = useAddSystemPreview(x, y);

  return (
    <Submenu
      label={t("overlays.menu.add_system")}
      className={separated ? "context-menu-separated" : undefined}
      hint={refusal?.reason}
      disabled={refusal !== null}
      title={refusal?.reason}
    >
      <Rolls x={x} y={y} data={data} />
    </Submenu>
  );
}
