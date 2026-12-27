import { useMemo } from "react";
import type { CountryNode } from "../../../generated/CountryNode";
import { empireFlagKey } from "../../../lib/details/fleets";
import { countryIndex } from "../../../lib/empires/ownership";
import { ownerColors } from "../../../lib/visual/ownerColors";
import {
  BORDER_STILLS,
  borderSample,
  type BorderView,
  type SampleEmpire,
} from "../../../map/still/borderSample";
import { StillCanvas } from "../../../map/still/StillCanvas";
import { useT } from "../../../store/app/languageStore";
import { useGalaxyStore } from "../../../store/galaxyStore";
import { useGameDataStore } from "../../../store/gameDataStore";
import { Picture } from "./Picture";
import { useRested } from "./useRested";

const SAMPLES = [
  { view: "near", caption: "entity.country.zoomed_in", alt: "entity.country.border_near" },
  { view: "far", caption: "entity.country.zoomed_out", alt: "entity.country.border_far" },
] as const;

/** The galaxy map's own drawing of `empire`'s border, seen from `view`. */
function BorderSample({
  empire,
  view,
  label,
}: {
  empire: SampleEmpire;
  view: BorderView;
  label: string;
}) {
  const sample = useMemo(() => borderSample(empire, view), [empire, view]);
  return (
    <StillCanvas
      subject={sample}
      mount={BORDER_STILLS[view]}
      className="empire-border"
      label={label}
    />
  );
}

/** What the empire looks like: its flag, its name to type, and its border on the map near and far. */
export function EmpireLookResult({
  country,
  name,
  onRename,
}: {
  /** The empire as it would be with what is chosen. */
  country: CountryNode;
  name: string;
  onRename: (name: string) => void;
}) {
  const t = useT();
  const palette = useGameDataStore((s) => s.mapColors);
  const index = useGalaxyStore((s) => countryIndex(s.countries, country.id));
  const flag = empireFlagKey(country);
  const label = name.trim();
  const empire = useRested(
    useMemo(
      () => ({ label, country, colors: ownerColors(country, index, palette) }),
      [label, country, index, palette],
    ),
  );
  return (
    <div className="look-result">
      <Picture
        pictures={flag === null ? [] : [{ key: flag, framed: false, ring: false }]}
        className="empire-flag"
        alt={t("entity.country.flag")}
      />
      <span
        className="edit-field edit-text empire-name"
        title={t("entity.country.empire_name_hint")}
      >
        <input
          type="text"
          aria-label={t("entity.country.empire_name")}
          value={name}
          onChange={(e) => onRename(e.currentTarget.value)}
        />
        <span className="edit-field-icon" aria-hidden="true">
          ✎
        </span>
      </span>
      <div className="empire-borders">
        {SAMPLES.map(({ view, caption, alt }) => (
          <figure key={view}>
            <BorderSample empire={empire} view={view} label={t(alt)} />
            <figcaption className="muted">{t(caption)}</figcaption>
          </figure>
        ))}
      </div>
    </div>
  );
}
