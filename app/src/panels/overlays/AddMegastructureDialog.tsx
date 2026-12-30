import { useEffect, useMemo, useState } from "react";
import {
  NO_MEGASTRUCTURE_FITS,
  READING_FITS,
  addLabel,
  entryHeading,
  fitsUnread,
  footerLine,
  ownerLine,
  whereText,
} from "../../lib/megastructures/megastructureCopy";
import { megastructureAddForm } from "../../lib/megastructures/megastructureAddForm";
import {
  megastructureEntries,
  type MegastructureStage,
} from "../../lib/megastructures/megastructurePicks";
import {
  entryDefault,
  entryStages,
  matchingEntries,
  selectedStage,
} from "../../lib/megastructures/megastructureStagePick";
import {
  entryGroups,
  offeredAt,
  placeGroups,
  placeWords,
  ruinsApart,
  spotKey,
  spotsTaking,
  spotTaking,
} from "../../lib/megastructures/megastructureSpots";
import { orbitalComes } from "../../lib/megastructures/megastructureFits";
import {
  CLEARING_LOADING,
  clearRefusal,
  clearingUnread,
  clearingWarning,
} from "../../lib/megastructures/ringWorldAdd";
import { hostMoonsChoice, hostMoonsOf } from "../../lib/megastructures/hostMoonsAdd";
import {
  PLANET_KEPT_NOTE,
  planetChangeAt,
  planetChangeNote,
} from "../../lib/megastructures/planetChangeAdd";
import {
  megastructureDescriptionKeys,
  megastructurePreview,
  ownerCulture,
  type MegastructurePreview,
} from "../../lib/megastructures/megastructurePreview";
import { documentCapabilities } from "../../lib/capabilities";
import { entityName } from "../../lib/names";
import { failed, WAITING } from "../../lib/read";
import { useSystemNames } from "../../store/browserRows";
import { useT, useTextMemo } from "../../store/app/languageStore";
import { useDetailsStore } from "../../store/detailsStore";
import { useFileSessionStore } from "../../store/fileSessionStore";
import { useGalaxyStore } from "../../store/galaxyStore";
import { useGameDataStore, useGameTexts } from "../../store/gameDataStore";
import {
  useMegastructureAddStore,
  type MegastructureAddPrompt,
} from "../../store/megastructures/megastructureAdd";
import { useOpCheckStore } from "../../store/app/opCheckStore";
import { useSystemBodyNames } from "../useBodyName";
import { useNamed } from "../useNamed";
import { BrowseDialog } from "../browseDialog/BrowseDialog";
import { useHeadingTree } from "../browseDialog/useHeadingTree";
import { WindowFoot } from "../browseDialog/WindowFoot";
import { ReadLine } from "../ReadLine";
import { AddRow, WhereField, WherePicker } from "./AddParts";
import { HostMoonsPicks } from "./HostMoonsPicks";
import { MegastructureDetail, MegastructureStages } from "./MegastructureParts";
import { PlanetChangePicks } from "./PlanetChangePicks";
import { RingWorldPicks } from "./RingWorldPicks";
import "../panels.css";
import "./addWindows.css";

const NO_KEYS: readonly string[] = [];

/**
 * The preview of a whole ring world named as its Ring tile names its size, with no stage line and
 * no refusal, as the picks under the tiles show both.
 */
function ringPreview(
  preview: MegastructurePreview,
  stage: MegastructureStage,
): MegastructurePreview {
  return stage.ring === true
    ? { ...preview, label: stage.label, stage: null, refused: null }
    : preview;
}

/** The Add megastructure window, while it has been asked for. */
export function AddMegastructureDialog() {
  const prompt = useMegastructureAddStore((s) => s.prompt);
  return prompt === null ? null : <AddMegastructureForm prompt={prompt} />;
}

/**
 * Adds a megastructure where the system view's menu was opened, or where the player chooses in the
 * window when the system's page opened it: a megastructure picked from the
 * list and one of its stages from the tiles beside it, with what that stage is and does. It goes to
 * the system's owner, as the game gives it on load.
 */
function AddMegastructureForm({ prompt }: { prompt: MegastructureAddPrompt }) {
  const t = useT();
  const cancel = useMegastructureAddStore((s) => s.cancel);
  const add = useMegastructureAddStore((s) => s.add);
  const addRing = useMegastructureAddStore((s) => s.addRing);
  const last = useMegastructureAddStore((s) => s.last);
  const ringClear = useMegastructureAddStore((s) => s.ringClear);
  const ringSize = useMegastructureAddStore((s) => s.ringSize);
  const clearing = useMegastructureAddStore((s) => s.clearing);
  const clearingError = useMegastructureAddStore((s) => s.clearingError);
  const loadClearing = useMegastructureAddStore((s) => s.loadClearing);
  const keepPlanet = useMegastructureAddStore((s) => s.keepPlanet);
  const spotFits = useMegastructureAddStore((s) => s.fits);
  const pagePlaces = useMegastructureAddStore((s) => s.places);
  const chosen = useMegastructureAddStore((s) => s.chosen);
  const choose = useMegastructureAddStore((s) => s.choose);
  const fitsError = useMegastructureAddStore((s) => s.fitsError);
  const loadFits = useMegastructureAddStore((s) => s.loadFits);
  const { system } = prompt;
  const anywhere = prompt.spot === null;
  const form = useFileSessionStore((s) => megastructureAddForm(documentCapabilities(s)));
  const generation = useOpCheckStore((s) => s.generations.get(system) ?? 0);
  const dataVersion = useGameDataStore((s) => s.version);
  const types = useGameDataStore((s) => s.megastructureTypes);
  const names = useGameDataStore((s) => s.names);
  const countries = useGalaxyStore((s) => s.countries);
  const owner = useGalaxyStore((s) => s.systems.get(system)?.owner ?? null);
  const details = useDetailsStore((s) => s.details);
  const icons = useDetailsStore((s) => s.resourceIcons);
  const [systemName] = useSystemNames([system]);
  const bodyName = useSystemBodyNames(system);
  const typeKeys = useMemo(() => [...types.keys()], [types]);
  useNamed(typeKeys);
  const places = useMemo(() => {
    if (prompt.spot === null) return pagePlaces;
    return spotFits === null ? null : [{ spot: prompt.spot, fits: spotFits }];
  }, [prompt.spot, pagePlaces, spotFits]);
  const entries = useTextMemo(
    () =>
      places === null
        ? []
        : megastructureEntries(types, names, offeredAt(places, chosen), ringSize),
    [types, names, places, chosen, ringSize],
  );
  const [picked, setPicked] = useState<string | null>(null);
  const [query, setQuery] = useState("");
  const named = matchingEntries(entries, "");
  const ruins = ruinsApart(named, types);
  const { tree, inGroup } = useHeadingTree(
    t("overlays.megastructure.groups"),
    named,
    anywhere && places !== null
      ? (entry) => entryGroups(entry, places, types, ruins)
      : entryHeading,
    anywhere ? placeGroups() : undefined,
  );
  const visible = matchingEntries(entries, query).filter(inGroup);
  const byKey = new Map(visible.map((entry) => [entry.key, entry]));
  const found = selectedStage(entries, visible, picked, prompt.spot, last);
  // What the window opened on is a pick from then on: a reload that loses it picks no other.
  if (picked === null && found !== null) setPicked(found.stage.key);
  const text = useGameTexts(
    found === null
      ? NO_KEYS
      : megastructureDescriptionKeys(found.stage.key, found.entry, found.stage.variant),
  );
  const type = found === null ? undefined : types.get(found.stage.variant);
  const culture = ownerCulture(owner, details.values(), countries);
  const ownerCountry = owner === null ? undefined : countries.get(owner);
  // The spot the pick is added at, or the first one while nothing is picked.
  const here =
    places === null || found === null ? places?.[0] : spotTaking(places, found.stage.key, chosen);
  const spot = prompt.spot ?? here?.spot ?? null;
  const fits = here?.fits ?? null;
  const body = spot?.kind === "body" ? spot : null;
  const planetText = body === null ? undefined : bodyName(body.body)?.text;
  const orbitHosted =
    type?.habitat_orbital === true && found !== null && orbitalComes(fits, found.stage.variant);
  const ring = found?.stage.ring === true;
  const planetChange =
    found?.stage.refused === null && spot !== null ? planetChangeAt(type, spot) : null;
  const moonsChoice =
    found?.stage.refused === null && body !== null
      ? hostMoonsChoice(type, hostMoonsOf(fits, found.stage.variant))
      : null;
  const spotClass = body?.class ?? null;
  const planetNote =
    planetChange === null
      ? ""
      : ` ${keepPlanet ? t(PLANET_KEPT_NOTE) : planetChangeNote(planetText ?? t("overlays.megastructure.the_planet"), planetChange, names)}`;
  const size = found?.chain.kind === "ring" ? found.entry.size : null;
  const nameOf = (body: number) => bodyName(body)?.text ?? `#${body}`;
  const clearBlocked =
    clearingError !== null
      ? clearingUnread(clearingError)
      : clearing === null
        ? t(CLEARING_LOADING)
        : clearRefusal(clearing, nameOf);
  const clears = ring && ringClear && clearBlocked === null;
  const addable = found !== null && found.stage.refused === null && !(ring && ringClear && !clears);
  const owning = ownerLine(
    type?.habitat === true,
    owner,
    ownerCountry === undefined ? null : entityName("country", ownerCountry),
    orbitHosted,
  );
  const kind = {
    ring,
    habitat: type?.habitat === true,
    orbital: type?.habitat_orbital === true,
    oneStage: !form.oneStageFooter && found !== null && entryStages(found.entry).length === 1,
  };
  const footer = footerLine(kind, owner !== null, orbitHosted, planetNote);

  // A window for the whole system reads its spots once the system itself is read.
  const systemRead = details.get(system);
  useEffect(() => {
    void loadFits(generation);
  }, [generation, dataVersion, systemRead, loadFits]);

  useEffect(() => {
    if (ring) void loadClearing();
  }, [ring, loadClearing]);

  const confirm = () => {
    if (!addable) return;
    if (found.stage.ring) void addRing(found.stage.variant, found.stage.key);
    else void add(found.stage.variant, found.stage.key);
  };

  const stagePicks = ({ entry, stage }: NonNullable<typeof found>) => (
    <>
      <MegastructureStages
        entry={entry}
        types={types}
        culture={culture}
        current={stage.key}
        onSelect={setPicked}
        onConfirm={confirm}
      />
      {size !== null && (ring || entry.sizes.length > 1) && (
        <RingWorldPicks sizes={entry.sizes} size={size} ring={ring} clearBlocked={clearBlocked} />
      )}
      {planetChange !== null && (
        <PlanetChangePicks change={planetChange} planetClass={spotClass} names={names} />
      )}
      {moonsChoice !== null && <HostMoonsPicks kind={stage.variant} choice={moonsChoice} />}
    </>
  );
  const fitsLine = (
    <ReadLine
      read={fitsError === null ? WAITING : failed(fitsError)}
      waiting={t(READING_FITS)}
      failed={fitsUnread}
      onRetry={() => void loadFits(generation)}
    />
  );
  const unread =
    places === null
      ? fitsLine
      : entries.length === 0 && <span className="muted">{t(NO_MEGASTRUCTURE_FITS)}</span>;

  return (
    <BrowseDialog
      title={t("overlays.megastructure.title", { system: systemName })}
      className="megastructure-window"
      onClose={cancel}
      searchLabel={t("overlays.megastructure.filter")}
      query={query}
      onQuery={setQuery}
      hint={places !== null && fitsError !== null ? fitsLine : undefined}
      tree={tree}
      keys={[...byKey.keys()]}
      rows={{
        label: t("overlays.megastructure.list"),
        idPrefix: "megastructure-row-",
        rowClassName: "add-row",
        heading: (key) => entryHeading(byKey.get(key)!),
        none: t("overlays.megastructure.no_match"),
        renderRow: (key) => {
          const entry = byKey.get(key)!;
          const { portrait, label, category, summary } = entry;
          const end = anywhere && places !== null ? placeWords(entry, places) : undefined;
          return (
            <AddRow portrait={portrait} name={label} end={end}>
              {category !== null && (
                <span className="add-category muted" title={category}>
                  {category}
                </span>
              )}
              <span className="add-summary muted">{summary}</span>
            </AddRow>
          );
        },
      }}
      unread={unread}
      highlighted={found?.entry.key ?? null}
      onHighlight={(key) => {
        const entry = key === null ? undefined : byKey.get(key);
        if (entry !== undefined) setPicked(entryDefault(entry));
      }}
      onChoose={confirm}
      detail={
        <MegastructureDetail
          preview={
            found === null
              ? null
              : ringPreview(
                  megastructurePreview(
                    found.stage,
                    found.chain,
                    found.entry,
                    type,
                    names,
                    icons,
                    text,
                  ),
                  found.stage,
                )
          }
          type={type}
          culture={culture}
        >
          {found === null
            ? !unread && <div className="muted">{t("overlays.megastructure.none_selected")}</div>
            : stagePicks(found)}
          {prompt.spot !== null && <WhereField where={whereText(prompt.spot, planetText)} />}
          {anywhere && places !== null && found !== null && spot !== null && (
            <WherePicker
              spots={spotsTaking(places, found.stage.key).map((each) => ({
                key: spotKey(each.spot),
                label:
                  each.spot.kind === "space"
                    ? t("megastructures.in_space")
                    : whereText(each.spot, bodyName(each.spot.body)?.text),
              }))}
              current={spotKey(spot)}
              onPick={choose}
            />
          )}
          {form.owner && (
            <div className="field">
              <span>{t("overlays.megastructure.owner")}</span>
              <output>
                {owning.name} <span className="muted">{owning.note}</span>
              </output>
            </div>
          )}
        </MegastructureDetail>
      }
      foot={
        <WindowFoot
          note={clears && clearing !== null ? clearingWarning(clearing, nameOf) : footer}
          noteClassName={clears ? "warn" : undefined}
          action={
            found === null
              ? t("overlays.megastructure.add")
              : anywhere && spot?.kind === "space"
                ? t("browser.kind.place")
                : addLabel(found.stage, found.chain)
          }
          disabled={!addable}
          onCancel={cancel}
          onAct={confirm}
        />
      }
    />
  );
}
