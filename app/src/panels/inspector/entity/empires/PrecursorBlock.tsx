import { Fragment, useEffect, useRef } from "react";
import type { CountryNode } from "../../../../generated/CountryNode";
import type { EmpirePrecursor } from "../../../../generated/EmpirePrecursor";
import type { HeldPrecursor } from "../../../../generated/HeldPrecursor";
import type { PrecursorOffer } from "../../../../generated/PrecursorOffer";
import type { PrecursorPlaces } from "../../../../generated/PrecursorPlaces";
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
} from "../../../../lib/empires/empirePrecursors";
import { msg } from "../../../../lib/i18n";
import { failed, valueOf } from "../../../../lib/read";
import type { PrecursorChoice } from "../../../../lib/empires/precursors";
import { listed } from "../../../../lib/text";
import { toCss } from "../../../../lib/visual/color";
import { precursorColor } from "../../../../lib/visual/precursorColors";
import {
  givePrecursor,
  removePrecursor,
  useEmpirePrecursors,
  useEmpirePrecursorStore,
  usePrecursorPlanets,
  type PrecursorGiving,
} from "../../../../store/empires/empirePrecursorStore";
import { useGalaxyStore } from "../../../../store/galaxyStore";
import { useT } from "../../../../store/app/languageStore";
import { useOpenedPrecursors } from "../../../../store/precursors";
import { EditBlock, EditNote, EditRow, PickerField } from "../../../EditField";
import type { IconPickerItem } from "../../../IconPicker";
import { ReadNote } from "../../../ReadLine";
import { FoldBlock } from "../../FoldBlock";
import { LockedMark } from "../../parts";
import { openPageFold } from "../../usePageFold";
import { ConfirmLine } from "../ConfirmLine";

const SECTION = "country.precursors";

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
  const t = useT();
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
          title={t("entity.precursor.take_back", { name })}
          aria-label={t("entity.common.remove_named", { name })}
          onClick={onRemove}
        >
          {t("entity.precursor.remove")}
        </button>
      ) : (
        <LockedMark
          reason={t(held.kind === "progressed" ? PROGRESSED_REASON : OTHER_REASON)}
          text={t("entity.precursor.locked")}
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
  const t = useT();
  const read = useEmpirePrecursors();
  const unread = useEmpirePrecursorStore((s) => s.unread);
  const request = useEmpirePrecursorStore((s) => s.request);
  const regions = useOpenedPrecursors();
  const countries = useGalaxyStore((s) => s.countries);
  const empire = read?.empires.find((e) => e.country === country.id);
  if (unread !== null) {
    return (
      <EditBlock title={t("entity.precursor.title")}>
        <ReadNote read={failed(unread)} onRetry={request} />
      </EditBlock>
    );
  }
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
  const t = useT();
  const box = useRef<HTMLDivElement>(null);
  const focus = useEmpirePrecursorStore((s) => s.focus);
  const settle = useEmpirePrecursorStore((s) => s.settle);
  const wait = useEmpirePrecursorStore((s) => s.wait);
  const arrive = useEmpirePrecursorStore((s) => s.arrive);
  const pickPlanet = useEmpirePrecursorStore((s) => s.pickPlanet);
  const retryPlanets = useEmpirePrecursorStore((s) => s.retryPlanets);
  const giving = useEmpirePrecursorStore((s) => s.giving);
  const systems = useGalaxyStore((s) => s.systems);
  const mine = focus !== null && focus.country === country.id ? focus : null;
  const arriving = mine?.arriving === true;
  useEffect(() => {
    if (!arriving) return;
    arrive();
    openPageFold(SECTION);
    // Once it is open, which it is by the next frame.
    requestAnimationFrame(() => box.current?.scrollIntoView({ block: "nearest" }));
  }, [arriving, arrive]);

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
  const current = items.find((item) => item.key === pending) ?? {
    key: "",
    label: t("entity.precursor.choose"),
  };
  const far = (key: string) => !regionNearEmpire(systems, country.id, country.capital_system, key);
  const body = chosenPlanet(planets, mine?.body ?? null, mine?.system ?? null);
  const pendingName = pending === null ? "" : nameOf(pending);
  const blocked = places === undefined ? null : giveBlocked(planets, body, pendingName, places);
  const hint = catchUpHint(held, offers, names);

  return (
    <div ref={box} className="precursor-block">
      <FoldBlock
        id={SECTION}
        title={t("entity.precursor.title")}
        tail={
          held === null
            ? undefined
            : held.length === 0
              ? t(NO_PRECURSOR_LABEL)
              : listed(
                  held.map((one) => nameOf(one.precursor)),
                  "comma",
                )
        }
        folded
      >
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
          <div className="edit-wide precursor-held-row muted">{t(NO_PRECURSOR_LABEL)}</div>
        )}
        <EditRow label={t("entity.precursor.add")}>
          <PickerField
            label={t("entity.precursor.add_label")}
            title={t("entity.precursor.add_hint")}
            disabledReason={held === null ? t("entity.precursor.needs_game_data") : undefined}
            current={current}
            items={items}
            empty={t("entity.precursor.all_given")}
            onPick={pick}
          />
        </EditRow>
        {places !== undefined && <EditNote>{placeHint(pendingName, places)}</EditNote>}
        {planetFor !== null && places !== undefined && (
          <PlanetField
            places={places}
            planets={planets}
            chosen={body}
            onPick={pickPlanet}
            onRetry={() => retryPlanets(country.id, planetFor)}
          />
        )}
        {pending !== null && far(pending) && <EditNote>{notNearLine(pendingName)}</EditNote>}
        {held?.some((one) => one.kind === "other") && <EditNote>{t(OTHER_REASON)}</EditNote>}
        {hint !== null && <EditNote>{hint}</EditNote>}
        {pending !== null && (
          <div className="edit-wide">
            <ConfirmLine
              tone="accent"
              warnings={[]}
              confirmLabel={t("entity.precursor.give", { name: pendingName })}
              confirmDisabledReason={blocked ?? undefined}
              onConfirm={() => {
                if (planetFor === null) give(pending);
                else if (blocked === null && body !== null) give(pending, body);
              }}
              onCancel={settle}
            />
          </div>
        )}
      </FoldBlock>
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
  planets: PlanetsRead;
  chosen: number | null;
  onPick: (body: number) => void;
  onRetry: () => void;
}) {
  const t = useT();
  const label = placeLabel(places);
  const items: IconPickerItem[] = planetOptions(valueOf(planets) ?? []).map((option) => ({
    key: String(option.body),
    label: option.label,
    disabledReason: option.disabledReason,
  }));
  const unreadWhy = (message: string) =>
    t("entity.precursor.planets_failed", { reason: msg(PLANETS_FAILED), message });
  const unread = planets.kind === "failed" ? unreadWhy(planets.message) : undefined;
  const current = items.find((item) => item.key === String(chosen)) ?? {
    key: "",
    label: t(unread === undefined ? CHOOSE_PLANET : PLANETS_FAILED),
  };
  return (
    <>
      <EditRow label={label}>
        <PickerField
          label={label}
          title={t("entity.precursor.planet_hint")}
          disabledReason={planets.kind === "waiting" ? t(READING_PLANETS) : unread}
          current={current}
          items={items}
          empty={t("entity.precursor.no_planet")}
          onPick={(key) => onPick(Number(key))}
        />
      </EditRow>
      <ReadNote read={planets} failed={unreadWhy} onRetry={onRetry} />
    </>
  );
}
