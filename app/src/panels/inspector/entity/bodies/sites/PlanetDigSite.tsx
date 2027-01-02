import type { PlanetPageDigSite } from "../../../../../generated/PlanetPageDigSite";
import { digSiteLine } from "../../../../../lib/details/digSitePicker";
import { siteLabel } from "../../../../../lib/details/labels";
import { useT } from "../../../../../store/app/languageStore";
import { usePlanetDataStore } from "../../../../../store/bodies/planetDataStore";
import { useNamed } from "../../../../useNamed";
import { Section } from "../../../parts";
import { DIG_SITE_PICKER } from "./DigSitePicker";
import { PickedRow } from "../../picker/PickedRow";
import { EntityPicker } from "../../picker/EntityPicker";
import type { PlanetSectionProps } from "../planetSection";
import { SiteArt } from "./SiteArt";

/**
 * The site's row: its name, its stage and clues, the game's description of its type, and where
 * editable a button to remove it.
 */
function DigSiteRow({
  site,
  onRemove,
}: {
  site: PlanetPageDigSite;
  onRemove: (() => void) | null;
}) {
  const t = useT();
  const named = useNamed([site.kind], siteLabel);
  const type = usePlanetDataStore((s) => s.digSites.get(site.kind));
  const description = type?.description ?? null;
  const name = named(site.kind);
  return (
    <PickedRow
      art={<SiteArt />}
      name={name}
      lines={[
        { className: "l2", text: digSiteLine(site, type?.stages ?? null) },
        ...(description === null ? [] : [{ className: "l3" as const, text: description }]),
      ]}
      remove={
        onRemove === null
          ? null
          : {
              title: site.excavating
                ? t("entity.dig_site.remove_excavating")
                : t("entity.dig_site.remove"),
              label: t("entity.common.remove_named", { name }),
              run: onRemove,
            }
      }
    />
  );
}

/**
 * The planet's archaeological site; where the page offers them, with its remove button, or the picker
 * when it has none, both through the target's adapter.
 */
export function PlanetDigSite({ read, offers }: PlanetSectionProps) {
  const held = read.rows.digSite;
  const { target } = read;
  const editable = offers.digSite;
  const t = useT();
  if (held === null && !editable) return null;
  return (
    <Section id="planet.digSite" title={t("entity.dig_site.title")}>
      {held !== null && (
        <DigSiteRow
          site={held.site}
          onRemove={editable ? () => void target.edits.removeDigSite(held.ref) : null}
        />
      )}
      {held === null && editable && <EntityPicker kind={DIG_SITE_PICKER} target={target} />}
    </Section>
  );
}
