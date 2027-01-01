import { FlagsBlock } from "../../flags/FlagsBlock";
import type { CountryNode } from "../../../../generated/CountryNode";
import { empireFlagKey } from "../../../../lib/details/fleets";
import { governmentLabel } from "../../../../lib/empires/government";
import { readableKey, entityName } from "../../../../lib/names";
import { valueOf } from "../../../../lib/read";
import { useCanEdit } from "../../../../store/fileSessionStore";
import { useGalaxyStore } from "../../../../store/galaxyStore";
import { useGameDataStore } from "../../../../store/gameDataStore";
import { useT } from "../../../../store/app/languageStore";
import { openSystem } from "../../../../store/commands";
import { useInspectorStore, type Entry } from "../../../../store/inspectorStore";
import { retryPage, usePage } from "../../../../store/pages/usePage";
import { EditKey } from "../../../EditField";
import { ReadLine } from "../../../ReadLine";
import { useNamed } from "../../../useNamed";
import { useOwnerCss } from "../../ownerCss";
import { Icon } from "../../../parts";
import { FoldBlock } from "../../FoldBlock";
import { PageHead } from "../../PageHead";
import { Dotted, LinkRow, Properties, PropertyRow } from "../../parts";
import { EntityView } from "../EntityView";
import { EditLook } from "./EmpireLook";
import { GovernmentBlock } from "./GovernmentBlock";
import { LeadersBlock } from "../leaders/LeadersBlock";
import { MapKnowledgeBlock } from "./MapKnowledgeBlock";
import { PreFtlBlock } from "./PreFtlBlock";
import { PrecursorBlock } from "./PrecursorBlock";
import { SpeciesBlock } from "../leaders/SpeciesBlock";
import { RelicsBlock } from "./RelicsBlock";
import { ResearchBlock } from "./ResearchBlock";
import { StoredResourcesBlock } from "./StoredResourcesBlock";
import "../entity.css";

/** A pre-FTL civilisation's age, as the game names it. */
function Age({ age }: { age: string }) {
  const t = useT();
  const named = useNamed([age], readableKey);
  return <PropertyRow label={t("entity.country.age")}>{named(age)}</PropertyRow>;
}

/** The empire's origin, by the game's name and art; nothing for a country without one. */
function Origin({ id }: { id: number }) {
  const t = useT();
  const read = usePage("government", id);
  const origin = valueOf(read)?.held.origin ?? null;
  const def = useGameDataStore((s) => (origin === null ? undefined : s.civics.get(origin)));
  if (origin === null && read.kind !== "failed") return null;
  return (
    <PropertyRow label={t("entity.country.origin")}>
      {origin === null ? (
        <ReadLine
          read={read}
          waiting=""
          failed={(error) => t("entity.country.origin_unreadable", { error })}
          onRetry={retryPage("government", id)}
        />
      ) : (
        <>
          <Icon className="gi" keys={def?.icon == null ? [] : [def.icon]} />
          {def?.name ?? governmentLabel(origin)}
        </>
      )}
    </PropertyRow>
  );
}

function About({ country }: { country: CountryNode }) {
  const t = useT();
  const systemName = useGalaxyStore((s) => s.systemName);
  const editsAge = useCanEdit("pre_ftl_ages");
  const capital = country.capital_system;
  return (
    <FoldBlock
      id="country.about"
      title={t("entity.common.about")}
      tail={
        capital === null
          ? undefined
          : t("entity.country.capital_named", { name: systemName(capital) })
      }
      folded
    >
      <div className="edit-wide">
        <Properties>
          {capital === null ? (
            <PropertyRow label={t("entity.country.capital")}>
              {t("entity.country.none")}
            </PropertyRow>
          ) : (
            <LinkRow
              label={t("entity.country.capital")}
              title={t("entity.country.select_capital")}
              onOpen={() => openSystem(capital)}
            >
              {systemName(capital)}
            </LinkRow>
          )}
          <PropertyRow label={t("entity.country.systems")}>
            {t("counts.system", { n: country.system_count })}
          </PropertyRow>
          {country.preftl_age !== undefined && !editsAge && <Age age={country.preftl_age} />}
          <Origin id={country.id} />
        </Properties>
      </div>
    </FoldBlock>
  );
}

/** What stands beside an empire's flag: how many systems it has, its authority and its id. */
function Facts({ country }: { country: CountryNode }) {
  const t = useT();
  const authority = valueOf(usePage("government", country.id))?.held.authority ?? null;
  const def = useGameDataStore((s) =>
    authority === null ? undefined : s.authorities.get(authority),
  );
  const parts = [
    t("counts.system", { n: country.system_count }),
    ...(authority === null ? [] : [def?.name ?? governmentLabel(authority)]),
    <span className="mono">#{country.id}</span>,
  ];
  return <Dotted parts={parts} />;
}

/** A save empire's own page: what can be edited first, then what it is. */
function EmpireOverview({ country }: { country: CountryNode }) {
  const color = useOwnerCss(country.id) ?? undefined;
  const flag = empireFlagKey(country);
  return (
    <>
      <PageHead
        picture={{
          art: (
            <Icon
              className="ins-flag"
              keys={flag === null ? [] : [flag]}
              style={{ background: color }}
            />
          ),
          foot: <EditLook country={country.id} />,
        }}
        name={entityName("country", country)}
        sub={<Facts country={country} />}
      />
      <PreFtlBlock country={country} />
      <StoredResourcesBlock key={country.id} country={country.id} />
      <ResearchBlock country={country.id} />
      <RelicsBlock key={`relics:${country.id}`} country={country.id} />
      <LeadersBlock key={`leaders:${country.id}`} country={country.id} />
      <SpeciesBlock key={`species:${country.id}`} country={country.id} />
      <GovernmentBlock country={country.id} />
      <PrecursorBlock country={country} />
      <FlagsBlock
        holder={{ kind: "country", country: country.id }}
        name={entityName("country", country)}
        flags={country.flags}
        system={null}
        section="country.flags"
      />
      <MapKnowledgeBlock country={country.id} />
      <About country={country} />
      <EditKey />
    </>
  );
}

/**
 * A country: a save empire's Overview is its own page, and every other tab, or a country the
 * galaxy does not list, is the generic entity view.
 */
export function CountryView({ entry }: { entry: Entry }) {
  const tab = useInspectorStore((s) => s.tab);
  const id = entry.ref.kind === "country" ? entry.ref.id : null;
  const country = useGalaxyStore((s) => (id === null ? undefined : s.countries.get(id)));
  if (tab !== "overview" || country === undefined) return <EntityView entry={entry} />;
  return <EmpireOverview country={country} />;
}
