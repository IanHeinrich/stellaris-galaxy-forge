import { useMemo } from "react";
import type { SpeciesEmpire } from "../../../../generated/SpeciesEmpire";
import { readableKey, sharedNames, speciesName } from "../../../../lib/names";
import {
  isPutBack,
  lacksClimate,
  removeSpeciesTraitOp,
  traitNotes,
} from "../../../../lib/leaders/speciesTraits";
import { useCountryLabel } from "../../../../store/browserRows";
import { openCountry } from "../../../../store/commands";
import { applyOp } from "../../../../store/editor/editorEdits";
import { useCanEdit, useFileSessionStore } from "../../../../store/fileSessionStore";
import { useGalaxyStore } from "../../../../store/galaxyStore";
import { useGameDataStore } from "../../../../store/gameDataStore";
import type { Entry } from "../../../../store/inspectorStore";
import { useT } from "../../../../store/app/languageStore";
import type { SpeciesRead } from "../../../../store/pages/kinds";
import { retryPage, usePage } from "../../../../store/pages/usePage";
import type { SpeciesTraitTarget } from "../../../../store/leaders/traitPickerStore";
import { EditBlock, EditKey, EditNote } from "../../../EditField";
import { useNamed } from "../../../useNamed";
import { InspectorList, TALL_LIST_LIMIT } from "../../InspectorList";
import { byText } from "../../listFilter";
import { PageHead } from "../../PageHead";
import { BlockTitle } from "../../parts";
import { EntityView } from "../EntityView";
import { EntityPicker } from "../picker/EntityPicker";
import { ReadPage } from "../ReadPage";
import { PopsRow, SpeciesRow } from "./SpeciesRow";
import { SPECIES_TRAIT_PICKER } from "./SpeciesTraitPicker";
import { speciesTraitCard } from "./traitCard";
import { TraitList } from "./TraitList";
import "../entity.css";

/** The species' card: its face, class and pops, over the background of an official. */
function Head({ species, name }: { species: SpeciesRead; name: string }) {
  const t = useT();
  const named = useNamed(species.class === null ? [] : [species.class], readableKey);
  const backdrop = useGameDataStore((s) => s.leaderClasses.get("official")?.background);
  return (
    <PageHead
      name={name}
      id={species.id}
      card={{
        backdrop,
        portrait: species.face === null ? undefined : { art: species.face.key },
        lines: (
          <>
            {species.class !== null && <span>{named(species.class)}</span>}
            <span>{t("counts.pop", { n: species.pops })}</span>
          </>
        ),
      }}
    />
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
        <TraitList
          traits={traits}
          rowOf={(trait) => {
            const view = views.get(trait);
            const removable = editable && !isPutBack(view, species);
            return {
              known: view === undefined ? null : { view, card: speciesTraitCard(view) },
              notes: notes.get(trait),
              onRemove: removable ? () => applyOp(removeSpeciesTraitOp(id, trait)) : null,
            };
          }}
        />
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

function SpeciesOverview({ species, name }: { species: SpeciesRead; name: string }) {
  const t = useT();
  const editable = useCanEdit("species_traits");
  const countryName = useGalaxyStore((s) => s.countryName);
  const versions = species.relatives.filter(({ pops }) => pops > 0);
  const shared = sharedNames([species, ...versions]);
  return (
    <>
      <Head species={species} name={name} />
      <Traits species={species} />
      {species.empires.length > 0 && (
        <>
          <BlockTitle>{t("entity.species.pops_by_empire")}</BlockTitle>
          <InspectorList
            id="species.empires"
            items={species.empires}
            itemKey={(empire) => empire.country}
            filter={{ pick: byText(({ country }) => [countryName(country)]) }}
            row={(empire) => <EmpireRow {...empire} />}
          />
        </>
      )}
      {versions.length > 0 && (
        <>
          <BlockTitle>{t("entity.species.other_versions", { name })}</BlockTitle>
          <InspectorList
            id="species.versions"
            items={versions}
            itemKey={(version) => version.id}
            limit={TALL_LIST_LIMIT}
            filter={{ pick: byText((version) => [speciesName(version)]) }}
            row={(version) => <SpeciesRow species={version} shared={shared} />}
          />
        </>
      )}
      {editable && <EditKey />}
    </>
  );
}

function SpeciesPage({ entry, id }: { entry: Entry; id: number }) {
  return (
    <ReadPage
      entry={entry}
      kind="species"
      read={usePage("species", id)}
      head={<PageHead name={entry.label} id={id} card={{}} />}
      onRetry={retryPage("species", id)}
    >
      {(species) => <SpeciesOverview key={id} species={species} name={entry.label} />}
    </ReadPage>
  );
}

/** A species: its own Overview, and the generic entity view on every other tab. */
export function SpeciesView({ entry }: { entry: Entry }) {
  if (entry.ref.kind !== "species") return <EntityView entry={entry} />;
  return <SpeciesPage entry={entry} id={entry.ref.id} />;
}
