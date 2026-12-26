import type { ReactNode } from "react";
import type { NameTemplate } from "../../../../generated/NameTemplate";
import { capabilityFor } from "../../../../lib/entities";
import { speciesName } from "../../../../lib/names";
import { useT } from "../../../../store/app/languageStore";
import { Twisty } from "../../../Twisty";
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

/**
 * Whoever has pops, and how many; `line` stands under the name. The row opens their page, or with
 * `expanded` the rows under it.
 */
export function PopsRow({
  name,
  id,
  art,
  line,
  pops,
  opens,
  expanded,
  title,
  onOpen,
}: {
  name: string;
  /** Shown beside a name that others in the list have. */
  id?: number;
  /** Their portrait, in a list that has them. */
  art?: ReactNode;
  line?: ReactNode;
  pops: string;
  opens?: "country" | "species";
  expanded?: boolean;
  title?: string;
  onOpen(): void;
}) {
  return (
    <DrillRow
      className={art === undefined ? "ins-prow ins-pops" : "ins-prow faced"}
      requires={opens && capabilityFor(opens)}
      expanded={expanded}
      title={title}
      onOpen={onOpen}
    >
      {art !== undefined && <span className="row-face">{art}</span>}
      <span>
        <span className="l1">
          {expanded !== undefined && <Twisty open={expanded} />}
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
  numbered = false,
  art,
  line,
}: {
  species: ListedSpecies;
  /** Its id stands beside its name, which others in the list have. */
  numbered?: boolean;
  art?: ReactNode;
  line?: ReactNode;
}) {
  const t = useT();
  const opener = useOpenEntity();
  const name = speciesName(species);
  return (
    <PopsRow
      name={name}
      id={numbered ? species.id : undefined}
      art={art}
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
