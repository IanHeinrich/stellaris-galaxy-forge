import { useState } from "react";
import * as ipc from "../../api/ipc";
import { editorSettingNote } from "../../lib/editorCopy";
import { hasAppText, machineTranslated } from "../../lib/i18n/catalogue";
import type { MessageKey } from "../../lib/i18n";
import {
  LANGUAGES,
  languageName,
  languageOf,
  localeFilesUrl,
  type AutomaticLanguage,
} from "../../lib/i18n/languages";
import { PSEUDO } from "../../lib/i18n/pseudo";
import { WARN_NOT_FOR_PAINT } from "../../lib/scenario/paintCopy";
import { reportFailure } from "../../store/fileSessionStore";
import { useGameDataStore } from "../../store/gameDataStore";
import { useLanguageStore, useT } from "../../store/app/languageStore";
import { usePaintModStore } from "../../store/file/paintModStore";
import { useBugReportStore } from "../../store/app/bugReportStore";
import { useScriptEditorStore } from "../../store/scriptEditorStore";
import { useUpdateStore } from "../../store/app/updateStore";
import { openGuide } from "../helpLinks";
import "./chrome.css";
import { EyeRow, Menu, MenuItem } from "./Menu";

/**
 * The app's own corner: the guide, what is running, whether it looks for something newer, and
 * where; reporting a bug; the language; whether it asks before opening a scenario that isn't
 * for Paint a Galaxy; and the editor script files open in.
 */
export function HelpMenu() {
  const t = useT();
  return (
    <Menu label={t("chrome.menu.help")}>{(dismiss) => <HelpMenuItems dismiss={dismiss} />}</Menu>
  );
}

/** Every Help command, for the open menu: `dismiss` closes it once a command is taken. */
export function HelpMenuItems({ dismiss }: { dismiss: () => void }) {
  const status = useUpdateStore((s) => s.status);
  const version = useUpdateStore((s) => s.version);
  const checkAtStart = useUpdateStore((s) => s.checkAtStart);
  const check = useUpdateStore((s) => s.check);
  const setCheckAtStart = useUpdateStore((s) => s.setCheckAtStart);
  const openReleases = useUpdateStore((s) => s.openReleases);
  const warnNotForPaint = usePaintModStore((s) => s.warnNotForPaint);
  const setWarnNotForPaint = usePaintModStore((s) => s.setWarnNotForPaint);
  const editor = useScriptEditorStore((s) => s.choice);
  const changeEditor = useScriptEditorStore((s) => s.change);
  const forgetEditor = useScriptEditorStore((s) => s.forget);
  const openReport = useBugReportStore((s) => s.openReport);
  const t = useT();
  const busy = status === "checking" || status === "installing";

  return (
    <>
      <div className="menu-section">{t("chrome.help.app")}</div>
      <div className="menu-note">{version ?? t("chrome.help.version_unknown")}</div>
      <MenuItem label={t("chrome.help.guide")} dismiss={dismiss} onClick={openGuide} />
      <MenuItem
        label={t("chrome.help.check_updates")}
        disabled={busy}
        dismiss={dismiss}
        onClick={() => check(true)}
      />
      <EyeRow pressed={checkAtStart} onClick={() => setCheckAtStart(!checkAtStart)}>
        <span>{t("chrome.help.check_at_start")}</span>
      </EyeRow>
      <MenuItem label={t("chrome.help.releases")} dismiss={dismiss} onClick={openReleases} />
      <MenuItem label={t("chrome.report.open")} dismiss={dismiss} onClick={openReport} />
      <div className="menu-rule" />
      <LanguagePicker dismiss={dismiss} />
      <div className="menu-rule" />
      <div className="menu-section">{t("chrome.help.paint")}</div>
      <EyeRow pressed={warnNotForPaint} onClick={() => setWarnNotForPaint(!warnNotForPaint)}>
        <span>{t(WARN_NOT_FOR_PAINT)}</span>
      </EyeRow>
      <div className="menu-rule" />
      <div className="menu-section">{t("chrome.help.scripts")}</div>
      <div className="menu-note">{editorSettingNote(editor)}</div>
      <MenuItem label={t("chrome.help.change_editor")} dismiss={dismiss} onClick={changeEditor} />
      <MenuItem
        label={t("chrome.help.forget_editor")}
        disabled={editor === null}
        dismiss={dismiss}
        onClick={forgetEditor}
      />
    </>
  );
}

/** The language row: the language in use, which opens the list of them below it. */
function LanguagePicker({ dismiss }: { dismiss: () => void }) {
  const [open, setOpen] = useState(false);
  const pick = useLanguageStore((s) => s.pick);
  const language = useLanguageStore((s) => s.language);
  const t = useT();
  return (
    <>
      <div className="menu-section">{t("chrome.language.title")}</div>
      <button
        type="button"
        role="menuitem"
        className="menu-item"
        aria-expanded={open}
        onClick={() => setOpen(!open)}
      >
        <span>{pick === PSEUDO ? t("chrome.language.pseudo") : languageName(language)}</span>
        <span className="menu-detail muted">{open ? "▴" : "▾"}</span>
      </button>
      {open && <LanguageChoices dismiss={dismiss} />}
    </>
  );
}

/** What the row that follows no pick says, by where the language it follows came from. */
const AUTOMATIC_LABEL: Record<AutomaticLanguage["from"], MessageKey> = {
  stellaris: "chrome.language.same_as_stellaris",
  system: "chrome.language.same_as_system",
  default: "chrome.language.automatic",
};

/**
 * Every language Stellaris ships, each in its own name, after the one that follows Stellaris;
 * the pick wears the eye. Under the list, a note says when the language in use has no app text,
 * or was translated by machine, with where to correct it.
 */
export function LanguageChoices({ dismiss }: { dismiss: () => void }) {
  const pick = useLanguageStore((s) => s.pick);
  const automatic = useLanguageStore((s) => s.automatic);
  const language = useLanguageStore((s) => s.language);
  const text = useLanguageStore((s) => s.text);
  const chooseLanguage = useGameDataStore((s) => s.chooseLanguage);
  const t = useT();

  const tag = languageOf(language)?.tag;
  const englishOnly = pick !== PSEUDO && tag !== undefined && !hasAppText(tag);
  const row = (choice: string | null, name: string) => (
    <EyeRow
      key={choice ?? ""}
      className="menu-item sub"
      radio
      pressed={pick === choice}
      onClick={() => void chooseLanguage(choice)}
    >
      <span>{name}</span>
    </EyeRow>
  );

  return (
    <>
      {row(
        null,
        t(AUTOMATIC_LABEL[automatic.from], { language: languageName(automatic.language) }),
      )}
      {LANGUAGES.map((each) => row(each.folder, each.name))}
      {import.meta.env.DEV && row(PSEUDO, t("chrome.language.pseudo"))}
      {englishOnly && (
        <div className="menu-note">
          {t("chrome.language.english_app_text", { language: languageName(language) })}
        </div>
      )}
      {machineTranslated(text) && (
        <>
          <div className="menu-note">{t("chrome.language.corrections_welcome")}</div>
          <MenuItem
            label={t("chrome.language.files")}
            dismiss={dismiss}
            onClick={() => reportFailure(ipc.openUrl(localeFilesUrl(text)))}
          />
        </>
      )}
    </>
  );
}
