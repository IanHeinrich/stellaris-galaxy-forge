import { useState } from "react";
import type { CountryNode } from "../../../generated/CountryNode";
import {
  backgroundTile,
  emblemCategories,
  emblemTile,
  empireFlag,
  FLAG_NEEDS_GAME_DATA,
  flagMods,
  flagWords,
  paletteLines,
  paletteSwatch,
  withOwn,
  type PaletteUse,
} from "../../../lib/empires/empireFlag";
import {
  draftedCountry,
  empireLook,
  independentPart,
  lookWith,
  type EmpireLook,
  type LookDraft,
} from "../../../lib/empires/empireLook";
import type { MessageKey } from "../../../lib/i18n";
import { useT } from "../../../store/app/languageStore";
import { useGameDataStore } from "../../../store/gameDataStore";
import { BuilderChoice } from "../../browseDialog/BuilderDialog";
import { RadioButtons } from "../../chrome/tools/RadioButtons";
import { SelectField } from "../../chrome/tools/SelectField";
import { ToggleField } from "../../EditField";
import { TileList } from "./TileList";
import { TilePane } from "./TilePane";
import { useRested } from "./useRested";

interface PanesProps {
  /** The empire as it is now. */
  country: CountryNode;
  /** What is chosen over it. */
  draft: LookDraft;
  /** Takes the part that was chosen. */
  onChange: (part: LookDraft) => void;
}

/** Why the flag can't be changed; null where it can. */
function useFlagBlocked(country: CountryNode): MessageKey | null {
  const parts = useGameDataStore((s) => s.flagParts);
  if (empireFlag(country) === null) return "entity.country.flag_unreadable";
  const read = parts.emblems.length + parts.backgrounds.length > 0;
  return read ? null : FLAG_NEEDS_GAME_DATA;
}

const ALL = "";

/** The install's emblems as tiles, of every category or of one. */
function EmblemPane({ country, draft, onChange }: PanesProps) {
  const t = useT();
  const parts = useGameDataStore((s) => s.flagParts);
  const [category, setCategory] = useState(ALL);
  const { emblem } = lookWith(country, draft);
  const categories = emblemCategories(parts);
  const all = categories.flatMap(({ tiles }) => tiles);
  const one = categories.find(({ key }) => key === category);
  return (
    <TilePane
      label={t("entity.country.emblem")}
      search={t("entity.country.search_emblems")}
      beside={
        <SelectField
          label={t("entity.country.emblem_category")}
          value={one?.key ?? ALL}
          choices={[
            { value: ALL, text: t("entity.country.all_emblems", { count: all.length }) },
            ...categories.map(({ key, label }) => ({ value: key, text: label })),
          ]}
          onChange={setCategory}
        />
      }
      name={emblemTile(emblem).label}
      className="look-emblems"
      tiles={one?.tiles ?? withOwn(all, emblemTile(empireLook(country).emblem))}
      chosen={emblem}
      captions={false}
      onChoose={(key) => onChange({ emblem: key })}
    />
  );
}

/** The install's backgrounds as tiles, in the flag's colours. */
function BackgroundPane({ country, draft, onChange }: PanesProps) {
  const t = useT();
  const { backgrounds } = useGameDataStore((s) => s.flagParts);
  const { background } = lookWith(country, draft);
  const colors = useRested(draftedCountry(country, draft).colors.join(" ")).split(" ");
  const own = country.flag_background;
  if (own === null) return null;
  const tile = (file: string) => backgroundTile(file, own, colors);
  return (
    <TilePane
      label={t("entity.country.background")}
      search={t("entity.country.search_backgrounds")}
      name={flagWords(background)}
      className="look-backgrounds"
      tiles={withOwn(
        backgrounds.map(({ file }) => tile(file)),
        tile(own.file),
      )}
      chosen={background}
      captions={false}
      onChoose={(key) => onChange({ background: key })}
    />
  );
}

type ColourPart = "primary" | "secondary" | "border" | "fill";
interface ColourChoice {
  part: ColourPart;
  use: PaletteUse;
  label: MessageKey;
  hint: MessageKey;
}
const FLAG_COLOURS: readonly ColourChoice[] = [
  {
    part: "primary",
    use: "flag",
    label: "entity.country.colour_primary",
    hint: "entity.country.primary_hint",
  },
  {
    part: "secondary",
    use: "flag",
    label: "entity.country.colour_secondary",
    hint: "entity.country.secondary_hint",
  },
];
const MAP_COLOURS: readonly ColourChoice[] = [
  {
    part: "border",
    use: "map",
    label: "entity.country.colour_border",
    hint: "entity.country.border_hint",
  },
  {
    part: "fill",
    use: "map",
    label: "entity.country.colour_fill",
    hint: "entity.country.fill_hint",
  },
];

const swatchOf = (color: string | undefined) => (
  <span className="look-swatch" style={{ background: color }} />
);

/** The flag's two colours and the map's, one of them at a time chosen from the palette. */
function ColoursPane({ country, draft, onChange }: PanesProps) {
  const t = useT();
  const palette = useGameDataStore((s) => s.mapColors);
  const source = useGameDataStore((s) => s.mapColorSource);
  const flagBlocked = useFlagBlocked(country);
  const [picked, setPicked] = useState<ColourPart>("primary");
  const look = lookWith(country, draft);
  const own: EmpireLook = empireLook(country);
  const choices = [
    ...(flagBlocked === null ? FLAG_COLOURS : []),
    ...(look.independent ? MAP_COLOURS : []),
  ];
  const choice = choices.find(({ part }) => part === picked) ?? choices.at(0);
  const swatch = (name: string, use: PaletteUse) => paletteSwatch(name, palette, use);
  const mapBlocked = country.has_map_colors ? undefined : t("entity.country.map_colors_need_4_5");
  const lines = [
    ...(mapBlocked === undefined ? [] : [mapBlocked]),
    ...(mapBlocked === undefined && !look.independent ? [t("entity.country.map_uses_flag")] : []),
    ...(choice === undefined ? [] : paletteLines(palette, source)),
  ];
  const heading =
    choice === undefined
      ? t("entity.country.colours")
      : t("entity.country.colour_chosen", {
          part: t(choice.label),
          name: swatch(look[choice.part], choice.use).label,
        });
  return (
    <div className="look-pane look-colours">
      <BuilderChoice heading={heading}>
        <div className="look-targets">
          {choice !== undefined && (
            <RadioButtons<ColourPart>
              label={t("entity.country.colour_of")}
              className="segmented look-parts"
              value={choice.part}
              choices={choices.map(({ part, use, label, hint }) => ({
                value: part,
                title: t(hint),
                label: (
                  <>
                    {swatchOf(swatch(look[part], use).color)}
                    {t(label)}
                  </>
                ),
              }))}
              onPick={setPicked}
            />
          )}
          <ToggleField
            label={t("entity.country.independent_map_colour")}
            title={t("entity.country.independent_hint")}
            checked={look.independent}
            disabledReason={mapBlocked}
            onChange={(on) => {
              onChange(independentPart(country, draft, on, palette));
              setPicked(on ? "border" : "primary");
            }}
          />
        </div>
        {choice !== undefined && palette.size > 0 && (
          <TileList
            label={t(choice.label)}
            tiles={withOwn(
              [...palette.keys()].map((name) => swatch(name, choice.use)),
              swatch(own[choice.part], choice.use),
            )}
            chosen={look[choice.part]}
            captions={false}
            picture={({ color }) => swatchOf(color)}
            onChoose={(name) => onChange({ [choice.part]: name })}
          />
        )}
        {lines.map((line) => (
          <p key={line} className="muted look-only">
            {line}
          </p>
        ))}
      </BuilderChoice>
    </div>
  );
}

/** The mods the chosen flag needs, one line each. */
function FlagMods({ country, draft }: PanesProps) {
  const t = useT();
  const parts = useGameDataStore((s) => s.flagParts);
  const flag = empireFlag(draftedCountry(country, draft));
  const mods = flag === null ? [] : flagMods(flag, parts);
  return mods.map((mod) => (
    <p key={mod} className="muted look-only">
      {t("entity.country.flag_needs_mod", { mod })}
    </p>
  ));
}

/** The choices of an empire's flag and colours, all in view. */
export function EmpireLookPanes(props: PanesProps) {
  const t = useT();
  const blocked = useFlagBlocked(props.country);
  return (
    <div className="look-panes">
      <div className={blocked === null ? "empire-panes" : "empire-panes no-flag"}>
        {blocked === null ? (
          <>
            <EmblemPane {...props} />
            <BackgroundPane {...props} />
          </>
        ) : (
          <p className="muted look-only">{t(blocked)}</p>
        )}
        <ColoursPane {...props} />
        {blocked === null && <FlagMods {...props} />}
      </div>
    </div>
  );
}
