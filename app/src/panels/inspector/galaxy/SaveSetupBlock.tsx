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
  settingWord,
  shownNumber,
  typedSetting,
  VICTORY_YEAR_REACHED,
  victoryYearReached,
  type NumberSetting,
  type SettingRow,
  type SettingWord,
  type WordKey,
} from "./saveSetup";

const NO_RANGES: Partial<Record<string, SettingRange>> = {};

/** A setting picked from the game's own words; one the editor doesn't know stays the current row. */
function WordField({ setting, held, label }: { setting: WordKey; held: string; label: string }) {
  const applyOp = useApplyOp();
  const offered = offeredWords(setting, held);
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
      current={item(current)}
      items={words.map(item)}
      onPick={(word) => {
        if (word !== held) applyOp(setSetting(setting, word));
      }}
    />
  );
}

/** One of a row's numbers, with what the game's setup screen offers for it on hover. */
function NumberField({ setting, held }: { setting: NumberSetting; held: number }) {
  const t = useT();
  const applyOp = useApplyOp();
  const range = useGameDataStore((s) => (s.summary?.setting_ranges ?? NO_RANGES)[setting.key]);
  const shown = (n: number) => String(shownNumber(setting.form, n));
  return (
    <TextField
      kind="number"
      label={t(setting.label)}
      title={
        range === undefined
          ? undefined
          : t("galaxy.settings.range", { min: shown(range.min), max: shown(range.max) })
      }
      step={setting.form === "number" ? 0.25 : 1}
      value={shownNumber(setting.form, held)}
      onCommit={(typed) => {
        const value = typedSetting(setting.form, typed);
        if (value !== null && value !== held) applyOp(setSetting(setting.key, value));
      }}
    />
  );
}

function SettingRows({ rows, settings }: { rows: SettingRow[]; settings: GalaxySettings }) {
  const t = useT();
  const date = useFileSessionStore((s) => s.meta?.date);
  const ends = victoryYearReached(settings.victory_year, date);
  return rows.map((row) => {
    const key = row.kind === "word" ? row.key : row.numbers[0].key;
    return (
      <Fragment key={key}>
        <EditRow label={t(row.label)}>
          {row.kind === "word" ? (
            <WordField setting={row.key} held={settings[row.key] ?? ""} label={t(row.label)} />
          ) : (
            row.numbers.map((setting) => (
              <NumberField key={setting.key} setting={setting} held={settings[setting.key] ?? 0} />
            ))
          )}
        </EditRow>
        {key === "victory_year" && ends && <EditNote warn>{t(VICTORY_YEAR_REACHED)}</EditNote>}
      </Fragment>
    );
  });
}

/** The settings of a save's setup screen that the game goes on reading, those it writes only. */
export function SaveSetupBlock({ settings }: { settings: GalaxySettings }) {
  const t = useT();
  const setup = heldRows(SETUP_ROWS, settings);
  const costs = heldRows(COST_ROWS, settings);
  return (
    <>
      {setup.length > 0 && (
        <EditBlock title={t("galaxy.setup.title")}>
          <SettingRows rows={setup} settings={settings} />
        </EditBlock>
      )}
      {costs.length > 0 && (
        <Section id="galaxy.settings" title={t("galaxy.settings.costs")} startClosed>
          <div className="edit-grid">
            <SettingRows rows={costs} settings={settings} />
          </div>
        </Section>
      )}
    </>
  );
}
