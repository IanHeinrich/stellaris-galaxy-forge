import { memo } from "react";
import { specialMarks } from "../../lib/addSystem";
import { eachStarKeys } from "../../lib/details/starBody";
import {
  browserKey,
  browserLabel,
  type BrowserEntry,
} from "../../lib/initializer/initializerBrowser";
import { t } from "../../lib/i18n";
import { useGameDataStore } from "../../store/gameDataStore";
import { useT } from "../../store/app/languageStore";
import { useInitializerBrowserStore } from "../../store/pickers/initializerBrowserStore";
import { SpecialTags } from "../addSystem/AddRow";
import { StarsIcon, SystemIcon } from "../addSystem/SystemIcon";
import { PinStar } from "../specialPicker/Pin";
import { entryFacts } from "./entryFacts";

/** The row's star; a plain one where the game draws the class or the whole system. */
function RowIcon({ entry }: { entry: BrowserEntry | null }) {
  const key = entry?.kind === "initializer" ? entry.view.class : null;
  const view = useGameDataStore((s) => (key === null ? undefined : s.starClasses.get(key)));
  if (entry !== null && entry.special !== null) return <SystemIcon entry={entry.special} />;
  if (view === undefined) return <span className="as-icon muted">★</span>;
  return <StarsIcon view={view} stars={eachStarKeys(view)} />;
}

/** Whether the map has all of a special system there can be. */
function allPlaced({ special }: BrowserEntry): boolean {
  if (special === null) return false;
  const owner = special.kind === "layout" ? special.pick.layout : special.pick.cluster;
  return specialMarks(owner, special.pick.summary, "script").inGalaxy;
}

/**
 * One row, `null` standing for a random system. It is drawn again only when what it shows changes,
 * as the highlight runs down hundreds of them.
 */
export const Row = memo(function Row({
  entry,
  used,
  current,
}: {
  entry: BrowserEntry | null;
  used: number;
  current: boolean;
}) {
  useT();
  const key = entry === null ? null : browserKey(entry);
  const name = entry === null ? t("overlays.menu.random") : browserLabel(entry);
  const facts = entry === null ? [t("overlays.menu.random_at_start")] : entryFacts(entry);
  const pinned = useInitializerBrowserStore((s) => key !== null && s.pinned.includes(key));
  const isDefault = useInitializerBrowserStore((s) => s.defaultKey === key);
  const togglePin = useInitializerBrowserStore((s) => s.togglePin);
  return (
    <>
      <RowIcon entry={entry} />
      <span className="as-name">
        {name}
        <span className="muted as-facts">{facts.join(" · ")}</span>
      </span>
      <span className="as-tags">
        {current && <span className="as-tag ib-current">{t("fields.initializers.current")}</span>}
        {isDefault && <span className="as-tag">{t("fields.initializers.default")}</span>}
        {used > 0 && (
          <span
            className={entry !== null && !current && allPlaced(entry) ? "as-tag warn" : "as-tag"}
          >
            {t("fields.initializers.on_map", { count: used })}
          </span>
        )}
        {entry?.special && <SpecialTags entry={entry.special} how="script" />}
      </span>
      {key !== null && <PinStar name={name} pinned={pinned} onToggle={() => togglePin(key)} />}
    </>
  );
});
