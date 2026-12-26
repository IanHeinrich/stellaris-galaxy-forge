import { useMemo } from "react";
import type { ScenarioOwners } from "../../generated/ScenarioOwners";
import type { Territory } from "../../generated/Territory";
import { t } from "../../lib/i18n";
import { empireGroups, specialSystemOfCountry } from "../../lib/browserRows";
import { empireFlagKey } from "../../lib/details/fleets";
import { ASSUMED_CLAIM_TITLE, systemsOf, type Ownership } from "../../lib/empires/ownership";
import { toCss } from "../../lib/visual/color";
import { ownerColor } from "../../lib/visual/ownerColors";
import { rowLookups, type EmpireRow } from "../../store/browserRows";
import { useEditorStore } from "../../store/editorStore";
import { useCanEdit } from "../../store/fileSessionStore";
import { useGalaxyStore } from "../../store/galaxyStore";
import { useGameDataStore } from "../../store/gameDataStore";
import { useInspectorStore } from "../../store/inspectorStore";
import { useT, useTextMemo } from "../../store/app/languageStore";
import { useOwnership } from "../../store/empires/ownership";
import { Emblem } from "../Emblem";
import { Chip, SourceChip } from "../parts";
import { useCollapse } from "./collapse";
import { Action, Eye, Group, NoAction, Row } from "./rows";

function EmpireLine({
  row,
  station,
  territory,
  ownership,
  editable,
}: {
  row: EmpireRow;
  station: number | null;
  territory: Territory | undefined;
  ownership: Ownership;
  /** Whether the row opens the empire's page to edit it: a save's empire. */
  editable: boolean;
}) {
  const t = useT();
  const hidden = useGalaxyStore((s) => s.hiddenCountries.has(row.id));
  const toggleCountryHidden = useGalaxyStore((s) => s.toggleCountryHidden);
  const systems = useGalaxyStore((s) => s.systems);
  const systemName = useGalaxyStore((s) => s.systemName);
  const mapColors = useGameDataStore((s) => s.mapColors);
  const setSelection = useEditorStore((s) => s.setSelection);
  const fitSelection = useEditorStore((s) => s.fitSelection);
  const panTo = useEditorStore((s) => s.panTo);
  const openPage = useInspectorStore((s) => s.openPage);
  const color = toCss(
    ownership.table.get(row.id)?.colors.outline ??
      ownerColor(row.country ?? undefined, row.index, mapColors),
  );
  const target = row.capital ?? station;
  const openEmpirePage = (id: number) => {
    const node = target === null ? undefined : systems.get(target);
    if (node) panTo(node.x, node.y);
    openPage({ ref: { kind: "country", id }, label: row.name });
  };
  const title =
    target === null
      ? t("browser.empires.holds_none", { name: row.name })
      : row.capital === null
        ? t("browser.empires.at_system", { system: systemName(target) })
        : row.country === null
          ? t("browser.empires.go_clan_home")
          : row.country.capital_system === null
            ? t("browser.empires.no_capital")
            : t("browser.empires.go_capital");
  const country = editable ? row.country : null;
  return (
    <Row
      lead={
        <>
          <Eye
            on={!hidden}
            label={t(hidden ? "browser.empires.show" : "browser.empires.hide", { name: row.name })}
            onToggle={() => toggleCountryHidden(row.id)}
          />
          <Emblem flagKey={empireFlagKey(row.country ?? undefined)} color={color} />
          {territory?.tier === "day_one" && (
            <Chip src title={t("browser.empires.day_one_title")}>
              {t("browser.empires.day_one")}
            </Chip>
          )}
          {territory?.assumed && (
            <Chip warn title={t(ASSUMED_CLAIM_TITLE)}>
              {t("browser.empires.assumed")}
            </Chip>
          )}
          {territory && (
            <SourceChip
              source={territory.tier === "day_one" ? "scripts" : "initializers"}
              title={t(
                territory.tier === "day_one"
                  ? "browser.empires.source_day_one"
                  : "browser.empires.source_initializers",
              )}
            />
          )}
        </>
      }
      name={row.name}
      title={country === null ? title : t("browser.empires.open_page", { name: row.name })}
      subline={row.subline}
      count={row.systemCount}
      onName={
        country !== null
          ? () => openEmpirePage(country.id)
          : target === null
            ? null
            : () => {
                const node = systems.get(target);
                if (node) panTo(node.x, node.y);
              }
      }
      actions={
        <>
          {country !== null && (
            <Action
              glyph="✎"
              label={t("browser.empires.open_page", { name: row.name })}
              onClick={() => openEmpirePage(country.id)}
              persistent
            />
          )}
          {row.systemCount === 0 ? (
            <NoAction />
          ) : (
            <Action
              glyph="⊙"
              label={t("browser.empires.select_fit", {
                n: row.systemCount,
                name: row.name,
              })}
              onClick={() =>
                void setSelection(systemsOf(ownership.owners, row.id), "replace").then(() =>
                  fitSelection(),
                )
              }
            />
          )}
        </>
      }
    />
  );
}

/**
 * Every country in the save but the enclaves, grouped by type. A row goes to its capital, or
 * to the middle of its territory; one that holds no systems goes to the special system its
 * station or fleet stands in. A scenario lists the territories its scripts hand out instead.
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
  const summary = scenarioOwners ? territorySummary(scenarioOwners) : null;

  if (groups.length === 0) return <div className="muted">{emptyText(scripted, ready)}</div>;
  return (
    <div className="browser">
      {scripted && <div className="browser-note src">{t("browser.empires.territory_note")}</div>}
      {groups.map((group) => (
        <Group
          key={group.key}
          label={group.label}
          count={group.rows.length}
          open={!collapse.collapsed(group.key, group.key === "other")}
          onToggle={() => collapse.toggle(group.key)}
        >
          {group.rows.map((row) => (
            <EmpireLine
              key={row.id}
              row={row}
              station={stations.get(row.id) ?? null}
              territory={territories.get(row.id)}
              ownership={ownership}
              editable={mapColors}
            />
          ))}
        </Group>
      ))}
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
