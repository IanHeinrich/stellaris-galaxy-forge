import { useState } from "react";
import type { CountryNode } from "../../../../generated/CountryNode";
import type { EmpireFlag } from "../../../../generated/EmpireFlag";
import type { FlagRef } from "../../../../generated/FlagRef";
import type { MapColorPair } from "../../../../generated/MapColorPair";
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
} from "../../../../lib/empires/empireFlag";
import type { MessageKey } from "../../../../lib/i18n";
import { applyOp } from "../../../../store/editor/editorEdits";
import { useGameDataStore } from "../../../../store/gameDataStore";
import { useT } from "../../../../store/app/languageStore";
import {
  EditBlock,
  EditNote,
  EditRow,
  SwatchField,
  ToggleField,
  type Swatch,
} from "../../../EditField";
import { TilePicker, type TileGroup, type TileItem } from "../../../TilePicker";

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
export function FlagFields({ country }: { country: CountryNode }) {
  const t = useT();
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
export function MapColorFields({ country }: { country: CountryNode }) {
  const t = useT();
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
