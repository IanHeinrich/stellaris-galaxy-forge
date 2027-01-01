import type { ReactNode } from "react";
import type { DiplomacyView } from "../../generated/DiplomacyView";
import type { EmpireWar } from "../../generated/EmpireWar";
import { useT } from "../../store/app/languageStore";
import { useCountryLabel } from "../../store/browserRows";
import { EmpireSymbol } from "./EmpireSymbol";
import { OverlordField } from "./OverlordField";

/** An empire by its symbol and name. */
export function NamedEmpire({ country }: { country: number }) {
  return (
    <span className="dip-named">
      <EmpireSymbol country={country} />
      <span>{useCountryLabel(country)}</span>
    </span>
  );
}

/** Whom a war is against, since when, and how many empires are on each side. */
export function WarLine({ war, more }: { war: EmpireWar; more: number }) {
  const t = useT();
  const against = useCountryLabel(war.against ?? -1);
  return (
    <>
      <span className="dip-at-war">
        {war.against === undefined
          ? t("diplomacy.war.unnamed")
          : t("diplomacy.war.against", { empire: against })}
      </span>
      <span className="muted dip-war-sides">
        {war.since !== undefined && <span>{t("diplomacy.war.since", { date: war.since })}</span>}
        <span>
          {t("diplomacy.war.sides", {
            side: t("diplomacy.card.empires", { n: war.side.length }),
            enemies: String(war.enemies.length),
          })}
        </span>
        {more > 0 && <span>{t("diplomacy.war.more", { n: more })}</span>}
      </span>
    </>
  );
}

/** The federation's name, and whether the empire is its president. */
export function FederationName({
  federation: { name, president },
}: {
  federation: NonNullable<DiplomacyView["federation"]>;
}) {
  const t = useT();
  return <>{president ? t("diplomacy.card.president", { federation: name }) : name}</>;
}

function Box({ title, children }: { title: string; children: ReactNode }) {
  return (
    <div className="dip-box">
      <div className="muted">{title}</div>
      <div>{children}</div>
    </div>
  );
}

/** The ties of an empire across the top of its window: its overlord, its federation and its wars. */
export function TiesStrip({ country, view }: { country: number; view: DiplomacyView }) {
  const t = useT();
  const none = <span className="muted">{t("diplomacy.strip.none")}</span>;
  const [war, ...others] = view.wars;
  return (
    <div className="dip-strip" role="group" aria-label={t("diplomacy.strip.label")}>
      <Box title={t("diplomacy.card.overlord")}>
        {view.overlord === undefined ? (
          none
        ) : (
          <OverlordField
            country={country}
            overlord={view.overlord.country}
            empires={view.empires}
          />
        )}
      </Box>
      <Box title={t("diplomacy.card.federation")}>
        {view.federation === undefined ? none : <FederationName federation={view.federation} />}
      </Box>
      <Box title={t("diplomacy.card.wars")}>
        {war === undefined ? t("diplomacy.card.peace") : <WarLine war={war} more={others.length} />}
      </Box>
    </div>
  );
}
