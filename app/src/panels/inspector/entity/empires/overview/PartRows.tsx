import type { CountryNode } from "../../../../../generated/CountryNode";
import { documentCapabilities } from "../../../../../lib/capabilities";
import { editsFlags } from "../../../../../lib/gameFlags";
import { useT } from "../../../../../store/app/languageStore";
import {
  COUNTRY_PARTS,
  countryPartEntry,
  type CountryPart,
} from "../../../../../store/empires/countryParts";
import { useCanEdit, useFileSessionStore } from "../../../../../store/fileSessionStore";
import { useGalaxyStore } from "../../../../../store/galaxyStore";
import { useInspectorStore } from "../../../../../store/inspectorStore";
import { PageBlock } from "../../PageBlock";
import { EmpireRow } from "./EmpireCard";

function PartRow({
  country,
  part,
  tail,
  edits = true,
}: {
  country: number;
  part: CountryPart;
  tail?: string;
  edits?: boolean;
}) {
  const t = useT();
  const open = useInspectorStore((s) => s.open);
  return (
    <EmpireRow
      title={t(COUNTRY_PARTS[part])}
      tail={tail}
      edits={edits}
      onOpen={() => open(countryPartEntry(country, part))}
    />
  );
}

/** The parts of an empire that are looked at less, a line each. */
export function PartRows({ country }: { country: CountryNode }) {
  const t = useT();
  const { id, flags, capital_system: capital } = country;
  const editable = useFileSessionStore((s) => editsFlags(documentCapabilities(s), "country"));
  const surveys = useCanEdit("surveys");
  const reveals = useCanEdit("reveal_systems");
  const systemName = useGalaxyStore((s) => s.systemName);
  return (
    <div className="empire-rows">
      {(editable || flags.length > 0) && (
        <PartRow
          country={id}
          part="flags"
          edits={editable}
          tail={flags.length === 0 ? t("flags.block.none_held") : String(flags.length)}
        />
      )}
      {(surveys || reveals) && (
        <PageBlock
          kind="knowledge"
          ask={{ country: id, systems: null }}
          title={t("entity.knowledge.title")}
          failed={(error) => t("entity.knowledge.unreadable", { error })}
        >
          {({ systems_visited: known, systems: total }) => (
            <PartRow
              country={id}
              part="knowledge"
              tail={t("entity.knowledge.systems_known", { known, total })}
            />
          )}
        </PageBlock>
      )}
      <PartRow
        country={id}
        part="about"
        edits={false}
        tail={capital === null ? undefined : systemName(capital)}
      />
    </div>
  );
}
