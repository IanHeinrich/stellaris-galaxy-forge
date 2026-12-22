import { Fragment } from "react";
import type { GalaxySettings } from "../../../generated/GalaxySettings";
import type { SettingRange } from "../../../generated/SettingRange";
import { useFileSessionStore } from "../../../store/fileSessionStore";
import { useGameDataStore } from "../../../store/gameDataStore";
import { useT } from "../../../store/languageStore";
import { EditBlock, EditNote, EditRow, PickerField, TextField } from "../../EditField";
import { useApplyOp } from "../../useApplyOp";
import { useNamed } from "../../useNamed";
import { Section } from "../parts";
import {
  COST_ROWS,
  heldRows,
  offeredWords,
  setSetting,
  SETUP_ROWS,
  STORM_ROWS,
  settingWord,
  shownNumber,
  TIMED_VICTORY_OFF,
  timedVictoryOff,
  typedSetting,
  VICTORY_YEAR_REACHED,
  victoryYearReached,
  type NumberSetting,
  type SettingRow,
  type SettingWord,
  type ToggleKey,
  type WordKey,
} from "./saveSetup";

const NO_RANGES: Partial<Record<string, SettingRange>> = {};

/** A setting picked from the game's own words; one the editor doesn't know stays the current row. */
function WordField({ setting, held, label }: { setting: WordKey; held: string; label: string }) {
  const applyOp = useApplyOp();
  const version = useFileSessionStore((s) => s.meta?.version);
  const offered = offeredWords(setting, held, version);
  const current = settingWord(setting, held);
  const words = offered.some(({ word }) => word === held) ? offered : [current, ...offered];
  const named = useNamed(
    words.map(({ name }) => name),
    () => "",
  );
  const item = ({ word, name, fallback }: SettingWord) => ({
    key: word,
    label: named(name) || fallback,
  });
  return (
    <PickerField
      label={label}
      sends="SetGalaxySetting"
      current={item(current)}
      items={words.map(item)}
      onPick={(word) => {
        if (word !== held) applyOp(setSetting(setting, word));
      }}
    />
  );
}

/** A setting that is on or off, with the name the game's setup screen gives it on hover. */
function SettingToggle({
  setting,
  name,
  fullName,
  held,
  label,
}: {
  setting: ToggleKey;
  name: string;
  fullName: string;
  held: boolean;
  label: string;
}) {
  const t = useT();
  const applyOp = useApplyOp();
  const named = useNamed([name], () => fullName);
  const items = [
    { key: "off", label: t("galaxy.settings.off") },
    { key: "on", label: t("galaxy.settings.on") },
  ];
  return (
    <PickerField
      label={label}
      sends="SetGalaxySetting"
      title={named(name)}
      current={items[held ? 1 : 0]}
      items={items}
      onPick={(key) => {
        const on = key === "on";
        if (on !== held) applyOp(setSetting(setting, on));
      }}
    />
  );
}

/** What the game's setup screen offers for a setting, where the install says. */
function useRange(key: string): SettingRange | undefined {
  return useGameDataStore((s) => (s.summary?.setting_ranges ?? NO_RANGES)[key]);
}

/** One of a row's numbers, with what the game's setup screen offers for it on hover. */
function NumberField({ setting, held }: { setting: NumberSetting; held: number }) {
  const t = useT();
  const applyOp = useApplyOp();
  const range = useRange(setting.key);
  const hint =
    setting.key === "victory_year" ? "galaxy.settings.victory_range" : "galaxy.settings.range";
  const shown = (n: number) => String(shownNumber(setting.form, n));
  return (
    <TextField
      kind="number"
      label={t(setting.label)}
      sends="SetGalaxySetting"
      title={
        range === undefined ? undefined : t(hint, { min: shown(range.min), max: shown(range.max) })
      }
      step={setting.form === "number" ? 0.25 : 1}
      value={shownNumber(setting.form, held)}
      onCommit={(typed) => {
        const set = typedSetting(setting.form, typed);
        if ("refusal" in set) useFileSessionStore.getState().setError(set.refusal);
        else if (set.value !== held) applyOp(setSetting(setting.key, set.value));
      }}
    />
  );
}

/** Under the victory year: that it is off, or that the save has reached it. */
function VictoryNote({ victoryYear }: { victoryYear: number | null }) {
  const t = useT();
  const date = useFileSessionStore((s) => s.meta?.date);
  const range = useRange("victory_year");
  if (timedVictoryOff(victoryYear, range)) return <EditNote>{t(TIMED_VICTORY_OFF)}</EditNote>;
  if (!victoryYearReached(victoryYear, date)) return null;
  return <EditNote warn>{t(VICTORY_YEAR_REACHED)}</EditNote>;
}

function SettingRows({ rows, settings }: { rows: SettingRow[]; settings: GalaxySettings }) {
  const t = useT();
  return rows.map((row) => {
    const key = row.kind === "numbers" ? row.numbers[0].key : row.key;
    return (
      <Fragment key={key}>
        <EditRow label={t(row.label)}>
          {row.kind === "word" && (
            <WordField setting={row.key} held={settings[row.key] ?? ""} label={t(row.label)} />
          )}
          {row.kind === "toggle" && (
            <SettingToggle
              setting={row.key}
              name={row.name}
              fullName={t(row.fullName)}
              held={settings[row.key] ?? false}
              label={t(row.label)}
            />
          )}
          {row.kind === "numbers" &&
            row.numbers.map((setting) => (
              <NumberField key={setting.key} setting={setting} held={settings[setting.key] ?? 0} />
            ))}
        </EditRow>
        {key === "victory_year" && <VictoryNote victoryYear={settings.victory_year} />}
      </Fragment>
    );
  });
}

/** Rows most players leave alone, closed until opened. */
function SettingSection({
  id,
  title,
  rows,
  settings,
}: {
  id: string;
  title: string;
  rows: readonly SettingRow[];
  settings: GalaxySettings;
}) {
  const held = heldRows(rows, settings);
  if (held.length === 0) return null;
  return (
    <Section id={id} title={title} startClosed>
      <div className="edit-grid game-setup">
        <SettingRows rows={held} settings={settings} />
      </div>
    </Section>
  );
}

/** The settings of a save's setup screen that the game goes on reading, those it writes only. */
export function SaveSetupBlock({ settings }: { settings: GalaxySettings }) {
  const t = useT();
  const setup = heldRows(SETUP_ROWS, settings);
  return (
    <>
      {setup.length > 0 && (
        <EditBlock title={t("galaxy.setup.title")} className="game-setup">
          <SettingRows rows={setup} settings={settings} />
        </EditBlock>
      )}
      <SettingSection
        id="galaxy.storms"
        title={t("galaxy.settings.storms")}
        rows={STORM_ROWS}
        settings={settings}
      />
      <SettingSection
        id="galaxy.settings"
        title={t("galaxy.settings.costs")}
        rows={COST_ROWS}
        settings={settings}
      />
    </>
  );
}
