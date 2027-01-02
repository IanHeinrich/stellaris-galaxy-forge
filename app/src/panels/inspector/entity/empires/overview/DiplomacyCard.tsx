import type { DiplomacyView } from "../../../../../generated/DiplomacyView";
import { BAND_NAMES, signed } from "../../../../../lib/empires/diplomacy";
import { useT } from "../../../../../store/app/languageStore";
import { useCountryLabel } from "../../../../../store/browserRows";
import { useDiplomacyStore } from "../../../../../store/pickers/diplomacyStore";
import type { OtherEmpire } from "../../../../../generated/OtherEmpire";
import { EmpireSymbol } from "../../../../diplomacy/EmpireSymbol";
import { FederationName, NamedEmpire, WarLine } from "../../../../diplomacy/TiesStrip";
import "../../../../diplomacy/diplomacy.css";
import { PageBlock } from "../../PageBlock";
import { EmpireCard } from "./EmpireCard";

/** How many symbols stand in a line at the panel's own width. */
const SYMBOLS = 8;

function Flag({ empire: { country, relations, level } }: { empire: OtherEmpire }) {
  const t = useT();
  const name = useCountryLabel(country);
  const title =
    relations === undefined || level === undefined
      ? name
      : t("diplomacy.relations.named", {
          name,
          band: t(BAND_NAMES[relations]),
          value: signed(level),
        });
  return (
    <span className={`dip-flag dip-band-${relations ?? "none"}`} title={title}>
      <EmpireSymbol country={country} />
    </span>
  );
}

function Diplomacy({ country, view }: { country: number; view: DiplomacyView }) {
  const t = useT();
  const open = useDiplomacyStore((s) => s.open);
  const { empires, overlord, subjects, federation, wars } = view;
  const truces = empires.filter((each) => each.truce !== undefined).length;
  const shown = empires.slice(0, SYMBOLS);
  const [war, ...others] = wars;
  return (
    <EmpireCard
      title={t("diplomacy.card.title")}
      count={t("diplomacy.card.empires", { n: empires.length })}
      window
      onOpen={() => open(country)}
    >
      <div className="dip-lines">
        {overlord !== undefined && (
          <>
            <span className="muted">{t("diplomacy.card.overlord")}</span>
            <NamedEmpire country={overlord.country} />
          </>
        )}
        {war !== undefined && (
          <>
            <span className="muted">{t("diplomacy.card.war")}</span>
            <span>
              <WarLine war={war} more={others.length} />
            </span>
          </>
        )}
        {federation !== undefined && (
          <>
            <span className="muted">{t("diplomacy.card.federation")}</span>
            <span>
              <FederationName federation={federation} />
            </span>
          </>
        )}
        {subjects.length > 0 && (
          <>
            <span className="muted">{t("diplomacy.card.subjects")}</span>
            <span>{subjects.length}</span>
          </>
        )}
        {war === undefined && (
          <>
            <span className="muted">{t("diplomacy.card.wars")}</span>
            <span>
              {truces === 0
                ? t("diplomacy.card.peace")
                : t("diplomacy.card.peace_truces", { n: truces })}
            </span>
          </>
        )}
      </div>
      {shown.length > 0 && (
        <div className="dip-symbols">
          {shown.map((each) => (
            <Flag key={each.country} empire={each} />
          ))}
          {empires.length > shown.length && (
            <span className="muted">
              {t("entity.overview.more", { count: String(empires.length - shown.length) })}
            </span>
          )}
        </div>
      )}
    </EmpireCard>
  );
}

/** How an empire stands with the others, which opens its diplomacy; nothing for what is no empire. */
export function DiplomacyCard({ country }: { country: number }) {
  const t = useT();
  return (
    <PageBlock
      kind="diplomacy"
      ask={country}
      title={t("diplomacy.card.title")}
      failed={(error) => t("diplomacy.card.unreadable", { error })}
    >
      {(view) => <Diplomacy country={country} view={view} />}
    </PageBlock>
  );
}
