import type { CountRange } from "../../../../generated/CountRange";
import { blockCountTitle } from "../../../../lib/details/bodyBlocks";
import { PLANET_SIZE_ICON_KEY } from "../../../../lib/details/icons";
import {
  type ResourceRow,
  formatAmount,
  resourceAbbrev,
  resourceLabel,
} from "../../../../lib/details/resources";
import { copiesValue } from "../../../../lib/details/scenarioValues";
import { useT } from "../../../../store/app/languageStore";
import { useNamed } from "../../../useNamed";
import { useTextureUrl } from "../../../useTextureUrl";
import { Icon } from "../../../parts";
import { Hinted, StateValue } from "../../states";

export function Pill({ row }: { row: ResourceRow }) {
  const t = useT();
  const named = useNamed([row.resource], resourceLabel);
  const url = useTextureUrl([row.sprite]);
  return (
    <span
      className="res"
      title={t("system.bodies.pill_title", {
        resource: named(row.resource),
        amount: formatAmount(row.amount),
      })}
    >
      {url ? <img src={url} alt="" /> : <i>{resourceAbbrev(row.resource)}</i>}
      {formatAmount(row.amount)}
    </span>
  );
}

export function Pills({ rows }: { rows: readonly ResourceRow[] }) {
  return (
    <>
      {rows.map((row) => (
        <Pill key={row.resource} row={row} />
      ))}
    </>
  );
}

/** The game's planet-size glyph with the size beside it. */
export function PlanetSize({ size }: { size: string | number }) {
  return (
    <span className="sz">
      <Icon className="gi" keys={[PLANET_SIZE_ICON_KEY]} glyph="◍" />
      {size}
    </span>
  );
}

/** The count at the right of a block's row, rolled where the game draws it, with its sentence in its card. */
export function BlockCount({
  count,
  moon,
  asteroid,
}: {
  count: CountRange;
  moon: boolean;
  asteroid: boolean;
}) {
  const t = useT();
  return (
    <Hinted
      label={t("system.planets.copies")}
      hint={blockCountTitle(count, moon, asteroid)}
      focusable={false}
    >
      <StateValue className="ins-block-count" value={copiesValue(count)} />
    </Hinted>
  );
}
