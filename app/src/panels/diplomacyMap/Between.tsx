import type { PairView } from "../../generated/PairView";
import { BAND_NAMES, PACT_NAMES, signed } from "../../lib/empires/diplomacy";
import { GRID_TIES, type GridTie } from "../../lib/empires/standings";
import { useT } from "../../store/app/languageStore";
import { useCountryLabel } from "../../store/browserRows";
import { Icon } from "../parts";
import "./map.css";

/** The game's icon for what ties two empires. */
export function TieIcon({ tie }: { tie: GridTie }) {
  const { icon, glyph } = GRID_TIES[tie];
  return <Icon className="dip-tie-icon" keys={icon} glyph={glyph} />;
}

/** All there is between the two empires of a square, in words. */
export function Said({
  country,
  other,
  pair,
}: {
  country: number;
  other: number;
  pair: PairView | null;
}) {
  const t = useT();
  const a = useCountryLabel(country);
  const b = useCountryLabel(other);
  const name = t("diplomacy.grid.between", { a, b });
  if (pair === null) {
    return (
      <>
        {name} <span className="muted">{t("diplomacy.map.not_met")}</span>
      </>
    );
  }
  const { relations, level, tie, at_war, truce, pacts } = pair;
  const year = truce?.ends?.split(".")[0];
  const ties = [
    at_war && t("diplomacy.tie.at_war"),
    tie === "overlord" && t("diplomacy.grid.subject_of", { a, b }),
    tie === "subject" && t("diplomacy.grid.subject_of", { a: b, b: a }),
    tie === "fellow_subject" && t("diplomacy.grid.fellow_subjects"),
    (tie === "federation" || pacts.includes("alliance")) && t("diplomacy.grid.same_federation"),
    truce !== undefined &&
      (year === undefined ? t("diplomacy.tie.truce_open") : t("diplomacy.tie.truce", { year })),
    ...pacts
      .filter((pact) => pact !== "alliance" && pact !== "embassy")
      .map((pact) => t(PACT_NAMES[pact])),
  ].filter((each) => each !== false);
  return (
    <>
      {relations === undefined || level === undefined
        ? name
        : t("diplomacy.relations.named", {
            name,
            band: t(BAND_NAMES[relations]),
            value: signed(level),
          })}
      {ties.length > 0 && <span className="muted"> · {ties.join(" · ")}</span>}
    </>
  );
}
