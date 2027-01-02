import { useMemo } from "react";
import { msg } from "../../lib/i18n";
import { ownerChange } from "../../lib/territoryCopy";
import { emptiedEmpires, markCounts } from "../../lib/territoryMarks";
import { listed } from "../../lib/text";
import { useDetailsStore } from "../../store/detailsStore";
import { useGalaxyStore } from "../../store/galaxyStore";
import { useT } from "../../store/app/languageStore";
import { giveMarkedSystems } from "../../store/empires/systemHandover";
import { useToolStore } from "../../store/toolStore";
import { readColonies } from "../../store/editor/toolStore.territory";
import { EmpireCombo } from "../inspector/EmpireField";
import { useEmpireChoices } from "../inspector/useEmpireChoices";
import { OptionsSection } from "./toolFields";

/** Who the next click or stroke marks systems for. */
function RecipientSection() {
  const t = useT();
  const to = useToolStore((s) => s.territoryTo);
  const setTo = useToolStore((s) => s.setTerritoryTo);
  const { empires, current } = useEmpireChoices(null, typeof to === "number" ? to : null);
  const label = t("chrome.territory.give_to");
  return (
    <OptionsSection heading={label} helpFor="territory">
      <EmpireCombo
        label={label}
        empires={empires}
        current={current}
        unowned={{ onPick: () => setTo("unowned") }}
        onPick={setTo}
      />
    </OptionsSection>
  );
}

/** The marks counted by who has the systems and who they go to, and who they leave with no colony. */
function MarkedSection() {
  const t = useT();
  const marks = useToolStore((s) => s.marks);
  const systems = useGalaxyStore((s) => s.systems);
  const countries = useGalaxyStore((s) => s.countries);
  const nameOf = useGalaxyStore((s) => s.countryName);
  const details = useDetailsStore((s) => s.details);
  const stale = useDetailsStore((s) => s.stale);
  const counts = useMemo(() => markCounts(marks, systems), [marks, systems]);
  const emptied = useMemo(
    () => emptiedEmpires(marks, systems, countries, (id) => readColonies({ details, stale }, id)),
    [marks, systems, countries, details, stale],
  );
  return (
    <OptionsSection heading={t("chrome.territory.marked", { count: String(marks.size) })}>
      {counts.length === 0 ? (
        <span className="tool-hint muted">{t("chrome.territory.empty")}</span>
      ) : (
        <ul className="territory-counts">
          {counts.map(({ from, to, n }) => (
            <li key={`${from}>${to}`}>
              <span>{ownerChange(from, to, nameOf)}</span>
              <span className="tool-value">{n}</span>
            </li>
          ))}
        </ul>
      )}
      {emptied.length > 0 && (
        <span className="tool-hint warn">
          {t("chrome.territory.last_colonies", { empires: listed(emptied.map(nameOf), "and") })}
        </span>
      )}
    </OptionsSection>
  );
}

/** The Territory tool's options: who systems go to, what is marked, and Confirm and Clear. */
export function TerritoryOptions() {
  const t = useT();
  const marked = useToolStore((s) => s.marks.size);
  const giving = useToolStore((s) => s.givingMarks);
  const clear = useToolStore((s) => s.clearMarks);
  return (
    <div className="shape-options territory-options">
      <RecipientSection />
      <MarkedSection />
      <div className="shape-foot">
        <button
          type="button"
          className="primary"
          disabled={marked === 0 || giving}
          title={t("chrome.territory.enter_confirms")}
          onClick={() => void giveMarkedSystems()}
        >
          {giving
            ? t("chrome.territory.giving")
            : marked === 0
              ? t("chrome.territory.confirm_none")
              : t("chrome.territory.confirm", { systems: msg("counts.system", { n: marked }) })}
        </button>
        <button
          type="button"
          disabled={marked === 0 || giving}
          title={t("chrome.territory.esc_clears")}
          onClick={() => clear()}
        >
          {t("chrome.territory.clear")}
        </button>
      </div>
    </div>
  );
}
