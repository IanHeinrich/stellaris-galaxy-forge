import { FlagsBlock } from "../../flags/FlagsBlock";
import type { CountryNode } from "../../../../generated/CountryNode";
import { empireFlagKey } from "../../../../lib/details/fleets";
import { governmentLabel } from "../../../../lib/empires/government";
import { readableKey, templateName } from "../../../../lib/names";
import { valueOf } from "../../../../lib/read";
import { applyOp } from "../../../../store/editor/editorEdits";
import { useCanEdit } from "../../../../store/fileSessionStore";
import { useGalaxyStore } from "../../../../store/galaxyStore";
import { useGameDataStore } from "../../../../store/gameDataStore";
import { useT } from "../../../../store/app/languageStore";
import { openSystem } from "../../../../store/commands";
import { useInspectorStore, type Entry } from "../../../../store/inspectorStore";
import { retryPage, usePage } from "../../../../store/pages/usePage";
import { EditBlock, EditKey, EditRow, TextField } from "../../../EditField";
import { ReadLine } from "../../../ReadLine";
import { useNamed } from "../../../useNamed";
import { useOwnerCss } from "../../ownerCss";
import { Icon } from "../../../parts";
import { PageHead } from "../../PageHead";
import { BlockTitle, LinkRow, Properties, PropertyRow } from "../../parts";
import { EntityView } from "../EntityView";
import { FlagFields, MapColorFields } from "./EmpireFlagBlock";
import { GovernmentBlock } from "./GovernmentBlock";
import { LeadersBlock } from "../leaders/LeadersBlock";
import { MapKnowledgeBlock } from "./MapKnowledgeBlock";
import { PreFtlBlock } from "./PreFtlBlock";
import { PrecursorBlock } from "./PrecursorBlock";
import { SpeciesBlock } from "../leaders/SpeciesBlock";
import { StoredResourcesBlock } from "./StoredResourcesBlock";
import "../entity.css";

/** A save empire's name, as the game shows it: what the player types is written as it stands. */
function NameFields({ country }: { country: CountryNode }) {
  const t = useT();
  const shown = templateName(country);
  const rename = (typed: string) => {
    const name = typed.trim();
    if (name !== "" && name !== shown) applyOp({ type: "RenameEmpire", country: country.id, name });
  };
  return (
    <EditBlock title={t("entity.country.empire")}>
      <EditRow label={t("core.field.name")}>
        <TextField
          kind="text"
          label={t("entity.country.empire_name")}
          title={t("entity.country.empire_name_hint")}
          value={shown}
          onCommit={rename}
        />
      </EditRow>
    </EditBlock>
  );
}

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
    <>
      <BlockTitle>{t("entity.common.about")}</BlockTitle>
      <Properties>
        {capital === null ? (
          <PropertyRow label={t("entity.country.capital")}>{t("entity.country.none")}</PropertyRow>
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
    </>
  );
}

/** A save empire's own page: what can be edited first, then what it is. */
function EmpireOverview({ country }: { country: CountryNode }) {
  const color = useOwnerCss(country.id) ?? undefined;
  const flag = empireFlagKey(country);
  return (
    <>
      <PageHead
        className="ins-country-head"
        icon={
          <Icon
            className="ins-emblem"
            keys={flag === null ? [] : [flag]}
            style={{ background: color }}
          />
        }
        name={templateName(country)}
        id={country.id}
      />
      <NameFields country={country} />
      <PreFtlBlock country={country} />
      <StoredResourcesBlock key={country.id} country={country.id} />
      <LeadersBlock key={`leaders:${country.id}`} country={country.id} />
      <SpeciesBlock key={`species:${country.id}`} country={country.id} />
      <GovernmentBlock country={country.id} />
      <PrecursorBlock country={country} />
      <FlagFields country={country} />
      <MapColorFields country={country} />
      <FlagsBlock
        holder={{ kind: "country", country: country.id }}
        flags={country.flags}
        system={null}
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
