import { useState, type ReactNode } from "react";
import type { DiplomacyView } from "../../generated/DiplomacyView";
import type { OpinionView } from "../../generated/OpinionView";
import type { OtherEmpire } from "../../generated/OtherEmpire";
import { BAND_NAMES, PACT_NAMES, signed, TIE_NAMES, tieLine } from "../../lib/empires/diplomacy";
import { messageText, type MessageKey } from "../../lib/i18n";
import { useT } from "../../store/app/languageStore";
import { useCountryLabel } from "../../store/browserRows";
import { openCountry } from "../../store/commands";
import { endTruce } from "../../store/empires/diplomacyEdits";
import { useDiplomacyStore } from "../../store/pickers/diplomacyStore";
import { EmpireSymbol } from "./EmpireSymbol";
import { NamedEmpire } from "./TiesStrip";

function Part({ title, children }: { title: string; children: ReactNode }) {
  return (
    <section className="dip-part" aria-label={title}>
      <h2>{title}</h2>
      {children}
    </section>
  );
}

function Fact({ label, title, children }: { label: string; title?: string; children: ReactNode }) {
  return (
    <div className="dip-fact" title={title}>
      <span className="muted">{label}</span>
      <span>{children}</span>
    </div>
  );
}

/** How good the relations of the two are, in the game's word and its number. */
function Relations({ empire: { level, relations } }: { empire: OtherEmpire }) {
  const t = useT();
  if (level === undefined || relations === undefined) {
    return <div className="muted">{t("diplomacy.relations.unknown")}</div>;
  }
  return (
    <div className={`dip-level dip-band-${relations}`}>
      <span>{t(BAND_NAMES[relations])}</span>
      <span>{signed(level)}</span>
    </div>
  );
}

/** How many reasons an opinion shows before the rest are asked for. */
const REASONS = 3;

/** What `country` holds for or against the other, the strongest first, as far as the save lists it. */
function Opinion({
  country,
  opinion: { trust, reasons },
}: {
  country: number;
  opinion: OpinionView;
}) {
  const t = useT();
  const [all, setAll] = useState(false);
  const name = useCountryLabel(country);
  const shown = all ? reasons : reasons.slice(0, REASONS);
  const rest = reasons.length - REASONS;
  return (
    <div className="dip-box dip-opinion" role="group" aria-label={name}>
      <div className="dip-opinion-name">
        <NamedEmpire country={country} />
      </div>
      <Fact label={t("diplomacy.opinion.trust")}>
        <Amount value={trust} />
      </Fact>
      {shown.map((reason) => (
        <Fact key={reason.name} label={reason.name}>
          <Amount value={reason.value} />
        </Fact>
      ))}
      {rest > 0 && (
        <button type="button" className="link" aria-expanded={all} onClick={() => setAll(!all)}>
          {all ? t("diplomacy.opinion.fewer") : t("diplomacy.opinion.more", { n: rest })}
        </button>
      )}
    </div>
  );
}

function Amount({ value }: { value: number }) {
  return <span className={value < 0 ? "dip-against" : undefined}>{signed(value)}</span>;
}

/** What holds between the two, as tags. */
function Tags({ names, against }: { names: readonly MessageKey[]; against?: boolean }) {
  const t = useT();
  return (
    <div className="dip-tags">
      {names.map((name) => (
        <span key={name} className={against ? "dip-against" : undefined}>
          {t(name)}
        </span>
      ))}
    </div>
  );
}

/** What the window says under the name: the tie and since when, else the line of its tile. */
function Subtitle({ view, empire }: { view: DiplomacyView; empire: OtherEmpire }) {
  const t = useT();
  const bond =
    view.overlord?.country === empire.country
      ? view.overlord
      : view.subjects.find((each) => each.country === empire.country);
  if (bond?.since !== undefined && empire.tie !== undefined) {
    const tie = empire.tie === "subject" ? bond.kind : t(TIE_NAMES[empire.tie]);
    return <>{t("diplomacy.detail.since", { tie, date: bond.since })}</>;
  }
  const line = tieLine(empire);
  return line === null ? null : <>{messageText(line)}</>;
}

/** What is between an empire and the one picked in its diplomacy window. */
export function BetweenTwo({
  country,
  view,
  empire,
}: {
  country: number;
  view: DiplomacyView;
  empire: OtherEmpire;
}) {
  const t = useT();
  const close = useDiplomacyStore((s) => s.close);
  const name = useCountryLabel(empire.country);
  const { truce, pacts } = empire;
  const hostile = [
    empire.at_war && "diplomacy.hostile.at_war",
    empire.rival && "diplomacy.hostile.rival",
    empire.closed_borders && "diplomacy.hostile.closed_borders",
  ] as const;
  const held = hostile.filter((each) => each !== false);
  return (
    <div className="browse-detail dip-detail">
      <div className="dip-head">
        <span className="dip-plate">
          <EmpireSymbol country={empire.country} />
        </span>
        <div>
          <div className="browse-detail-name">{name}</div>
          <div className="muted">
            <Subtitle view={view} empire={empire} />
          </div>
        </div>
      </div>
      {truce !== undefined && (
        <Part title={t("diplomacy.truce.title")}>
          {truce.since !== undefined && (
            <Fact label={t("diplomacy.truce.since")}>{truce.since}</Fact>
          )}
          {truce.ends !== undefined && <Fact label={t("diplomacy.truce.ends")}>{truce.ends}</Fact>}
          <Fact label={t("diplomacy.truce.after")}>
            {t(truce.after_war ? "diplomacy.truce.after_war" : "diplomacy.truce.after_pact")}
          </Fact>
          <button
            type="button"
            className="edit-field"
            onClick={() => void endTruce(country, empire.country)}
          >
            {t("diplomacy.truce.end")}
          </button>
        </Part>
      )}
      {held.length > 0 && (
        <Part title={t("diplomacy.hostile.title")}>
          <Tags names={held} against />
        </Part>
      )}
      <Part title={t("diplomacy.relations.title")}>
        <Relations empire={empire} />
      </Part>
      <Part title={t("diplomacy.pacts.title")}>
        {pacts.length === 0 ? (
          <div className="muted">{t("diplomacy.pacts.none")}</div>
        ) : (
          <Tags names={pacts.map((pact) => PACT_NAMES[pact])} />
        )}
      </Part>
      <Part title={t("diplomacy.opinion.title")}>
        <Opinion country={country} opinion={empire.ours} />
        <Opinion country={empire.country} opinion={empire.theirs} />
        <div className="muted dip-note">{t("diplomacy.opinion.note")}</div>
      </Part>
      <button
        type="button"
        onClick={() => {
          close();
          openCountry(empire.country, name);
        }}
      >
        {t("diplomacy.detail.open")}
      </button>
    </div>
  );
}
