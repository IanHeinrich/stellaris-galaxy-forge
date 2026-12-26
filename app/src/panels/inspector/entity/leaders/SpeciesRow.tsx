import type { NameTemplate } from "../../../../generated/NameTemplate";
import { capabilityFor } from "../../../../lib/entities";
import { speciesName } from "../../../../lib/names";
import { useT } from "../../../../store/app/languageStore";
import { DrillLink, DrillRow } from "../../parts";
import { useOpenEntity } from "../useEntity";

/** A species as a list names it. */
export interface ListedSpecies {
  id: number;
  name: NameTemplate;
  pops: number;
}

function SpeciesId({ id }: { id: number }) {
  return <span className="muted mono">#{id}</span>;
}

/** Whoever has pops, and how many, opening their page; `line` stands under the name. */
export function PopsRow({
  name,
  id,
  line,
  pops,
  opens,
  title,
  onOpen,
}: {
  name: string;
  /** Shown beside a name that others in the list have. */
  id?: number;
  line?: string;
  pops: string;
  opens: "country" | "species";
  title: string;
  onOpen(): void;
}) {
  return (
    <DrillRow
      className="ins-prow ins-pops"
      requires={capabilityFor(opens)}
      title={title}
      onOpen={onOpen}
    >
      <span>
        <span className="l1">
          <span className="ins-leader-name" title={name}>
            {name}
          </span>
          {id !== undefined && <SpeciesId id={id} />}
        </span>
        {line !== undefined && <span className="l2">{line}</span>}
      </span>
      <span className="ins-leader-level">{pops}</span>
    </DrillRow>
  );
}

/** A species and its pops, opening its page. */
export function SpeciesRow({
  species,
  shared,
  line,
}: {
  species: ListedSpecies;
  /** The names that need an id beside them. */
  shared: ReadonlySet<string>;
  line?: string;
}) {
  const t = useT();
  const opener = useOpenEntity();
  const name = speciesName(species);
  return (
    <PopsRow
      name={name}
      id={shared.has(name) ? species.id : undefined}
      line={line}
      pops={t("counts.pop", { n: species.pops })}
      opens="species"
      title={t("entity.species.open")}
      onOpen={() => opener.open({ kind: "species", id: species.id }, name)}
    />
  );
}

/** A species among a colony's pops: its name, opening its page, and how many there are. */
export function ColonySpecies({
  species,
  shared,
}: {
  species: ListedSpecies;
  shared: ReadonlySet<string>;
}) {
  const t = useT();
  const opener = useOpenEntity();
  const name = speciesName(species);
  return (
    <span className="pl-species">
      <DrillLink
        requires={capabilityFor("species")}
        title={t("entity.species.open")}
        onOpen={() => opener.open({ kind: "species", id: species.id }, name)}
      >
        {name}
      </DrillLink>
      {shared.has(name) && <SpeciesId id={species.id} />}
      <span>{t("entity.colony.pop_count", { pops: species.pops })}</span>
    </span>
  );
}
