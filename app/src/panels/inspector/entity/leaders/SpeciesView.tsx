import { useMemo } from "react";
import type { SpeciesEmpire } from "../../../../generated/SpeciesEmpire";
import { ENTITY_MESSAGES } from "../../../../lib/entityMessages";
import { readableKey, sharedNames, speciesName } from "../../../../lib/names";
import { valueOf } from "../../../../lib/read";
import {
  isPutBack,
  lacksClimate,
  removeSpeciesTraitOp,
  traitNotes,
} from "../../../../lib/leaders/speciesTraits";
import { useCountryLabel } from "../../../../store/browserRows";
import { openCountry } from "../../../../store/commands";
import { applyOp } from "../../../../store/editorEdits";
import { useCanEdit, useFileSessionStore } from "../../../../store/fileSessionStore";
import { useGameDataStore } from "../../../../store/gameDataStore";
import { useInspectorStore, type Entry } from "../../../../store/inspectorStore";
import { useT } from "../../../../store/languageStore";
import type { SpeciesRead } from "../../../../store/pages/kinds";
import { retryPage, usePage } from "../../../../store/pages/usePage";
import type { SpeciesTraitTarget } from "../../../../store/traitPickerStore";
import { EditBlock, EditKey, EditNote } from "../../../EditField";
import { useNamed } from "../../../useNamed";
import { ReadLine } from "../../../ReadLine";
import { Empty, PageHead } from "../../parts";
import { EntityView } from "../EntityView";
import { FoldedRows } from "../FoldedRows";
import { EntityPicker } from "../picker/EntityPicker";
import { PopsRow, SpeciesRow } from "./SpeciesRow";
import { SPECIES_TRAIT_PICKER } from "./SpeciesTraitPicker";
import { speciesTraitCard } from "./traitCard";
import { TraitRow } from "./TraitRow";
import "../entity.css";

/** The species' card: its face, class and pops, over the background of an official. */
function Head({ species }: { species: SpeciesRead }) {
  const t = useT();
  const named = useNamed(species.class === null ? [] : [species.class], readableKey);
  const backdrop = useGameDataStore((s) => s.leaderClasses.get("official")?.background);
  return (
    <PageHead
      name={speciesName(species)}
      id={species.id}
      backdrop={backdrop}
      portrait={species.face === null ? undefined : { art: species.face.key }}
    >
      {species.class !== null && <span>{named(species.class)}</span>}
      <span>{t("counts.pop", { n: species.pops })}</span>
    </PageHead>
  );
}

/** A species' traits; where the save takes trait edits, each with its remove button, and Add trait. */
function Traits({ species }: { species: SpeciesRead }) {
  const t = useT();
  const editable = useCanEdit("species_traits");
  const views = useGameDataStore((s) => s.speciesTraits);
  const version = useFileSessionStore((s) => s.meta?.version ?? null);
  const target = useMemo(
    (): SpeciesTraitTarget => ({ key: `species-traits:${species.id}`, species }),
    [species],
  );
  const { id, traits, empires } = species;
  const notes = traitNotes(species, views);
  return (
    <EditBlock title={t("entity.species.traits_title", { count: String(traits.length) })}>
      <div className="edit-wide">
        {traits.length === 0 && <Empty>{t("entity.leader.no_traits")}</Empty>}
        {traits.map((trait, i) => {
          const view = views.get(trait);
          const removable = editable && !isPutBack(view, species);
          return (
            <TraitRow
              key={`${trait}-${i}`}
              trait={trait}
              known={view === undefined ? null : { view, card: speciesTraitCard(view) }}
              notes={notes.get(trait)}
              onRemove={removable ? () => applyOp(removeSpeciesTraitOp(id, trait)) : null}
            />
          );
        })}
      </div>
      {lacksClimate(species, views, version) && (
        <EditNote warn>{t("entity.species.no_climate")}</EditNote>
      )}
      {editable && (
        <div className="edit-wide">
          <EntityPicker kind={SPECIES_TRAIT_PICKER} target={target} />
        </div>
      )}
      {editable && empires.length > 1 && (
        <EditNote>{t("entity.species.every_empire", { count: String(empires.length) })}</EditNote>
      )}
    </EditBlock>
  );
}

function EmpireRow({ country, pops }: SpeciesEmpire) {
  const t = useT();
  const name = useCountryLabel(country);
  return (
    <PopsRow
      name={name}
      pops={t("entity.colony.pop_count", { pops })}
      opens="country"
      title={t("entity.leader.open_empire")}
      onOpen={() => openCountry(country, name)}
    />
  );
}

function SpeciesOverview({ species }: { species: SpeciesRead }) {
  const t = useT();
  const editable = useCanEdit("species_traits");
  const versions = species.relatives.filter(({ pops }) => pops > 0);
  const shared = sharedNames([species, ...versions]);
  return (
    <>
      <Head species={species} />
      <Traits species={species} />
      {species.empires.length > 0 && (
        <>
          <div className="edit-block-title ins-about">{t("entity.species.pops_by_empire")}</div>
          <FoldedRows
            list={species.empires}
            row={(empire) => <EmpireRow key={empire.country} {...empire} />}
          />
        </>
      )}
      {versions.length > 0 && (
        <>
          <div className="edit-block-title ins-about">
            {t("entity.species.other_versions", { name: speciesName(species) })}
          </div>
          <FoldedRows
            list={versions}
            row={(version) => <SpeciesRow key={version.id} species={version} shared={shared} />}
          />
        </>
      )}
      {editable && <EditKey />}
    </>
  );
}

function SpeciesPage({ entry, id }: { entry: Entry; id: number }) {
  const t = useT();
  const tab = useInspectorStore((s) => s.tab);
  useGameDataStore((s) => s.names);
  const page = usePage("species", id);
  const species = valueOf(page);
  if (tab !== "overview") {
    const label = species === null ? entry.label : speciesName(species);
    return <EntityView entry={{ ...entry, label }} />;
  }
  if (species !== null) return <SpeciesOverview key={id} species={species} />;
  return (
    <>
      <PageHead name={entry.label} id={id} />
      <ReadLine
        read={page}
        waiting={t(ENTITY_MESSAGES.reading.species)}
        failed={(error) => t(ENTITY_MESSAGES.unreadable.species, { error })}
        className="muted ins-empty"
        onRetry={retryPage("species", id)}
      />
    </>
  );
}

/** A species: its own Overview, and the generic entity view on every other tab. */
export function SpeciesView({ entry }: { entry: Entry }) {
  if (entry.ref.kind !== "species") return <EntityView entry={entry} />;
  return <SpeciesPage entry={entry} id={entry.ref.id} />;
}
