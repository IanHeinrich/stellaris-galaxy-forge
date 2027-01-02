import type { FederationView as FederationData } from "../../../../generated/FederationView";
import type { PairView } from "../../../../generated/PairView";
import type { Standings } from "../../../../generated/Standings";
import { pairBetween, pairsOf } from "../../../../lib/empires/standings";
import { valueOf } from "../../../../lib/read";
import { countryNameIn, useCountryLabel } from "../../../../store/browserRows";
import {
  joinFederation,
  leaveFederation,
  setPresident,
} from "../../../../store/empires/federationEdits";
import { useGalaxyStore } from "../../../../store/galaxyStore";
import { ComboField } from "../../../ComboField";
import { EmpireSymbol } from "../../../diplomacy/EmpireSymbol";
import { RemoveButton } from "../RowParts";
import { useT } from "../../../../store/app/languageStore";
import type { Entry } from "../../../../store/inspectorStore";
import { retryPage, usePage } from "../../../../store/pages/usePage";
import { EmpireRows } from "../../../diplomacy/EmpireRows";
import { ReadLine } from "../../../ReadLine";
import { PageHead } from "../../PageHead";
import { Group, Properties, PropertyRow } from "../../parts";
import "../../../diplomacy/diplomacy.css";

/** Whether `country` gets on badly enough with another that the game may not keep them together. */
const badly = (pair: PairView | null) =>
  pair?.relations === "tense" || pair?.relations === "terrible";

/** Picks the president from the members. */
function PresidentField({ federation }: { federation: FederationData }) {
  const t = useT();
  const countries = useGalaxyStore((s) => s.countries);
  const { id, president, members } = federation;
  return (
    <ComboField
      label={t("diplomacy.pages.president")}
      value={useCountryLabel(president ?? -1)}
      items={members
        .filter((each) => each !== president)
        .map((country) => ({
          key: String(country),
          label: countryNameIn(countries, country),
          icon: <EmpireSymbol country={country} />,
        }))}
      title={t("diplomacy.federation.president_hint")}
      more={t("entity.empire_field.more")}
      empty={t("entity.empire_field.empty")}
      onPick={(key) => void setPresident(id, Number(key))}
    />
  );
}

/** Adds an empire that is in no federation and has met every member. */
function AddMemberField({ federation: { id, members } }: { federation: FederationData }) {
  const t = useT();
  const countries = useGalaxyStore((s) => s.countries);
  const standings = valueOf(usePage("standings", null));
  if (standings === null) return null;
  const pairs = pairsOf(standings);
  const taken = new Set(
    standings.blocs.flatMap((bloc) => (bloc.head.kind === "federation" ? bloc.members : [])),
  );
  const joiners = standings.empires
    .filter(({ country, kind }) => kind === "empire" && !taken.has(country))
    .map(({ country }) => ({
      country,
      between: members.map((member) => pairBetween(pairs, country, member)),
    }))
    .filter(({ between }) => between.every((pair) => pair !== null && !pair.at_war));
  if (joiners.length === 0) return null;
  return (
    <ComboField
      label={t("diplomacy.federation.add")}
      value={t("diplomacy.federation.add_pick")}
      items={joiners.map(({ country, between }) => ({
        key: String(country),
        label: countryNameIn(countries, country),
        icon: <EmpireSymbol country={country} />,
        detail: between.some(badly) && t("diplomacy.federation.add_poor"),
      }))}
      title={t("diplomacy.overlord.hint")}
      more={t("entity.empire_field.more")}
      empty={t("entity.empire_field.empty")}
      onPick={(key) => {
        const joiner = joiners.find((each) => String(each.country) === key);
        if (joiner === undefined) return;
        void joinFederation(id, {
          country: joiner.country,
          name: countryNameIn(countries, joiner.country),
          against: joiner.between
            .filter(badly)
            .map((pair) => countryNameIn(countries, pair!.other)),
        });
      }}
    />
  );
}

/** Takes `country` out of the federation. */
function LeaveButton({ id, country }: { id: number; country: number }) {
  const t = useT();
  const label = t("diplomacy.federation.leave", { name: useCountryLabel(country) });
  return (
    <RemoveButton remove={{ title: label, label, run: () => void leaveFederation(id, country) }} />
  );
}

/** Whether `country` is a fallen empire, which the core keeps in its federation. */
const isFallen = (standings: Standings | null, country: number) =>
  standings?.empires.some((each) => each.country === country && each.kind !== "empire") ?? false;

/** The fewest members the game keeps a federation for. */
const FEWEST = 2;

/** A federation: how far it has come, and who is in it. */
export function FederationView({ entry: { ref, label } }: { entry: Entry }) {
  const t = useT();
  const id = ref.kind === "federation" ? ref.id : -1;
  const read = usePage("federation", id, ref.kind === "federation");
  const standings = valueOf(usePage("standings", null));
  if (read.kind !== "ready") {
    return (
      <>
        <PageHead name={label} />
        <ReadLine
          read={read}
          waiting={t("diplomacy.federation.reading")}
          failed={(error) => t("diplomacy.federation.unreadable", { error })}
          className="muted ins-empty"
          onRetry={retryPage("federation", id)}
        />
      </>
    );
  }
  const federation = read.value;
  const { members, associates } = federation;
  return (
    <>
      <PageHead name={federation.name} sub={federation.kind} />
      <Properties>
        <PropertyRow label={t("diplomacy.pages.president")}>
          <PresidentField key={federation.president} federation={federation} />
        </PropertyRow>
        {federation.since !== undefined && (
          <PropertyRow label={t("diplomacy.federation.since")}>{federation.since}</PropertyRow>
        )}
        <PropertyRow label={t("diplomacy.federation.level")}>{federation.level}</PropertyRow>
        <PropertyRow label={t("diplomacy.federation.experience")}>
          {Math.round(federation.experience)}
        </PropertyRow>
        <PropertyRow label={t("diplomacy.federation.cohesion")}>
          {Math.round(federation.cohesion)}
        </PropertyRow>
      </Properties>
      <Group
        id="federation.members"
        title={t("diplomacy.federation.members")}
        tail={String(members.length)}
      >
        <EmpireRows
          id="federation.members"
          countries={members}
          head={federation.president}
          role={t("diplomacy.pages.president")}
          action={(country) =>
            country === federation.president ||
            members.length <= FEWEST ||
            isFallen(standings, country) ? undefined : (
              <LeaveButton id={id} country={country} />
            )
          }
        />
        <AddMemberField federation={federation} />
      </Group>
      {associates.length > 0 && (
        <Group
          id="federation.associates"
          title={t("diplomacy.federation.associates")}
          tail={String(associates.length)}
        >
          <EmpireRows id="federation.associates" countries={associates} />
        </Group>
      )}
    </>
  );
}
