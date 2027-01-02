import { useMemo, useState } from "react";
import type { ScenarioOwners } from "../../generated/ScenarioOwners";
import { t } from "../../lib/i18n";
import { empireGroups, specialSystemOfCountry } from "../../lib/browserRows";
import { searchText } from "../../lib/text";
import { rowLookups, type EmpireRow } from "../../store/browserRows";
import { useCanEdit } from "../../store/fileSessionStore";
import { useGalaxyStore } from "../../store/galaxyStore";
import { useGameDataStore } from "../../store/gameDataStore";
import { useT, useTextMemo } from "../../store/app/languageStore";
import { useOwnership } from "../../store/empires/ownership";
import { useCollapse } from "./collapse";
import { FILTER_MIN, FilterField } from "../parts";
import { EmpireBanner } from "./EmpireBanner";
import { Group } from "./rows";

/**
 * Every country in the save but the enclaves, the player's own first and the rest grouped by
 * type. A scenario lists the territories its scripts hand out instead.
 */
export function Empires() {
  const t = useT();
  const scripted = useCanEdit("scripted_owners");
  const mapColors = useCanEdit("map_colors");
  const ready = useGameDataStore((s) => s.status === "ready");
  const countries = useGalaxyStore((s) => s.countries);
  const systems = useGalaxyStore((s) => s.systems);
  const countryTypes = useGameDataStore((s) => s.countryTypes);
  const special = useGameDataStore((s) => s.special);
  const scenarioOwners = useGameDataStore((s) => s.scenarioOwners);
  const names = useGameDataStore((s) => s.names);
  const ownership = useOwnership();
  const collapse = useCollapse("empires");
  const groups = useTextMemo(
    () => empireGroups(countries, countryTypes, rowLookups(systems, names), ownership),
    [countries, countryTypes, systems, names, ownership],
  );
  const stations = useMemo(() => specialSystemOfCountry(special), [special]);
  const territories = useMemo(
    () => new Map(scenarioOwners?.territories.map((t) => [t.country.id, t]) ?? []),
    [scenarioOwners],
  );
  const player = useGalaxyStore((s) => s.galaxy?.player_country ?? null);
  const [query, setQuery] = useState("");
  const summary = scenarioOwners ? territorySummary(scenarioOwners) : null;

  if (groups.length === 0) return <div className="muted">{emptyText(scripted, ready)}</div>;
  const all = groups.flatMap((group) => group.rows);
  const own = all.find((row) => row.id === player);
  const needle = searchText(query.trim());
  const listed = (row: EmpireRow) =>
    searchText(`${row.name}\n${row.subline}`).includes(needle) && (needle !== "" || row !== own);
  const banner = (row: EmpireRow) => (
    <EmpireBanner
      key={row.id}
      row={row}
      station={stations.get(row.id) ?? null}
      territory={territories.get(row.id)}
      ownership={ownership}
      editable={mapColors}
    />
  );
  const shown = groups
    .map((group) => ({ ...group, rows: group.rows.filter(listed) }))
    .filter((group) => group.rows.length > 0);
  return (
    <div className="browser">
      {scripted && <div className="browser-note src">{t("browser.empires.territory_note")}</div>}
      {all.length >= FILTER_MIN && (
        <FilterField label={t("browser.empires.filter")} value={query} onChange={setQuery} />
      )}
      {own !== undefined && needle === "" && (
        <div className="browser-group">
          <div className="empire-own">{t("browser.empires.own")}</div>
          {banner(own)}
        </div>
      )}
      {shown.map((group) => (
        <Group
          key={group.key}
          label={group.label}
          count={group.rows.length}
          open={needle !== "" || !collapse.collapsed(group.key, group.key === "other")}
          onToggle={() => collapse.toggle(group.key)}
        >
          {group.rows.map(banner)}
        </Group>
      ))}
      {needle !== "" && shown.length === 0 && (
        <div className="muted">{t("browser.dialog.no_matches")}</div>
      )}
      {scripted && summary !== null && <div className="browser-note">{summary}</div>}
    </div>
  );
}

/** How many of a scenario's territories were claimed on day one or rest on an assumed condition. */
function territorySummary(owners: ScenarioOwners): string | null {
  const parts: string[] = [];
  if (owners.day_one_systems > 0) {
    parts.push(t("browser.empires.claimed_day_one", { n: owners.day_one_systems }));
  }
  if (owners.assumed_systems > 0) {
    parts.push(t("browser.empires.assumed_count", { n: owners.assumed_systems }));
  }
  return parts.length === 0 ? null : parts.join(" · ");
}

/** Why the list is empty: a save with no empires, a scenario with no scripted owners, or no game data. */
function emptyText(scripted: boolean, ready: boolean): string {
  if (!scripted) return t("browser.empires.none");
  return t(ready ? "browser.empires.territory_none" : "browser.empires.territory_needs_game_data");
}
