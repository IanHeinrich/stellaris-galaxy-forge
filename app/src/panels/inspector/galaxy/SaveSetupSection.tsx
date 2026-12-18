import type { GalaxySettings } from "../../../generated/GalaxySettings";
import { crisisTypeKey } from "../../../lib/openRows";
import { useGameDataStore } from "../../../store/gameDataStore";
import { useT } from "../../../store/languageStore";
import { useNamed } from "../../useNamed";
import { Properties, PropertyRow, Section } from "../parts";
import { settingRows } from "./saveSetup";

/** The settings a save was started with that the game keeps reading, read-only. */
export function SaveSetupSection({ settings }: { settings: GalaxySettings }) {
  const t = useT();
  const names = useGameDataStore((s) => s.names);
  useNamed(settings.crisis_type === null ? [] : [crisisTypeKey(settings.crisis_type)]);
  const rows = settingRows(settings, names);
  if (rows.length === 0) return null;
  return (
    <Section id="galaxy.settings" title={t("galaxy.setup.title")}>
      <Properties>
        {rows.map(([label, value]) => (
          <PropertyRow key={label} label={t(label)}>
            {value}
          </PropertyRow>
        ))}
      </Properties>
    </Section>
  );
}
