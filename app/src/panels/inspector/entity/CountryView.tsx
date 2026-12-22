import { useState } from "react";
import { FlagsBlock } from "../flags/FlagsBlock";
import type { CountryNode } from "../../../generated/CountryNode";
import type { EmpireFlag } from "../../../generated/EmpireFlag";
import type { FlagRef } from "../../../generated/FlagRef";
import type { MapColorPair } from "../../../generated/MapColorPair";
import { empireFlagKey } from "../../../lib/details/fleets";
import {
  backgroundItem,
  emblemGroups,
  emblemItem,
  empireFlag,
  FLAG_NEEDS_GAME_DATA,
  flagMods,
  paletteLines,
  paletteSwatch,
  sameFlag,
} from "../../../lib/flags";
import { governmentLabel } from "../../../lib/government";
import { readableKey, templateName } from "../../../lib/names";
import type { MessageKey } from "../../../lib/i18n";
import { useCanEdit } from "../../../store/fileSessionStore";
import { useGalaxyStore } from "../../../store/galaxyStore";
import { useGameDataStore } from "../../../store/gameDataStore";
import { useT } from "../../../store/languageStore";
import { openSystem } from "../../../store/commands";
import { useInspectorStore, type Entry } from "../../../store/inspectorStore";
import {
  EditBlock,
  EditKey,
  EditNote,
  EditRow,
  SwatchField,
  TextField,
  ToggleField,
  type Swatch,
} from "../../EditField";
import { TilePicker, type TileGroup, type TileItem } from "../../TilePicker";
import { useApplyOp } from "../../useApplyOp";
import { useNamed } from "../../useNamed";
import { useOwnerCss } from "../ownerCss";
import { Icon } from "../../parts";
import { LinkRow, Properties, PropertyRow } from "../parts";
import { EntityView } from "./EntityView";
import { GovernmentBlock } from "./GovernmentBlock";
import { LeadersBlock } from "./LeadersBlock";
import { MapKnowledgeBlock } from "./MapKnowledgeBlock";
import { PreFtlBlock } from "./PreFtlBlock";
import { PrecursorBlock } from "./PrecursorBlock";
import { StoredResourcesBlock } from "./StoredResourcesBlock";
import "./entity.css";
import { useGovernment } from "./useEntity";

export const MAP_COLORS_NEED_4_5: MessageKey = "entity.country.map_colors_need_4_5";
export const INDEPENDENT_MAP_COLOUR: MessageKey = "entity.country.independent_map_colour";
export const FLAG_UNREADABLE: MessageKey = "entity.country.flag_unreadable";

/** What a disabled picker shows in place of a choice. */
const noTile = (label: string): TileItem => ({ key: "", label, textures: [] });
const noColor = (label: string): Swatch => ({ key: "", label });

/** Which of the flag's tile panels is open; one at a time. */
type FlagPanel = "emblem" | "background" | null;

/** The flag the fields edit with the background it sits on, or the reason they cannot edit one. */
function editableFlag(
  country: CountryNode,
  hasParts: boolean,
): { flag: EmpireFlag; background: FlagRef } | { reason: MessageKey } {
  const flag = empireFlag(country);
  const background = country.flag_background;
  if (flag === null || !background) return { reason: FLAG_UNREADABLE };
  if (!hasParts) return { reason: FLAG_NEEDS_GAME_DATA };
  return { flag, background };
}

/** A save empire's flag: its emblem, its background and its two colours. */
function FlagFields({ country }: { country: CountryNode }) {
  const t = useT();
  const applyOp = useApplyOp();
  const [panel, setPanel] = useState<FlagPanel>(null);
  const parts = useGameDataStore((s) => s.flagParts);
  const palette = useGameDataStore((s) => s.mapColors);
  const source = useGameDataStore((s) => s.mapColorSource);
  const editable = editableFlag(country, parts.emblems.length + parts.backgrounds.length > 0);
  const ready = "flag" in editable ? editable : null;
  const reason = "reason" in editable ? t(editable.reason) : undefined;
  const none = t("entity.country.none");
  const set = (change: Partial<EmpireFlag>) => {
    if (ready === null) return;
    const next = { ...ready.flag, ...change };
    if (!sameFlag(next, ready.flag)) {
      applyOp({ type: "SetEmpireFlag", country: country.id, flag: next });
    }
  };
  const openPanel = (which: FlagPanel) => (open: boolean) => setPanel(open ? which : null);
  const backgrounds: TileGroup[] =
    ready === null
      ? []
      : [
          {
            key: "backgrounds",
            label: t("entity.country.backgrounds"),
            items: parts.backgrounds.map((f) =>
              backgroundItem(f.file, ready.background, country.colors),
            ),
          },
        ];
  const swatches = [...palette.keys()].map((name) => paletteSwatch(name, palette, "flag"));
  return (
    <EditBlock title={t("entity.country.flag")}>
      <TilePicker
        label={t("entity.country.emblem")}
        sends="SetEmpireFlag"
        title={t("entity.country.emblem_hint")}
        disabledReason={reason}
        current={
          ready === null ? noTile(none) : emblemItem(ready.flag.icon_category, ready.flag.icon_file)
        }
        groups={ready === null ? [] : emblemGroups(parts)}
        open={panel === "emblem"}
        onOpenChange={openPanel("emblem")}
        onPick={(key) => {
          const [icon_category, icon_file] = key.split("/");
          set({ icon_category, icon_file });
        }}
      />
      <TilePicker
        label={t("entity.country.background")}
        sends="SetEmpireFlag"
        title={t("entity.country.background_hint")}
        disabledReason={reason}
        current={
          ready === null
            ? noTile(none)
            : backgroundItem(ready.flag.background, ready.background, country.colors)
        }
        groups={backgrounds}
        open={panel === "background"}
        onOpenChange={openPanel("background")}
        onPick={(file) => set({ background: file })}
      />
      <EditRow label={t("entity.country.primary")}>
        <SwatchField
          label={t("entity.country.primary")}
          sends="SetEmpireFlag"
          title={t("entity.country.primary_hint")}
          disabledReason={reason}
          current={
            ready === null ? noColor(none) : paletteSwatch(ready.flag.primary, palette, "flag")
          }
          swatches={swatches}
          onOpen={() => setPanel(null)}
          onPick={(primary) => set({ primary })}
        />
      </EditRow>
      <EditRow label={t("entity.country.secondary")}>
        <SwatchField
          label={t("entity.country.secondary")}
          sends="SetEmpireFlag"
          title={t("entity.country.secondary_hint")}
          disabledReason={reason}
          current={
            ready === null ? noColor(none) : paletteSwatch(ready.flag.secondary, palette, "flag")
          }
          swatches={swatches}
          onOpen={() => setPanel(null)}
          onPick={(secondary) => set({ secondary })}
        />
      </EditRow>
      {ready === null ? (
        <EditNote>{reason}</EditNote>
      ) : (
        <>
          {flagMods(ready.flag, parts).map((mod) => (
            <EditNote key={mod}>{t("entity.country.flag_needs_mod", { mod })}</EditNote>
          ))}
          {paletteLines(palette, source).map((line) => (
            <EditNote key={line}>{line}</EditNote>
          ))}
        </>
      )}
    </EditBlock>
  );
}

/** A save empire's map border and fill, or its flag colours in their place. */
function MapColorFields({ country }: { country: CountryNode }) {
  const t = useT();
  const applyOp = useApplyOp();
  const palette = useGameDataStore((s) => s.mapColors);
  const source = useGameDataStore((s) => s.mapColorSource);
  const reason = country.has_map_colors ? undefined : t(MAP_COLORS_NEED_4_5);
  const none = t("entity.country.none");
  const on = country.use_map_color;
  const border = country.painted_border ?? "";
  const fill = country.painted_fill ?? "";
  const set = (colors: MapColorPair | null) =>
    applyOp({ type: "SetEmpireMapColors", country: country.id, colors });
  const pick = (pair: MapColorPair) => {
    if (pair.border !== border || pair.fill !== fill) set(pair);
  };
  const swatch = (name: string) =>
    reason === undefined ? paletteSwatch(name, palette, "map") : noColor(none);
  const swatches = [...palette.keys()].map((name) => paletteSwatch(name, palette, "map"));
  return (
    <EditBlock title={t("entity.country.map_colours")}>
      {reason === undefined && (
        <ToggleField
          label={t(INDEPENDENT_MAP_COLOUR)}
          sends="SetEmpireMapColors"
          title={t("entity.country.independent_hint")}
          checked={on}
          onChange={(independent) => set(independent ? { border, fill } : null)}
        />
      )}
      {on || reason !== undefined ? (
        <>
          <EditRow label={t("entity.country.border")}>
            <SwatchField
              label={t("entity.country.border")}
              sends="SetEmpireMapColors"
              title={t("entity.country.border_hint")}
              disabledReason={reason}
              current={swatch(border)}
              swatches={swatches}
              onPick={(name) => pick({ border: name, fill })}
            />
          </EditRow>
          <EditRow label={t("entity.country.fill")}>
            <SwatchField
              label={t("entity.country.fill")}
              sends="SetEmpireMapColors"
              title={t("entity.country.fill_hint")}
              disabledReason={reason}
              current={swatch(fill)}
              swatches={swatches}
              onPick={(name) => pick({ border, fill: name })}
            />
          </EditRow>
        </>
      ) : (
        <>
          <EditRow label={t("entity.country.border")}>
            <FlagColourText swatch={swatch(border)} source={t("entity.country.flag_primary")} />
          </EditRow>
          <EditRow label={t("entity.country.fill")}>
            <FlagColourText swatch={swatch(fill)} source={t("entity.country.flag_secondary")} />
          </EditRow>
          <EditNote>{t("entity.country.map_uses_flag")}</EditNote>
        </>
      )}
      {reason === undefined ? (
        paletteLines(palette, source).map((line) => <EditNote key={line}>{line}</EditNote>)
      ) : (
        <EditNote>{reason}</EditNote>
      )}
    </EditBlock>
  );
}

/** A map colour the flag decides, as plain text: its swatch, its name and where it comes from. */
function FlagColourText({ swatch, source }: { swatch: Swatch; source: string }) {
  return (
    <span className="edit-derived">
      {swatch.color !== undefined && (
        <span className="swatch" style={{ background: swatch.color }} />
      )}
      {swatch.label}
      <span className="muted"> · {source}</span>
    </span>
  );
}

/** A save empire's name, as the game shows it: what the player types is written as it stands. */
function NameFields({ country }: { country: CountryNode }) {
  const t = useT();
  const applyOp = useApplyOp();
  const shown = templateName(country);
  const rename = (typed: string) => {
    const name = typed.trim();
    if (name !== "" && name !== shown) applyOp({ type: "RenameEmpire", country: country.id, name });
  };
  return (
    <EditBlock title={t("entity.country.empire")}>
      <EditRow label={t("core.field.name")}>
        <TextField
          kind="text"
          label={t("entity.country.empire_name")}
          sends="RenameEmpire"
          title={t("entity.country.empire_name_hint")}
          value={shown}
          onCommit={rename}
        />
      </EditRow>
    </EditBlock>
  );
}

/** A pre-FTL civilisation's age, as the game names it. */
function Age({ age }: { age: string }) {
  const t = useT();
  const named = useNamed([age], readableKey);
  return <PropertyRow label={t("entity.country.age")}>{named(age)}</PropertyRow>;
}

/** The empire's origin, by the game's name and art; nothing for a country without one. */
function Origin({ id }: { id: number }) {
  const t = useT();
  const origin = useGovernment(id)?.held.origin ?? null;
  const def = useGameDataStore((s) => (origin === null ? undefined : s.civics.get(origin)));
  if (origin === null) return null;
  return (
    <PropertyRow label={t("entity.country.origin")}>
      <Icon className="gi" keys={def?.icon == null ? [] : [def.icon]} />
      {def?.name ?? governmentLabel(origin)}
    </PropertyRow>
  );
}

function About({ country }: { country: CountryNode }) {
  const t = useT();
  const systemName = useGalaxyStore((s) => s.systemName);
  const editsAge = useCanEdit("pre_ftl_ages");
  const capital = country.capital_system;
  return (
    <>
      <div className="edit-block-title ins-about">{t("entity.common.about")}</div>
      <Properties>
        {capital === null ? (
          <PropertyRow label={t("entity.country.capital")}>{t("entity.country.none")}</PropertyRow>
        ) : (
          <LinkRow
            label={t("entity.country.capital")}
            title={t("entity.country.select_capital")}
            onOpen={() => openSystem(capital)}
          >
            {systemName(capital)}
          </LinkRow>
        )}
        <PropertyRow label={t("entity.country.systems")}>
          {t("counts.system", { n: country.system_count })}
        </PropertyRow>
        {country.preftl_age !== undefined && !editsAge && <Age age={country.preftl_age} />}
        <Origin id={country.id} />
      </Properties>
    </>
  );
}

/** A save empire's own page: what can be edited first, then what it is. */
function EmpireOverview({ country }: { country: CountryNode }) {
  const color = useOwnerCss(country.id) ?? undefined;
  const flag = empireFlagKey(country);
  return (
    <>
      <div className="ins-head ins-country-head">
        <Icon
          className="ins-emblem"
          keys={flag === null ? [] : [flag]}
          style={{ background: color }}
        />
        <span className="name">{templateName(country)}</span>
        <span className="muted mono">#{country.id}</span>
      </div>
      <NameFields country={country} />
      <PreFtlBlock country={country} />
      <StoredResourcesBlock key={country.id} country={country.id} />
      <LeadersBlock key={`leaders:${country.id}`} country={country.id} />
      <GovernmentBlock country={country.id} />
      <PrecursorBlock country={country} />
      <FlagFields country={country} />
      <MapColorFields country={country} />
      <FlagsBlock
        holder={{ kind: "country", country: country.id }}
        flags={country.flags}
        system={null}
      />
      <MapKnowledgeBlock country={country.id} />
      <About country={country} />
      <EditKey />
    </>
  );
}

/**
 * A country: a save empire's Overview is its own page, and every other tab, or a country the
 * galaxy does not list, is the generic entity view.
 */
export function CountryView({ entry }: { entry: Entry }) {
  const tab = useInspectorStore((s) => s.tab);
  const id = entry.ref.kind === "country" ? entry.ref.id : null;
  const country = useGalaxyStore((s) => (id === null ? undefined : s.countries.get(id)));
  if (tab !== "overview" || country === undefined) return <EntityView entry={entry} />;
  return <EmpireOverview country={country} />;
}
