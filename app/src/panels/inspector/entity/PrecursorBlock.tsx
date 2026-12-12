import { useEffect, useRef } from "react";
import type { CountryNode } from "../../../generated/CountryNode";
import type { EmpirePrecursor } from "../../../generated/EmpirePrecursor";
import type { PrecursorPlaces } from "../../../generated/PrecursorPlaces";
import {
  CHOOSE_PLANET,
  chosenPlanet,
  empireName,
  giveBlocked,
  heldKey,
  heldName,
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
import { templateName } from "../../../lib/names";
import type { PrecursorChoice } from "../../../lib/precursors";
import { toCss } from "../../../lib/visual/color";
import { precursorColor } from "../../../lib/visual/precursorColors";
import {
  choosePrecursor,
  useEmpirePrecursors,
  useEmpirePrecursorStore,
  usePrecursorPlanets,
} from "../../../store/empirePrecursorStore";
import { useGalaxyStore } from "../../../store/galaxyStore";
import { useOpenedPrecursors } from "../../../store/precursors";
import { EditBlock, EditNote, EditRow, PickerField } from "../../EditField";
import type { IconPickerItem } from "../../IconPicker";
import { LockedRow, Properties } from "../parts";
import { ConfirmLine } from "./ConfirmLine";

export const PRECURSOR_TITLE = "Precursor";
const NEEDS_GAME_DATA = "Load game data to give this empire a precursor";
const NO_PLANET_ITEM: IconPickerItem = { key: "", label: CHOOSE_PLANET };

function swatch(index: number) {
  return <span className="swatch" style={{ background: toCss(precursorColor(index)) }} />;
}

const NONE_ITEM: IconPickerItem = {
  key: "",
  label: NO_PRECURSOR_LABEL,
  icon: <span className="swatch swatch-none" />,
};

function optionItem(option: PrecursorOption): IconPickerItem {
  return {
    key: option.key,
    label: option.label,
    icon: swatch(option.index),
    disabledReason: option.disabledReason,
  };
}

/** A held precursor's swatch and name, as a locked or read-only row shows it. */
function HeldText({ name, index }: { name: string; index: number | undefined }) {
  return (
    <>
      {index !== undefined && swatch(index)} {name}
    </>
  );
}

/**
 * A human empire's precursor: a select of every precursor with a region in this save while it
 * has none or one Galaxy Forge gave it, else a locked row saying why it stays. An AI empire has
 * none to show.
 */
export function PrecursorBlock({ country }: { country: CountryNode }) {
  const read = useEmpirePrecursors();
  const regions = useOpenedPrecursors();
  const countries = useGalaxyStore((s) => s.countries);
  const empire = read?.empires.find((e) => e.country === country.id);
  if (read === null || empire === undefined) return null;
  return (
    <PrecursorFields
      country={country}
      empire={empire}
      regions={regions}
      options={precursorOptions(regions, read, country.id, (id) => empireName(countries, id))}
    />
  );
}

function PrecursorFields({
  country,
  empire,
  regions,
  options,
}: {
  country: CountryNode;
  empire: EmpirePrecursor;
  regions: readonly PrecursorChoice[];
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

  const { held } = empire;
  const names = precursorNames(regions);
  const indexOf = new Map(regions.map((region) => [region.key, region.index]));
  const key = heldKey(held);
  const changeable = held.kind === "none" || held.kind === "given";
  const pending = changeable && mine?.chosen && mine.chosen !== key ? mine.chosen : null;
  const placesOf = (precursor: string | null) =>
    options.find((option) => option.key === precursor)?.places;
  const places = placesOf(pending);
  const planetFor = places === undefined ? null : pending;
  const planets = usePrecursorPlanets(country.id, planetFor);

  if (held.kind === "progressed" || held.kind === "other") {
    const reason = held.kind === "progressed" ? PROGRESSED_REASON : OTHER_REASON;
    return (
      <div ref={box} className="precursor-block">
        <div className="edit-block-title">{PRECURSOR_TITLE}</div>
        <Properties>
          <LockedRow label={PRECURSOR_TITLE} reason={reason}>
            <HeldText
              name={heldName(held, names)}
              index={key === null ? undefined : indexOf.get(key)}
            />
          </LockedRow>
        </Properties>
        {held.kind === "other" && <EditNote>{reason}</EditNote>}
      </div>
    );
  }

  const sent = giving !== null && giving.country === country.id ? giving : null;
  const shown = pending ?? (sent === null ? key : sent.precursor);
  const items = [NONE_ITEM, ...options.map(optionItem)];
  const current = items.find((item) => item.key === (shown ?? "")) ?? NONE_ITEM;
  const describe = (from: string, to: string) =>
    `Changed ${templateName(country)}'s precursor from ${names.get(from) ?? from} to ${names.get(to) ?? to}`;
  const give = (picked: string | null, body: number | null = null) => {
    settle();
    void choosePrecursor(country.id, held, picked, describe, body);
  };
  const pick = (picked: string) => {
    if (placesOf(picked) !== undefined && picked !== key) wait(country.id, picked);
    else give(picked === "" ? null : picked);
  };
  const near =
    shown === null || regionNearEmpire(systems, country.id, country.capital_system, shown);
  const body = chosenPlanet(planets, mine?.body ?? null, mine?.system ?? null);
  const pendingName = pending === null ? "" : (names.get(pending) ?? pending);
  const blocked = places === undefined ? null : giveBlocked(planets, body, pendingName, places);

  return (
    <div ref={box} className="precursor-block">
      <EditBlock title={PRECURSOR_TITLE}>
        <EditRow label={PRECURSOR_TITLE}>
          <PickerField
            label={PRECURSOR_TITLE}
            title="The precursor whose chain this empire follows"
            disabledReason={held.kind === "unread" ? NEEDS_GAME_DATA : undefined}
            current={current}
            items={items}
            onPick={pick}
          />
        </EditRow>
        {places !== undefined && <EditNote>{placeHint(pendingName, places)}</EditNote>}
        {places === undefined && !near && shown !== null && (
          <EditNote>{notNearLine(names.get(shown) ?? shown)}</EditNote>
        )}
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
