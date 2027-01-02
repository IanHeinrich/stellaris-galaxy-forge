import { useRef, type CSSProperties } from "react";
import type { Territory } from "../../generated/Territory";
import { empireFlagKey } from "../../lib/details/fleets";
import { ASSUMED_CLAIM_TITLE, systemsOf, type Ownership } from "../../lib/empires/ownership";
import { valueOf } from "../../lib/read";
import { toCss } from "../../lib/visual/color";
import { ownerColor } from "../../lib/visual/ownerColors";
import { useT } from "../../store/app/languageStore";
import type { EmpireRow } from "../../store/browserRows";
import { useEditorStore } from "../../store/editorStore";
import { useGalaxyStore } from "../../store/galaxyStore";
import { hasGameData, useGameDataStore } from "../../store/gameDataStore";
import { useInspectorStore } from "../../store/inspectorStore";
import { usePage } from "../../store/pages/usePage";
import { Emblem } from "../Emblem";
import { Chip, Icon, SourceChip } from "../parts";
import { useSeen } from "../useSeen";
import { Action, Eye } from "./rows";
import "./empireBanner.css";

/**
 * An empire as a strip in its map colour: its flag, name, capital and size, and for a save's
 * empire its ethics and ruler. The whole strip opens the empire's page, or goes to where a
 * scenario's territory stands.
 */
export function EmpireBanner({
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
  /** Whether the strip opens the empire's page to edit it: a save's empire. */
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
  const open =
    country !== null
      ? () => openEmpirePage(country.id)
      : target === null
        ? null
        : () => {
            const node = systems.get(target);
            if (node) panTo(node.x, node.y);
          };
  const opens = country !== null ? t("browser.empires.open_page", { name: row.name }) : undefined;
  return (
    <div
      className={hidden ? "empire-banner hidden-empire" : "empire-banner"}
      style={{ "--empire": color } as CSSProperties}
      // The name's button is how the keyboard reaches this; its click bubbles up to here.
      onClick={open === null ? undefined : () => open()}
    >
      <Emblem flagKey={empireFlagKey(row.country ?? undefined)} color={color} />
      <div className="empire-banner-text">
        <button
          type="button"
          className="empire-banner-name"
          aria-label={opens}
          title={opens ?? title}
          disabled={open === null}
        >
          {row.name}
        </button>
        <span className="empire-banner-sub">{row.subline}</span>
        {territory && <TerritoryChips territory={territory} />}
      </div>
      {country !== null && <EmpireArt country={country.id} />}
      <span className="empire-banner-actions" onClick={(e) => e.stopPropagation()}>
        {row.systemCount > 0 && (
          <Action
            glyph="⊙"
            label={t("browser.empires.select_fit", { n: row.systemCount, name: row.name })}
            onClick={() =>
              void setSelection(systemsOf(ownership.owners, row.id), "replace").then(() =>
                fitSelection(),
              )
            }
          />
        )}
        <Eye
          on={!hidden}
          label={t(hidden ? "browser.empires.show" : "browser.empires.hide", { name: row.name })}
          onToggle={() => toggleCountryHidden(row.id)}
        />
      </span>
    </div>
  );
}

/** How a scenario's scripts hand the territory out. */
function TerritoryChips({ territory }: { territory: Territory }) {
  const t = useT();
  const dayOne = territory.tier === "day_one";
  return (
    <span className="empire-banner-chips">
      {dayOne && (
        <Chip src title={t("browser.empires.day_one_title")}>
          {t("browser.empires.day_one")}
        </Chip>
      )}
      {territory.assumed && (
        <Chip warn title={t(ASSUMED_CLAIM_TITLE)}>
          {t("browser.empires.assumed")}
        </Chip>
      )}
      <SourceChip
        source={dayOne ? "scripts" : "initializers"}
        title={t(dayOne ? "browser.empires.source_day_one" : "browser.empires.source_initializers")}
      />
    </span>
  );
}

/** A save empire's ethics and its ruler's portrait, read once the strip scrolls into view. */
function EmpireArt({ country }: { country: number }) {
  const ref = useRef<HTMLSpanElement>(null);
  const ready = useGameDataStore(hasGameData);
  const wanted = useSeen(ref, true) && ready;
  const government = usePage("government", country, wanted);
  const leaders = usePage("leaders", country, wanted);
  const defs = useGameDataStore((s) => s.ethics);
  const ethics = valueOf(government)?.held.ethics ?? [];
  const ruler = valueOf(leaders)?.find((each) => each.ruler);
  return (
    <span ref={ref} className="empire-banner-art">
      <span className="empire-banner-ethics">
        {ethics.map((key) => {
          const def = defs.get(key);
          return def?.icon == null ? null : <Icon key={key} keys={[def.icon]} title={def.name} />;
        })}
      </span>
      <span className="empire-banner-ruler">{ruler?.face && <Icon keys={[ruler.face.key]} />}</span>
    </span>
  );
}
