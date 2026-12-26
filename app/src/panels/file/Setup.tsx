import { open } from "@tauri-apps/plugin-dialog";
import { useEffect, useRef, useState } from "react";
import { wordingText } from "../../lib/i18n";
import { LOCATE_USER_DIR, lacksPlayset, USER_DIR_LABEL, userDirShown } from "../../lib/userDir";
import { useGameDataStore } from "../../store/gameDataStore";
import { useT } from "../../store/app/languageStore";
import { HelpLink } from "../HelpLink";
import "./open.css";

/** First launch: the one card that decides whether game data is read, before anything is. */
export function Setup() {
  const t = useT();
  const status = useGameDataStore((s) => s.status);
  const error = useGameDataStore((s) => s.error);
  const installPath = useGameDataStore((s) => s.installPath);
  const setInstallPath = useGameDataStore((s) => s.setInstallPath);
  const continueSetup = useGameDataStore((s) => s.continueSetup);
  const load = useGameDataStore((s) => s.load);
  const summary = useGameDataStore((s) => s.summary);
  const userDir = useGameDataStore((s) => s.userDir);
  const userDirRefusal = useGameDataStore((s) => s.userDirRefusal);
  const chooseUserDir = useGameDataStore((s) => s.chooseUserDir);
  const forgetUserDir = useGameDataStore((s) => s.forgetUserDir);
  const [wanted, setWanted] = useState(true);
  const go = useRef<HTMLButtonElement>(null);
  const notFound = status === "error";
  const shownDir = userDirShown(summary, userDir);
  const loading = status === "loading";
  const noPlayset = lacksPlayset(summary);

  useEffect(() => go.current?.focus(), []);

  const change = async () => {
    const picked = await open({
      directory: true,
      multiple: false,
      title: t("file.setup.locate_title"),
    });
    if (typeof picked !== "string") return;
    if (notFound) await load(picked);
    else setInstallPath(picked);
  };

  const changeUserDir = async () => {
    const picked = await open({ directory: true, multiple: false, title: t(LOCATE_USER_DIR) });
    if (typeof picked === "string") await chooseUserDir(picked);
  };

  return (
    <div className="launch">
      <form
        className="setup-card"
        onSubmit={(e) => {
          e.preventDefault();
          void continueSetup(wanted);
        }}
      >
        <h1>
          {t(notFound ? "file.setup.not_found_title" : "file.setup.title")}{" "}
          <HelpLink place="gameDataSetup" topic={t("file.setup.help_topic")} />
        </h1>
        {notFound && error && <div className="error-box">{error}</div>}
        <label className="setup-check">
          <input
            type="checkbox"
            checked={wanted}
            onChange={(e) => setWanted(e.currentTarget.checked)}
          />
          <span>
            <b>{t("file.setup.load_label")}</b>
            <span className="setup-why">{t("file.setup.explanation")}</span>
          </span>
        </label>
        <div className="setup-install">
          <span className="muted setup-label">{t("file.setup.install")}</span>
          <span className="setup-path">
            {installPath ?? <span className="muted">{t("file.setup.found_automatically")}</span>}
          </span>
          {notFound && <span className="warn">{t("file.setup.not_found")}</span>}
          <button type="button" className="link" onClick={() => void change()}>
            {t(notFound ? "file.setup.locate" : "file.setup.change_install")}
          </button>
        </div>
        <div className="setup-install">
          <span className="muted setup-label">{t(USER_DIR_LABEL)}</span>
          <span className="setup-path">
            {shownDir?.path ?? (
              <span className="muted">
                {summary ? t("file.setup.none_found") : t("file.setup.found_automatically")}
              </span>
            )}
          </span>
          {shownDir?.note && <span className="muted">{shownDir.note}</span>}
          {noPlayset && <span className="warn">{t("file.setup.no_mods")}</span>}
          {!loading && (
            <button type="button" className="link" onClick={() => void changeUserDir()}>
              {noPlayset
                ? t("file.setup.locate_user_dir", { label: t(LOCATE_USER_DIR) })
                : t("file.setup.change_folder")}
            </button>
          )}
          {!loading && userDir !== undefined && (
            <button type="button" className="link" onClick={() => void forgetUserDir()}>
              {t("file.setup.use_default_folder")}
            </button>
          )}
        </div>
        {userDirRefusal && <div className="error-box">{wordingText(userDirRefusal)}</div>}
        <div className="dialog-actions">
          <span className="hint">{t("file.setup.hint")}</span>
          <button type="submit" ref={go} disabled={status === "loading"}>
            {t("file.setup.continue")}
          </button>
        </div>
      </form>
    </div>
  );
}
