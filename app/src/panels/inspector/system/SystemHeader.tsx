import type { SystemDetail } from "../../../generated/SystemDetail";
import type { SystemNode } from "../../../generated/SystemNode";
import { addedChipTitle } from "../../../lib/addSystem";
import { documentCapabilities } from "../../../lib/capabilities";
import { planetCountValue, starValue } from "../../../lib/details/scenarioValues";
import { capabilityFor } from "../../../lib/entities";
import { nodeName } from "../../../lib/names";
import { kindLabel } from "../../../lib/special";
import { useDetailsStore } from "../../../store/detailsStore";
import { deletableSystems, useEditorStore } from "../../../store/editorStore";
import { useCanEdit, useFileSessionStore } from "../../../store/fileSessionStore";
import { useT } from "../../../store/languageStore";
import { useCountryName, useSystemName } from "../../../store/browserRows";
import { useGalaxyStore } from "../../../store/galaxyStore";
import { useGameDataStore } from "../../../store/gameDataStore";
import { RemovalAction } from "../entity/PlanetRemoval";
import { useOpenEntity } from "../entity/useEntity";
import { ASSUMED_CLAIM_TITLE } from "../../../lib/ownership";
import { useOwnership } from "../../../store/ownership";
import { EditBlock, EditRow, TextField } from "../../EditField";
import { useApplyOp, useApplySymmetricOp } from "../../useApplyOp";
import { Chip, SourceChip } from "../../parts";
import { DrillLink, Swatch } from "../parts";
import { StateValue } from "../states";
import { AddedSystemBlock } from "./AddedSystemBlock";
import { kindHover } from "./sections/kindHover";
import { StarMismatchNote } from "./StarClassLine";
import { HeightRow } from "./SystemHeight";
import { OwnerBlock } from "./SystemOwner";
import { SurveyBlock } from "./SurveyBlock";
import { usePlanetCounter } from "./usePlanetCounter";
import { useStarClassLabel } from "./useStarNames";
import { renameSystemOp } from "./systemName";
import { shortcutLabel } from "../../../lib/keys";

function PositionBlock({ system }: { system: SystemNode }) {
  const t = useT();
  const applyOp = useApplySymmetricOp();
  const move = (x: number, y: number) => applyOp({ type: "MoveSystem", system: system.id, x, y });
  return (
    <EditBlock title={t("system.head.position")}>
      <EditRow label="x">
        <TextField
          kind="number"
          className="coord"
          label="x"
          sends="MoveSystem"
          value={system.x}
          decimals={2}
          onCommit={(x) => move(x, system.y)}
        />
      </EditRow>
      <EditRow label="y">
        <TextField
          kind="number"
          className="coord"
          label="y"
          sends="MoveSystem"
          value={system.y}
          decimals={2}
          onCommit={(y) => move(system.x, y)}
        />
      </EditRow>
      <HeightRow key={system.id} system={system} />
    </EditBlock>
  );
}

/** The head's name text: a scenario system with no name says the game will pick one. */
function NameText({ system }: { system: SystemNode }) {
  const t = useT();
  if (system.name.key !== "") return <>{nodeName(system.name)}</>;
  return <span className="ins-random-name">{t("system.head.random_name")}</span>;
}

/**
 * The name at the head: a field that writes it as the file states it, a literal, or the key a
 * plain system has none of. A document that cannot name a system shows text.
 */
function HeadName({ system }: { system: SystemNode }) {
  const t = useT();
  const applyOp = useApplyOp();
  const editable = useCanEdit("rename_systems");
  const unnamed = system.name.key === "";
  if (!editable) {
    return (
      <span className="name">
        <NameText system={system} />
      </span>
    );
  }
  return (
    <TextField
      kind="text"
      className="ins-name-field"
      label={t("system.head.name_label")}
      title={unnamed ? t("system.head.name_type_title") : t("system.head.rename_title")}
      sends="RenameSystem"
      placeholder={t("system.head.random_name")}
      value={system.name.key}
      display={unnamed ? undefined : nodeName(system.name)}
      onCommit={(name) => applyOp(renameSystemOp(system.id, name))}
    />
  );
}

/** The owner at the head: a link to the empire's page where the document has empires. */
function OwnerName({ id, label }: { id: number; label: string | null }) {
  const t = useT();
  const opener = useOpenEntity();
  const known = useGalaxyStore((s) => s.countries.has(id));
  if (!known || label === null) return <span>{label}</span>;
  return (
    <DrillLink
      requires={capabilityFor("country")}
      title={t("system.head.open_owner_title", { name: label })}
      onOpen={() => opener.open({ kind: "country", id }, label)}
    >
      {label}
    </DrillLink>
  );
}

export function Header({ detail }: { detail: SystemDetail }) {
  const t = useT();
  const { system } = detail;
  const select = useEditorStore((s) => s.select);
  const { owners, table } = useOwnership();
  // A clan's system is the clan's, whatever the scripts say; any other owner is the file's.
  const ownerId = owners.get(system.id) ?? system.owner;
  const countryLabel = useCountryName(ownerId);
  const owner = (ownerId === null ? undefined : table.get(ownerId)?.label) ?? countryLabel;
  const names = useGameDataStore((s) => s.names);
  const special = useGameDataStore((s) => s.special.get(system.id));
  const scenarioOwner = useGameDataStore(
    (s) => s.scenarioOwners?.owners.find((o) => o.system === system.id) ?? null,
  );
  const claimedBy = scenarioOwner?.claimed_by ?? null;
  // Where systems name their initializers, the initializer's line shows what stands here.
  const scripted = useCanEdit("scripts");
  const rolled = useCanEdit("rolled_layout");
  const deletesHeld = useCanEdit("delete_systems");
  const details = useDetailsStore((s) => s.details.get(system.id));
  const capital = details?.planets.some((p) => p.capital && p.owner === system.owner) ?? false;
  const countPlanets = usePlanetCounter();
  const counts = details && countPlanets(details);
  const starClass = names.get(system.star_class) ?? system.star_class;
  const multiple = useStarClassLabel(system, starClass);
  const starLabel = rolled ? starClass : multiple;
  const kinds = special?.kinds ?? [];
  return (
    <>
      <div className="ins-head">
        <HeadName key={system.id} system={system} />
        <span className="muted mono">#{system.id}</span>
        <button
          className="link ins-close"
          onClick={() => void select(null)}
          title={t("system.head.clear_title", { shortcut: shortcutLabel("clearSelection") })}
        >
          ×
        </button>
      </div>
      {system.name.key === "" && (
        <div className="ins-sub muted">{t("system.head.random_name_note")}</div>
      )}
      <div className="ins-sub muted">
        {starLabel !== "" && (
          <>
            <StateValue value={starValue(details?.spawn?.star, starLabel)} />
            {" · "}
          </>
        )}
        {counts !== undefined && (
          <>
            <StateValue value={planetCountValue(counts)} />
            {" · "}
          </>
        )}
        {detail.nebula
          ? t("system.head.nebula", { name: nodeName(detail.nebula.name) })
          : t("system.head.nebula_none")}
      </div>
      {!rolled && starLabel !== "" && (
        <StarMismatchNote system={system} planets={details?.planets} label={starLabel} />
      )}
      {ownerId !== null && (
        <div className="ins-line">
          <Swatch owner={ownerId} />
          <OwnerName id={ownerId} label={owner} />
          {capital && <Chip>{t("system.head.capital")}</Chip>}
          {scenarioOwner?.tier === "day_one" && (
            <Chip title={t("system.head.day_one_title")}>
              {scenarioOwner.claimed_by !== null
                ? t("system.head.day_one_claimed", { empire: scenarioOwner.claimed_by })
                : t("system.head.day_one")}
            </Chip>
          )}
          {scenarioOwner?.assumed && (
            <Chip warn title={t(ASSUMED_CLAIM_TITLE)}>
              {t("system.head.assumed")}
            </Chip>
          )}
          <SourceChip
            source={claimedBy === null ? "initializers" : "scripts"}
            title={
              claimedBy === null
                ? t("system.head.source_initializer")
                : t("system.head.source_event")
            }
          />
        </div>
      )}
      {!scripted && (kinds.length > 0 || system.added) && (
        <div className="ins-chips">
          {system.added && (
            <Chip added title={addedChipTitle(deletesHeld)}>
              {t("system.head.added")}
            </Chip>
          )}
          {kinds.map((k) => (
            <Chip key={k} kind title={kindHover(system, k)}>
              {kindLabel(k)}
            </Chip>
          ))}
        </div>
      )}
    </>
  );
}

/** Deleting a system the save already had, where the save allows it. */
function HeldSystemRemoval({ system }: { system: number }) {
  const capabilities = useFileSessionStore(documentCapabilities);
  const systems = useGalaxyStore((s) => s.systems);
  const name = useSystemName(system);
  if (deletableSystems([system], capabilities, systems)?.kind !== "held") return null;
  return <RemovalAction target={{ kind: "system", system, id: system, name }} />;
}

/** What every overview opens with: what the system is, where it sits, and its removal from a save. */
export function OverviewHead({ detail }: { detail: SystemDetail }) {
  return (
    <>
      <Header detail={detail} />
      {detail.system.added && <AddedSystemBlock key={detail.system.id} system={detail.system} />}
      <OwnerBlock key={`owner-${detail.system.id}`} system={detail.system} />
      <PositionBlock system={detail.system} />
      <SurveyBlock systems={[detail.system.id]} />
      <HeldSystemRemoval system={detail.system.id} />
    </>
  );
}
