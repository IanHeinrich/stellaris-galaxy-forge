import { useState } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import type { DiagnosticView } from "../../generated/DiagnosticView";
import type { GameDataSummary } from "../../generated/GameDataSummary";
import type { ModView } from "../../generated/ModView";
import type { Progress } from "../../generated/Progress";
import { messageText, msg, t, wordingText } from "../../lib/i18n";
import { phaseLabel } from "../../lib/text";
import {
  LOCATE_USER_DIR,
  lacksPlayset,
  listedDiagnostics,
  USER_DIR_LABEL,
  userDirShown,
} from "../../lib/userDir";
import { useGameDataStore } from "../../store/gameDataStore";
import { useT } from "../../store/app/languageStore";
import { HelpLink } from "../HelpLink";
import { FilterField } from "../parts";
import { Twisty } from "../Twisty";
import "./chrome.css";
import { EyeRow, Menu, MenuItem } from "./Menu";

/** Above this many mods the menu offers a search box. */
const MOD_SEARCH_MIN = 6;

function summaryTitle(summary: GameDataSummary): string {
  return t("chrome.game_data.summary_title", {
    install: summary.install,
    mods: msg("counts.mod", { n: summary.mods.length }),
  });
}

/** The diagnostic for a definition several files give, which every playset has many of. */
const OVERRIDE = "override";

function DiagnosticRows({ diagnostics }: { diagnostics: DiagnosticView[] }) {
  return (
    <div className="menu-list">
      {diagnostics.map((d, i) => (
        <div key={`${d.kind}-${i}`} className="menu-item diag" title={messageText(d.message)}>
          <span className="muted">{d.kind}</span>
          <span>{messageText(d.message)}</span>
        </div>
      ))}
    </div>
  );
}

/** What game data had to pick between, folded until asked for. */
function OverridesSection({ overrides }: { overrides: DiagnosticView[] }) {
  const t = useT();
  const [open, setOpen] = useState(false);
  return (
    <>
      <button
        type="button"
        className="menu-section menu-disclosure"
        aria-expanded={open}
        onClick={() => setOpen(!open)}
      >
        <Twisty open={open} />
        {t("chrome.game_data.overrides", { count: String(overrides.length) })}
      </button>
      {open && <DiagnosticRows diagnostics={overrides} />}
    </>
  );
}

function ModRow({ mod }: { mod: ModView }) {
  const t = useT();
  const missing = mod.status === "missing";
  return (
    <div className="menu-item" title={mod.dir ?? undefined}>
      <span>{mod.name}</span>
      <span className={missing ? "warn" : undefined} style={{ marginLeft: "auto" }}>
        {t(missing ? "chrome.game_data.mod_missing" : "chrome.game_data.mod_loaded")}
      </span>
    </div>
  );
}

/** The playset, in load order, filterable once it outgrows the menu. */
function ModsSection({ mods }: { mods: ModView[] }) {
  const t = useT();
  const [query, setQuery] = useState("");
  const needle = query.trim().toLowerCase();
  const filtered = needle === "" ? mods : mods.filter((m) => m.name.toLowerCase().includes(needle));
  return (
    <>
      <div className="menu-section">
        {t("chrome.game_data.mods", { count: String(mods.length) })}
      </div>
      {mods.length === 0 ? (
        <div className="menu-note muted">{t("chrome.game_data.no_mods")}</div>
      ) : (
        <>
          {mods.length > MOD_SEARCH_MIN && (
            <FilterField
              label={t("chrome.game_data.filter_mods", { n: mods.length })}
              value={query}
              onChange={setQuery}
            />
          )}
          <div className="menu-list">
            {filtered.map((mod) => (
              <ModRow key={mod.id} mod={mod} />
            ))}
          </div>
        </>
      )}
    </>
  );
}

function pillLabel(
  status: string,
  summary: GameDataSummary | null,
  progress: Progress | null,
): string {
  switch (status) {
    case "loading":
      return t("chrome.game_data.pill_loading", { phase: phaseLabel(progress) });
    case "ready":
      return t("chrome.game_data.pill_ready", {
        version: summary?.version ?? "",
        mods: msg("counts.mod", { n: summary?.mods.length ?? 0 }),
      });
    case "error":
      return t("chrome.game_data.pill_error");
    default:
      return t("chrome.game_data.pill_off");
  }
}

/** What the auto-reload watcher holds, or that it holds nothing. */
function watchingNote(watching: number): string {
  if (watching === 0) return t("chrome.game_data.reload_off");
  return t("chrome.game_data.watching", { folders: msg("counts.folder", { n: watching }) });
}

/** The status pill at the status bar's right end and its menu: install, user folder, reload, unload and the start preference. */
export function GameDataPanel() {
  const t = useT();
  const status = useGameDataStore((s) => s.status);
  const summary = useGameDataStore((s) => s.summary);
  const error = useGameDataStore((s) => s.error);
  const problems = useGameDataStore((s) => s.problems);
  const progress = useGameDataStore((s) => s.progress);
  const autoLoad = useGameDataStore((s) => s.autoLoad);
  const installPath = useGameDataStore((s) => s.installPath);
  const watching = useGameDataStore((s) => s.watching);
  const autoReloadPaused = useGameDataStore((s) => s.autoReloadPaused);
  const resumeAutoReload = useGameDataStore((s) => s.resumeAutoReload);
  const load = useGameDataStore((s) => s.load);
  const unload = useGameDataStore((s) => s.unload);
  const setAutoLoad = useGameDataStore((s) => s.setAutoLoad);
  const userDir = useGameDataStore((s) => s.userDir);
  const userDirRefusal = useGameDataStore((s) => s.userDirRefusal);
  const chooseUserDir = useGameDataStore((s) => s.chooseUserDir);
  const forgetUserDir = useGameDataStore((s) => s.forgetUserDir);

  const locate = async () => {
    const picked = await open({
      directory: true,
      multiple: false,
      title: t("chrome.game_data.locate_title"),
    });
    if (typeof picked === "string") await load(picked);
  };

  const locateUserDir = async () => {
    const picked = await open({ directory: true, multiple: false, title: t(LOCATE_USER_DIR) });
    if (typeof picked === "string") await chooseUserDir(picked);
  };

  const install = summary?.install ?? installPath;
  const shownDir = userDirShown(summary, userDir);
  const listed = summary ? listedDiagnostics(summary.diagnostics) : [];
  const overrides = listed.filter((d) => d.kind === OVERRIDE);
  const diagnostics = listed.filter((d) => d.kind !== OVERRIDE);
  const title = summary ? summaryTitle(summary) : (error ?? undefined);

  return (
    <div className={`game-data-pill ${status}`}>
      <Menu label={pillLabel(status, summary, progress)} title={title} align="right" up>
        {(dismiss) => (
          <>
            <div className="menu-section">
              {t("chrome.game_data.install")}{" "}
              <HelpLink place="gameData" topic={t("chrome.game_data.title")} dismiss={dismiss} />
            </div>
            <div className="menu-note">{install ?? t("chrome.game_data.none_found_yet")}</div>
            {error && <div className="menu-note warn">{error}</div>}
            {[...new Set([...problems.values()].map(({ message }) => message))].map((message) => (
              <div key={message} className="menu-note warn">
                {message}
              </div>
            ))}
            <div className="menu-section">{t(USER_DIR_LABEL)}</div>
            <div className="menu-note">
              {shownDir?.path ??
                (summary ? t("chrome.game_data.none_found") : t("chrome.game_data.none_found_yet"))}
              {shownDir?.note && <span className="muted"> · {shownDir.note}</span>}
            </div>
            {lacksPlayset(summary) && (
              <div className="menu-note warn">{t("chrome.game_data.no_mods_found")}</div>
            )}
            {userDirRefusal && <div className="menu-note warn">{wordingText(userDirRefusal)}</div>}
            <div className="menu-rule" />
            {summary && <ModsSection mods={summary.mods} />}
            {diagnostics.length > 0 && (
              <>
                <div className="menu-section">
                  {t("chrome.game_data.diagnostics", { count: String(diagnostics.length) })}
                </div>
                <DiagnosticRows diagnostics={diagnostics} />
              </>
            )}
            {overrides.length > 0 && <OverridesSection overrides={overrides} />}
            <div className="menu-rule" />
            <EyeRow
              pressed={autoLoad === "on"}
              onClick={() => setAutoLoad(autoLoad === "on" ? "off" : "on")}
            >
              <span>{t("chrome.game_data.load_at_start")}</span>
            </EyeRow>
            <div className="menu-rule" />
            {status === "ready" && (
              <div className="menu-note muted">
                {autoReloadPaused ? (
                  <>
                    {t("chrome.game_data.reload_paused")}
                    <button
                      type="button"
                      className="link"
                      onClick={() => {
                        dismiss();
                        void resumeAutoReload();
                      }}
                    >
                      {t("chrome.game_data.resume")}
                    </button>
                  </>
                ) : (
                  watchingNote(watching)
                )}
              </div>
            )}
            <MenuItem
              label={t(
                status === "ready" ? "chrome.game_data.reload" : "chrome.game_data.load_now",
              )}
              disabled={status === "loading"}
              dismiss={dismiss}
              onClick={() => load()}
            />
            <MenuItem
              label={t("chrome.game_data.unload")}
              disabled={status !== "ready"}
              dismiss={dismiss}
              onClick={unload}
            />
            <MenuItem label={t("chrome.game_data.locate")} dismiss={dismiss} onClick={locate} />
            {status !== "loading" && (
              <MenuItem
                label={t("chrome.game_data.locate_user_dir", { label: t(LOCATE_USER_DIR) })}
                dismiss={dismiss}
                onClick={locateUserDir}
              />
            )}
            {status !== "loading" && userDir !== undefined && (
              <MenuItem
                label={t("chrome.game_data.use_default_folder")}
                dismiss={dismiss}
                onClick={forgetUserDir}
              />
            )}
          </>
        )}
      </Menu>
      {status === "loading" && (
        <div className="progress-bar">
          <div
            className="progress-fill"
            style={{ width: `${Math.round((progress?.fraction ?? 0) * 100)}%` }}
          />
        </div>
      )}
    </div>
  );
}
