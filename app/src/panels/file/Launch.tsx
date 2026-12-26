import { useFileSessionStore } from "../../store/fileSessionStore";
import { useGameDataStore } from "../../store/gameDataStore";
import { useT } from "../../store/app/languageStore";
import { phaseLabel } from "../../lib/text";
import { showFileBackups } from "../../store/file/openScreenStore";
import { OpenSave } from "./OpenSave";
import { Setup } from "./Setup";
import "./open.css";

function StartScreen({ label, fraction }: { label: string; fraction: number | null }) {
  return (
    <div className="launch">
      <div className="start-card">
        <div className="progress-label">{label}</div>
        {fraction !== null && (
          <div className="progress-bar">
            <div className="progress-fill" style={{ width: `${Math.round(fraction * 100)}%` }} />
          </div>
        )}
      </div>
    </div>
  );
}

/** Why the last open failed, and the way to the file's backups when it has some. The status bar reads it out. */
function OpenFailure() {
  const t = useT();
  const failed = useFileSessionStore((s) => s.failedOpen);
  if (failed === null) return null;
  const { name, why, backups } = failed;
  return (
    <div className="error-box">
      {name === null ? why : t("file.launch.open_failed", { name, why })}
      {backups && (
        <>
          {" "}
          {t("file.launch.has_backups")}{" "}
          <button type="button" className="link" onClick={showFileBackups}>
            {t("file.launch.show_backups")}
          </button>
        </>
      )}
    </div>
  );
}

/** The line the welcome screen carries whenever game data is not loaded. */
function GameDataLine() {
  const t = useT();
  const status = useGameDataStore((s) => s.status);
  const autoLoad = useGameDataStore((s) => s.autoLoad);
  const progress = useGameDataStore((s) => s.progress);
  const error = useGameDataStore((s) => s.error);
  const setAutoLoad = useGameDataStore((s) => s.setAutoLoad);
  const load = useGameDataStore((s) => s.load);

  if (status === "loading") {
    return (
      <div className="welcome-gamedata muted">
        {t("file.launch.loading", { phase: phaseLabel(progress) })}
      </div>
    );
  }

  const atStart = (on: boolean) => {
    setAutoLoad(on ? "on" : "off");
    if (on) void load();
  };

  return (
    <div className="welcome-gamedata muted">
      {status === "error" ? (
        <span className="warn" title={error ?? undefined}>
          {t("file.launch.unavailable")}
        </span>
      ) : (
        <span>{t("file.launch.off")}</span>
      )}
      <label>
        <input
          type="checkbox"
          checked={autoLoad === "on"}
          onChange={(e) => atStart(e.currentTarget.checked)}
        />
        <span>{t("file.launch.load_at_start")}</span>
      </label>
      <button type="button" className="link" onClick={() => void load()}>
        {t("file.launch.load_now")}
      </button>
    </div>
  );
}

/** What fills the map area while no save is open: setup card, start screen or welcome screen. */
export function Launch() {
  const t = useT();
  const startup = useGameDataStore((s) => s.startup);
  const startupLoad = useGameDataStore((s) => s.startupLoad);
  const gameData = useGameDataStore((s) => s.status);
  const autoLoad = useGameDataStore((s) => s.autoLoad);
  const progress = useGameDataStore((s) => s.progress);
  const status = useFileSessionStore((s) => s.status);

  if (startup === "pending")
    return <StartScreen label={t("file.launch.starting")} fraction={null} />;
  if (startup === "setup" || (autoLoad === "on" && gameData === "error")) return <Setup />;
  if (startupLoad && status === "empty") {
    return (
      <StartScreen
        label={t("file.launch.loading", { phase: phaseLabel(progress) })}
        fraction={progress?.fraction ?? 0}
      />
    );
  }
  return (
    <OpenSave
      footnote={
        <>
          <OpenFailure />
          {gameData !== "ready" && <GameDataLine />}
        </>
      }
    />
  );
}
