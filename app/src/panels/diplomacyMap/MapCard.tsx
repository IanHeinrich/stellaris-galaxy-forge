import type { ReactNode } from "react";
import { BAND_NAMES } from "../../lib/empires/diplomacy";
import {
  BAND_COLORS,
  BANDS,
  empiresAlone,
  PICKED_COLORS,
  PLAIN_COLORS,
  shownBlocs,
  type ShownBloc,
} from "../../lib/empires/standings";
import type { Standings } from "../../generated/Standings";
import { toCss } from "../../lib/visual/color";
import type { OwnerColors } from "../../lib/visual/ownerColors";
import { useT } from "../../store/app/languageStore";
import { countryNameIn, useCountryLabel } from "../../store/browserRows";
import {
  middleOf,
  useDiplomacyMapStore,
  type ColourBy,
} from "../../store/empires/diplomacyMapStore";
import { useGalaxyStore } from "../../store/galaxyStore";
import { retryPage, usePage } from "../../store/pages/usePage";
import { RadioButtons } from "../chrome/tools/RadioButtons";
import { ComboField } from "../ComboField";
import { HeadClose } from "../inspector/PageHead";
import { ReadLine } from "../ReadLine";
import { EmpireSymbol } from "../diplomacy/EmpireSymbol";
import "../diplomacy/diplomacy.css";
import "./map.css";
import "../panels.css";

function Key({
  colors,
  count,
  children,
}: {
  colors: OwnerColors;
  count?: number;
  children: ReactNode;
}) {
  return (
    <div className="dip-key">
      <span
        className="dip-key-swatch"
        style={{ background: toCss(colors.fill), borderColor: toCss(colors.outline) }}
        aria-hidden="true"
      />
      <span>{children}</span>
      {count !== undefined && <span className="muted">{count}</span>}
    </div>
  );
}

/** What a bloc is called: its federation's name, or its overlord's with the subjects. */
export function BlocName({ bloc: { head, name } }: { bloc: ShownBloc }) {
  const t = useT();
  const overlord = useCountryLabel(head.id);
  return head.kind === "federation" ? name : t("diplomacy.map.overlord_bloc", { empire: overlord });
}

/** The blocs by their colours, with how many empires each has. */
export function BlocKeys({ standings }: { standings: Standings }) {
  const t = useT();
  const alone = empiresAlone(standings);
  return (
    <>
      {shownBlocs(standings).map((bloc) => (
        <Key
          key={`${bloc.head.kind}-${bloc.head.id}`}
          colors={bloc.colors}
          count={bloc.countries.length}
        >
          <BlocName bloc={bloc} />
        </Key>
      ))}
      {alone.length > 0 && (
        <Key colors={PLAIN_COLORS} count={alone.length}>
          {t("diplomacy.map.alone")}
        </Key>
      )}
    </>
  );
}

/** The field of the empire the others are judged by. */
export function EmpirePick({ standings, country }: { standings: Standings; country: number }) {
  const t = useT();
  const pick = useDiplomacyMapStore((s) => s.pick);
  const countries = useGalaxyStore((s) => s.countries);
  return (
    <ComboField
      label={t("diplomacy.map.opinion_of")}
      value={useCountryLabel(country)}
      items={standings.empires.map((each) => ({
        key: String(each.country),
        label: countryNameIn(countries, each.country),
        icon: <EmpireSymbol country={each.country} />,
      }))}
      title={t("diplomacy.overlord.hint")}
      more={t("entity.empire_field.more")}
      empty={t("entity.empire_field.empty")}
      onPick={(key) => pick(Number(key))}
    />
  );
}

function OpinionKeys({ standings, country }: { standings: Standings; country: number }) {
  const t = useT();
  return (
    <>
      <EmpirePick standings={standings} country={country} />
      <Key colors={PICKED_COLORS}>{t("diplomacy.map.picked")}</Key>
      {BANDS.map((band) => (
        <Key key={band} colors={BAND_COLORS[band]}>
          {t(BAND_NAMES[band])}
        </Key>
      ))}
      <Key colors={PLAIN_COLORS}>{t("diplomacy.map.not_met")}</Key>
    </>
  );
}

function Shown({ by, country }: { by: ColourBy; country: number | null }) {
  const t = useT();
  const { colourBy, pick, hide, openGrid } = useDiplomacyMapStore.getState();
  const player = useGalaxyStore((s) => s.galaxy?.player_country);
  const read = usePage("standings", null);
  const choose = (next: ColourBy) => {
    const of = read.kind === "ready" ? middleOf(read.value, country, player) : undefined;
    if (next === "opinion" && of !== undefined) pick(of);
    colourBy(next);
  };
  return (
    <section className="dip dip-map pop-surface" aria-label={t("diplomacy.map.title")}>
      <div className="dip-map-head">
        <strong>{t("diplomacy.map.title")}</strong>
        <HeadClose title={t("diplomacy.map.close")} onClose={hide} />
      </div>
      <RadioButtons<ColourBy>
        label={t("diplomacy.map.colour_by")}
        choices={[
          { value: "blocs", label: t("diplomacy.map.blocs") },
          { value: "opinion", label: t("diplomacy.map.opinion") },
        ]}
        value={by}
        onPick={choose}
      />
      {read.kind !== "ready" ? (
        <ReadLine
          read={read}
          waiting={t("diplomacy.map.reading")}
          failed={(error) => t("diplomacy.pages.unreadable", { error })}
          className="muted"
          onRetry={retryPage("standings", null)}
        />
      ) : by === "opinion" && country !== null ? (
        <OpinionKeys standings={read.value} country={country} />
      ) : (
        <BlocKeys standings={read.value} />
      )}
      <button type="button" onClick={openGrid}>
        {t("diplomacy.map.grid")}
      </button>
    </section>
  );
}

/** At the map's corner, what the colours of the territories mean while they tell of diplomacy. */
export function DiplomacyMapCard() {
  const shown = useDiplomacyMapStore((s) => s.shown);
  const country = useDiplomacyMapStore((s) => s.country);
  return shown === null ? null : <Shown by={shown} country={country} />;
}
