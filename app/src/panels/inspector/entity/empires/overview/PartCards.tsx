import type { GovernmentView } from "../../../../../generated/GovernmentView";
import type { RelicsView } from "../../../../../generated/RelicsView";
import { precursorNames } from "../../../../../lib/empires/empirePrecursors";
import { governmentLabel } from "../../../../../lib/empires/government";
import { relicLabel } from "../../../../../lib/empires/relics";
import { failed } from "../../../../../lib/read";
import { useT } from "../../../../../store/app/languageStore";
import { countryPartEntry, type CountryPart } from "../../../../../store/empires/countryParts";
import {
  useEmpirePrecursors,
  useEmpirePrecursorStore,
} from "../../../../../store/empires/empirePrecursorStore";
import { useRelicsStore } from "../../../../../store/empires/relicsStore";
import { useGameDataStore } from "../../../../../store/gameDataStore";
import { useInspectorStore } from "../../../../../store/inspectorStore";
import { useOpenedPrecursors } from "../../../../../store/precursors";
import { EditBlock } from "../../../../EditField";
import { Icon } from "../../../../parts";
import { ReadNote } from "../../../../ReadLine";
import { PageBlock } from "../../PageBlock";
import { PrecursorSwatch } from "../PrecursorSwatch";
import { CardArt, EmpireCard, NoneHeld } from "./EmpireCard";

/** How many relics stand on a card, in two lines of it. */
const RELICS = 6;

function useOpenPart(country: number, part: CountryPart): () => void {
  const open = useInspectorStore((s) => s.open);
  return () => open(countryPartEntry(country, part));
}

/** One thing by its art, or by its name where the game data has none. */
function Held({ name, icon }: { name: string; icon: string | null | undefined }) {
  return icon == null ? <span>{name}</span> : <Icon keys={[icon]} title={name} />;
}

function Relics({ country, view: { held } }: { country: number; view: RelicsView }) {
  const t = useT();
  const open = useRelicsStore((s) => s.open);
  const defs = useGameDataStore((s) => s.relics);
  return (
    <EmpireCard
      title={t("entity.relics.title")}
      count={String(held.length)}
      window
      onOpen={() => open(country)}
    >
      {held.length === 0 ? (
        <NoneHeld />
      ) : (
        <CardArt className="relics" more={held.length - RELICS}>
          {held.slice(0, RELICS).map((relic) => {
            const def = defs.get(relic);
            return <Held key={relic} name={def?.name ?? relicLabel(relic)} icon={def?.icon} />;
          })}
        </CardArt>
      )}
    </EmpireCard>
  );
}

/** An empire's relics, which opens their window; nothing for a country that can have none. */
export function RelicsCard({ country }: { country: number }) {
  const t = useT();
  return (
    <PageBlock
      kind="relics"
      ask={country}
      title={t("entity.relics.title")}
      failed={(error) => t("entity.relics.unreadable", { error })}
    >
      {(view) => <Relics country={country} view={view} />}
    </PageBlock>
  );
}

function Government({ country, view: { held } }: { country: number; view: GovernmentView }) {
  const t = useT();
  const ethics = useGameDataStore((s) => s.ethics);
  const civics = useGameDataStore((s) => s.civics);
  return (
    <EmpireCard title={t("entity.government.title")} onOpen={useOpenPart(country, "government")}>
      {held.ethics.length + held.civics.length === 0 ? (
        <NoneHeld />
      ) : (
        <CardArt className="government">
          {held.ethics.map((key) => {
            const def = ethics.get(key);
            return <Held key={key} name={def?.name ?? governmentLabel(key)} icon={def?.icon} />;
          })}
          {held.civics.map((key) => {
            const def = civics.get(key);
            return <Held key={key} name={def?.name ?? governmentLabel(key)} icon={def?.icon} />;
          })}
        </CardArt>
      )}
    </EmpireCard>
  );
}

/** An empire's ethics and civics; nothing for a country without a government. */
export function GovernmentCard({ country }: { country: number }) {
  const t = useT();
  return (
    <PageBlock
      kind="government"
      ask={country}
      title={t("entity.government.title")}
      failed={(error) => t("entity.government.unreadable", { error })}
    >
      {(view) => <Government country={country} view={view} />}
    </PageBlock>
  );
}

/** The precursors a human empire has; nothing for an AI empire. */
export function PrecursorsCard({ country }: { country: number }) {
  const t = useT();
  const read = useEmpirePrecursors();
  const unread = useEmpirePrecursorStore((s) => s.unread);
  const request = useEmpirePrecursorStore((s) => s.request);
  const regions = useOpenedPrecursors();
  const open = useOpenPart(country, "precursors");
  const title = t("entity.precursor.title");
  if (unread !== null) {
    return (
      <EditBlock title={title}>
        <ReadNote read={failed(unread)} onRetry={request} />
      </EditBlock>
    );
  }
  const empire = read?.empires.find((each) => each.country === country);
  if (empire === undefined) return null;
  const names = precursorNames(regions);
  const indexOf = new Map(regions.map(({ key, index }) => [key, index]));
  return (
    <EmpireCard title={title} onOpen={open}>
      {empire.held === null ? null : empire.held.length === 0 ? (
        <NoneHeld />
      ) : (
        empire.held.map(({ precursor }) => {
          const index = indexOf.get(precursor);
          return (
            <div key={precursor} className="empire-precursor">
              {index !== undefined && <PrecursorSwatch index={index} />}
              {names.get(precursor) ?? precursor}
            </div>
          );
        })
      )}
    </EmpireCard>
  );
}
