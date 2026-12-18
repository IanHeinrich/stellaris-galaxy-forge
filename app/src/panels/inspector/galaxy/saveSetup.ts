import type { GalaxySettings } from "../../../generated/GalaxySettings";
import type { MessageKey } from "../../../lib/i18n";
import type { Names } from "../../../lib/names";
import { countText, crisisTypeName, START_YEAR, timesText } from "../../../lib/openRows";

export const KALEIDOSCOPE_VALUE: MessageKey = "galaxy.settings.kaleidoscope_value";
export const KALEIDOSCOPE_TITLE: MessageKey = "galaxy.settings.kaleidoscope_title";

function year(n: number | null): string | null {
  return n === null ? null : String(START_YEAR + n);
}

/** Early, mid and late as one value, or nothing unless the save writes all three. */
function byStage(values: ReadonlyArray<string | null>): string | null {
  return values.every((v) => v !== null) ? values.join(" · ") : null;
}

/** The label and value of each setting the save writes, in the setup screen's order. */
export function settingRows(s: GalaxySettings, names: Names): Array<[MessageKey, string]> {
  const crisis = [
    s.crisis_type === null ? null : crisisTypeName(s.crisis_type, names),
    timesText(s.crises),
  ]
    .filter((part) => part !== null)
    .join(" · ");
  const rows: Array<[MessageKey, string | null]> = [
    ["galaxy.settings.crisis", crisis === "" ? null : crisis],
    ["galaxy.settings.mid_game_year", year(s.mid_game_start)],
    ["galaxy.settings.end_game_year", year(s.end_game_start)],
    ["galaxy.settings.victory_year", year(s.victory_year)],
    [
      "galaxy.settings.storm_chance",
      byStage([
        timesText(s.cosmic_storm_early_game_spawn_chance_scale),
        timesText(s.cosmic_storm_mid_game_spawn_chance_scale),
        timesText(s.cosmic_storm_late_game_spawn_chance_scale),
      ]),
    ],
    [
      "galaxy.settings.storm_cap",
      byStage([
        countText(s.cosmic_storm_early_game_spawn_max_cap),
        countText(s.cosmic_storm_mid_game_spawn_max_cap),
        countText(s.cosmic_storm_late_game_spawn_max_cap),
      ]),
    ],
    ["galaxy.settings.storm_cooldown", timesText(s.cosmic_storm_spawn_cooldown_scale)],
    ["galaxy.settings.storm_devastation", timesText(s.cosmic_storm_devastation)],
    ["galaxy.settings.voidworm_scaling", timesText(s.voidworms_scaling)],
    ["galaxy.settings.cutholoid_scaling", timesText(s.cutholoids_scaling)],
    ["galaxy.settings.fallen_empire_strength", timesText(s.fallen_empire_strength_scale)],
  ];
  return rows.filter((row): row is [MessageKey, string] => row[1] !== null);
}
