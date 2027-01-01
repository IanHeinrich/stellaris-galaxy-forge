import type { CountryNode } from "../../../../generated/CountryNode";
import { governmentLabel } from "../../../../lib/empires/government";
import { readableKey } from "../../../../lib/names";
import { valueOf } from "../../../../lib/read";
import { useT } from "../../../../store/app/languageStore";
import { openSystem } from "../../../../store/commands";
import { useCanEdit } from "../../../../store/fileSessionStore";
import { useGalaxyStore } from "../../../../store/galaxyStore";
import { useGameDataStore } from "../../../../store/gameDataStore";
import { retryPage, usePage } from "../../../../store/pages/usePage";
import { Icon } from "../../../parts";
import { ReadLine } from "../../../ReadLine";
import { useNamed } from "../../../useNamed";
import { PartPage } from "../../PartPage";
import { LinkRow, Properties, PropertyRow } from "../../parts";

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

/** What an empire is, apart from what can be edited: its capital, size and origin. */
export function AboutBlock({ country }: { country: CountryNode }) {
  const t = useT();
  const systemName = useGalaxyStore((s) => s.systemName);
  const editsAge = useCanEdit("pre_ftl_ages");
  const capital = country.capital_system;
  return (
    <PartPage title={t("entity.common.about")}>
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
    </PartPage>
  );
}
