import type { Standings } from "../../generated/Standings";
import type { MessageKey } from "../../lib/i18n";
import { useT } from "../../store/app/languageStore";
import {
  middleOf,
  useDiplomacyMapStore,
  type OpinionsAs,
} from "../../store/empires/diplomacyMapStore";
import { useGalaxyStore } from "../../store/galaxyStore";
import { retryPage, usePage } from "../../store/pages/usePage";
import { WindowFrame } from "../browseDialog/WindowFrame";
import { RadioButtons } from "../chrome/tools/RadioButtons";
import { ReadLine } from "../ReadLine";
import { AllEmpires, OneEmpire } from "./OpinionGraph";
import { OpinionTable } from "./OpinionTable";
import "../diplomacy/diplomacy.css";
import "./map.css";

const HINTS: Record<OpinionsAs, MessageKey> = {
  one: "diplomacy.graph.one_hint",
  all: "diplomacy.graph.all_hint",
  table: "diplomacy.grid.hint",
};

function View({ view, standings }: { view: OpinionsAs; standings: Standings }) {
  const picked = useDiplomacyMapStore((s) => s.country);
  const player = useGalaxyStore((s) => s.galaxy?.player_country);
  const country = middleOf(standings, picked, player);
  if (view === "table" || country === undefined) return <OpinionTable standings={standings} />;
  if (view === "all") return <AllEmpires standings={standings} />;
  return <OneEmpire standings={standings} country={country} />;
}

function Shown() {
  const t = useT();
  const view = useDiplomacyMapStore((s) => s.view);
  const { closeGrid: close, showView } = useDiplomacyMapStore.getState();
  const read = usePage("standings", null);
  return (
    <WindowFrame
      title={t("diplomacy.grid.title")}
      className="dip dip-grid-window"
      place="centre"
      onClose={close}
      keyboard={{ kind: "form", onSubmit: () => undefined }}
      foot={
        <>
          <span className="browse-note">{t(HINTS[view])}</span>
          <button type="button" className="primary" onClick={close}>
            {t("technologies.edit.done")}
          </button>
        </>
      }
    >
      {read.kind !== "ready" ? (
        <ReadLine
          read={read}
          waiting={t("diplomacy.map.reading")}
          failed={(error) => t("diplomacy.pages.unreadable", { error })}
          className="browse-empty dip-unread"
          onRetry={retryPage("standings", null)}
        />
      ) : read.value.empires.length < 2 ? (
        <div className="browse-empty muted">{t("diplomacy.grid.nobody")}</div>
      ) : (
        <div className="dip-grid-body">
          <div className="dip-views">
            <RadioButtons<OpinionsAs>
              label={t("diplomacy.grid.view")}
              choices={[
                { value: "one", label: t("diplomacy.graph.one") },
                { value: "all", label: t("diplomacy.graph.all") },
                { value: "table", label: t("diplomacy.grid.table") },
              ]}
              value={view}
              onPick={showView}
            />
          </div>
          <View view={view} standings={read.value} />
        </div>
      )}
    </WindowFrame>
  );
}

/** The window of how good the relations of a save's empires are, while it is open. */
export function OpinionWindow() {
  return useDiplomacyMapStore((s) => s.grid) ? <Shown /> : null;
}
