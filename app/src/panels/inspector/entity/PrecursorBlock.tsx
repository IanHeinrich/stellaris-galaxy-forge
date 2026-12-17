import { Fragment, useEffect, useRef } from "react";
import type { CountryNode } from "../../../generated/CountryNode";
import type { EmpirePrecursor } from "../../../generated/EmpirePrecursor";
import type { HeldPrecursor } from "../../../generated/HeldPrecursor";
import type { PrecursorOffer } from "../../../generated/PrecursorOffer";
import type { PrecursorPlaces } from "../../../generated/PrecursorPlaces";
import {
  addOptions,
  catchUpHint,
  CHOOSE_PLANET,
  chosenPlanet,
  empireName,
  giveBlocked,
  NO_PRECURSOR_LABEL,
  notNearLine,
  OTHER_REASON,
  placeHint,
  placeLabel,
  planetOptions,
  PLANETS_FAILED,
  precursorNames,
  precursorOptions,
  PROGRESSED_REASON,
  READING_PLANETS,
  regionNearEmpire,
  type PlanetsRead,
  type PrecursorOption,
} from "../../../lib/empirePrecursors";
import type { PrecursorChoice } from "../../../lib/precursors";
import { toCss } from "../../../lib/visual/color";
import { precursorColor } from "../../../lib/visual/precursorColors";
import {
  givePrecursor,
  removePrecursor,
  useEmpirePrecursors,
  useEmpirePrecursorStore,
  usePrecursorPlanets,
  type PrecursorGiving,
} from "../../../store/empirePrecursorStore";
import { useGalaxyStore } from "../../../store/galaxyStore";
import { useOpenedPrecursors } from "../../../store/precursors";
import { EditBlock, EditNote, EditRow, PickerField } from "../../EditField";
import type { IconPickerItem } from "../../IconPicker";
import { LockedMark } from "../parts";
import { ConfirmLine } from "./ConfirmLine";

export const PRECURSOR_TITLE = "Precursors";
const ADD_LABEL = "Add precursor";
const NEEDS_GAME_DATA = "Load game data to give this empire a precursor";
const NO_PLANET_ITEM: IconPickerItem = { key: "", label: CHOOSE_PLANET };
const CHOOSE_ITEM: IconPickerItem = { key: "", label: "Choose a precursor" };

function swatch(index: number) {
  return <span className="swatch" style={{ background: toCss(precursorColor(index)) }} />;
}

function optionItem(option: PrecursorOption): IconPickerItem {
  return {
    key: option.key,
    label: option.label,
    icon: swatch(option.index),
    disabledReason: option.disabledReason,
  };
}

/** The empire's precursors with a change sent and not yet read back. */
function withGiving(held: readonly HeldPrecursor[], sent: PrecursorGiving | null): HeldPrecursor[] {
  if (sent === null) return [...held];
  const others = held.filter((one) => one.precursor !== sent.precursor);
  if (sent.change === "remove") return others;
  const kept = held.find((one) => one.precursor === sent.precursor);
  return [...others, kept ?? { kind: "given", precursor: sent.precursor }];
}

/** One precursor the empire holds: its swatch and name, then Remove, or a lock saying why it stays. */
function HeldRow({
  held,
  name,
  index,
  onRemove,
}: {
  held: HeldPrecursor;
  name: string;
  index: number | undefined;
  onRemove: () => void;
}) {
  return (
    <div className="edit-wide precursor-held-row">
      <span className="precursor-held-name">
        {index !== undefined && swatch(index)}
        {name}
      </span>
      {held.kind === "given" ? (
        <button
          type="button"
          className="link"
          title={`Take ${name} back from this empire`}
          aria-label={`Remove ${name}`}
          onClick={onRemove}
        >
          Remove
        </button>
      ) : (
        <LockedMark
          reason={held.kind === "progressed" ? PROGRESSED_REASON : OTHER_REASON}
          text="locked"
        />
      )}
    </div>
  );
}

/**
 * A human empire's precursors: each it holds, with Remove where Galaxy Forge gave it and a lock
 * where it can't be taken back, then a picker that gives one more of those with a region in this
 * save. An AI empire has none to show.
 */
export function PrecursorBlock({ country }: { country: CountryNode }) {
  const read = useEmpirePrecursors();
  const regions = useOpenedPrecursors();
  const countries = useGalaxyStore((s) => s.countries);
  const empire = read?.empires.find((e) => e.country === country.id);
  if (read === null || empire === undefined) return null;
  const options = precursorOptions(regions, read, country.id, (id) => empireName(countries, id));
  return (
    <PrecursorFields
      country={country}
      empire={empire}
      regions={regions}
      offers={read.offers}
      options={options}
    />
  );
}

function PrecursorFields({
  country,
  empire,
  regions,
  offers,
  options,
}: {
  country: CountryNode;
  empire: EmpirePrecursor;
  regions: readonly PrecursorChoice[];
  offers: readonly PrecursorOffer[];
  options: readonly PrecursorOption[];
}) {
  const box = useRef<HTMLDivElement>(null);
  const focus = useEmpirePrecursorStore((s) => s.focus);
  const settle = useEmpirePrecursorStore((s) => s.settle);
  const wait = useEmpirePrecursorStore((s) => s.wait);
  const pickPlanet = useEmpirePrecursorStore((s) => s.pickPlanet);
  const retryPlanets = useEmpirePrecursorStore((s) => s.retryPlanets);
  const giving = useEmpirePrecursorStore((s) => s.giving);
  const systems = useGalaxyStore((s) => s.systems);
  const mine = focus !== null && focus.country === country.id ? focus : null;
  const nonce = mine?.nonce;
  useEffect(() => {
    if (nonce !== undefined) box.current?.scrollIntoView?.({ block: "nearest" });
  }, [nonce]);

  const names = precursorNames(regions);
  const nameOf = (key: string) => names.get(key) ?? key;
  const indexOf = new Map(regions.map((region) => [region.key, region.index]));
  const sent = giving !== null && giving.country === country.id ? giving : null;
  const held = empire.held === null ? null : withGiving(empire.held, sent);
  const offered = held === null ? [] : addOptions(options, held);
  const chosen = mine?.chosen ?? null;
  const pending = offered.some((option) => option.key === chosen) ? chosen : null;
  const placesOf = (precursor: string | null) =>
    options.find((option) => option.key === precursor)?.places;
  const places = placesOf(pending);
  const planetFor = places === undefined ? null : pending;
  const planets = usePrecursorPlanets(country.id, planetFor);

  const give = (picked: string, body: number | null = null) => {
    settle();
    void givePrecursor(country.id, picked, body);
  };
  const pick = (picked: string) => {
    if (placesOf(picked) !== undefined) wait(country.id, picked);
    else give(picked);
  };
  const items = offered.map(optionItem);
  const current = items.find((item) => item.key === pending) ?? CHOOSE_ITEM;
  const far = (key: string) => !regionNearEmpire(systems, country.id, country.capital_system, key);
  const body = chosenPlanet(planets, mine?.body ?? null, mine?.system ?? null);
  const pendingName = pending === null ? "" : nameOf(pending);
  const blocked = places === undefined ? null : giveBlocked(planets, body, pendingName, places);
  const hint = catchUpHint(held, offers, names);

  return (
    <div ref={box} className="precursor-block">
      <EditBlock title={PRECURSOR_TITLE}>
        {held?.map((one) => (
          <Fragment key={one.precursor}>
            <HeldRow
              held={one}
              name={nameOf(one.precursor)}
              index={indexOf.get(one.precursor)}
              onRemove={() => void removePrecursor(country.id, one.precursor)}
            />
            {one.kind === "given" && far(one.precursor) && (
              <EditNote>{notNearLine(nameOf(one.precursor))}</EditNote>
            )}
          </Fragment>
        ))}
        {held?.length === 0 && (
          <div className="edit-wide precursor-held-row muted">{NO_PRECURSOR_LABEL}</div>
        )}
        <EditRow label="Add">
          <PickerField
            label={ADD_LABEL}
            title="Give this empire another precursor's chain to follow"
            disabledReason={held === null ? NEEDS_GAME_DATA : undefined}
            current={current}
            items={items}
            empty="Every precursor with a region here is this empire's already"
            onPick={pick}
          />
        </EditRow>
        {places !== undefined && <EditNote>{placeHint(pendingName, places)}</EditNote>}
        {planetFor !== null && places !== undefined && (
          <EditRow label={placeLabel(places)}>
            <PlanetField
              places={places}
              planets={planets}
              chosen={body}
              onPick={pickPlanet}
              onRetry={() => retryPlanets(country.id, planetFor)}
            />
          </EditRow>
        )}
        {pending !== null && far(pending) && <EditNote>{notNearLine(pendingName)}</EditNote>}
        {held?.some((one) => one.kind === "other") && <EditNote>{OTHER_REASON}</EditNote>}
        {hint !== null && <EditNote>{hint}</EditNote>}
      </EditBlock>
      {pending !== null && (
        <ConfirmLine
          className="precursor-confirm"
          warnings={[]}
          confirmLabel={`Give ${pendingName}`}
          confirmDisabledReason={blocked ?? undefined}
          onConfirm={() => {
            if (planetFor === null) give(pending);
            else if (blocked === null && body !== null) give(pending, body);
          }}
          onCancel={settle}
        />
      )}
    </div>
  );
}

/** The planets a waiting precursor's start can go on, nearest the empire's capital first. */
function PlanetField({
  places,
  planets,
  chosen,
  onPick,
  onRetry,
}: {
  places: PrecursorPlaces;
  planets: PlanetsRead | null;
  chosen: number | null;
  onPick: (body: number) => void;
  onRetry: () => void;
}) {
  const label = placeLabel(places);
  const listed = planets?.kind === "read" ? planets.planets : [];
  const items: IconPickerItem[] = planetOptions(listed).map((option) => ({
    key: String(option.body),
    label: option.label,
    disabledReason: option.disabledReason,
  }));
  const failed = planets?.kind === "failed" ? planets : null;
  const current =
    items.find((item) => item.key === String(chosen)) ??
    (failed === null ? NO_PLANET_ITEM : { key: "", label: PLANETS_FAILED });
  return (
    <>
      <PickerField
        label={label}
        title="The planet the precursor's story starts on"
        disabledReason={
          planets === null
            ? READING_PLANETS
            : failed === null
              ? undefined
              : `${PLANETS_FAILED}: ${failed.message}`
        }
        current={current}
        items={items}
        empty="No planet in its systems can take it"
        onPick={(key) => onPick(Number(key))}
      />
      {failed !== null && (
        <button type="button" className="link" onClick={onRetry}>
          Try again
        </button>
      )}
    </>
  );
}
