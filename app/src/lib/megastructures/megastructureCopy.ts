/**
 * What the Add megastructure menu items and dialog say: their labels, the notes on what Add
 * writes and who owns it, the Where line, a stage's line and the Add button, and the types a
 * megastructure's Type field lists.
 */
import type { MegastructureView } from "../../generated/MegastructureView";
import { megastructureName } from "./megastructureLabels";
import {
  megastructureEntries,
  type MegastructureChain,
  type MegastructureEntry,
  type MegastructureSpot,
  type MegastructureStage,
} from "./megastructurePicks";
import { entryStages } from "./megastructureStagePick";
import { isSentence, messageText, msg, t, type MessageKey, type MessageRef } from "../i18n";
import { orbitText, placementAt } from "../planetMove";
import { RING_WRITTEN } from "./ringWorldAdd";
import { capitalised } from "../text";

export const ADD_MEGASTRUCTURE_HERE_LABEL: MessageKey = "megastructures.add_here";
export const ADD_MEGASTRUCTURE_LABEL: MessageKey = "megastructures.add";
export const MEGASTRUCTURES_NEED_GAME_DATA: MessageKey = "megastructures.needs_game_data";
export const NO_MEGASTRUCTURE_FITS: MessageKey = "megastructures.no_fits";

/** Why a scenario places nothing on a planet or moon the game rolls. */
export const ROLLED_BODY_REFUSAL: MessageKey = "megastructures.rolled_body_refusal";
/** Why a scenario places nothing on any other body. */
export const MAIN_STAR_ONLY: MessageKey = "megastructures.main_star_only";
/** What the dialog says while it asks the save what goes at the spot. */
export const READING_FITS: MessageKey = "megastructures.reading_fits";

/** Why Add wrote nothing: the dialog hadn't read where the megastructure stands. */
export const NOT_PLACED: MessageKey = "megastructures.not_placed";

/** What the dialog says when it can't learn what goes at the spot. */
export function fitsUnread(why: string): string {
  return t("megastructures.fits_unread", { why });
}

/** Why the save refuses a stage, as a sentence: the core's reason, capitalised and stopped. */
export function refusalSentence(reason: MessageRef): string {
  const sentence = isSentence(reason.key) ? reason : msg("core.sentence", { text: reason });
  return capitalised(messageText(sentence));
}

/** What the dialog says before Add. */
export const WRITTEN_FINISHED: MessageKey = "megastructures.written_finished";
/**
 * What the dialog says before Add of a type whose finished stage is a habitat, in a system an
 * empire owns when `owned`.
 */
export function writtenAsHabitat(owned: boolean): string {
  return t(
    owned ? "megastructures.habitat_written_owned" : "megastructures.habitat_written_unowned",
  );
}
/** What the dialog says of a habitat's owner. */
export const HABITAT_OWNER_NOTE: MessageKey = "megastructures.habitat_owner_note";
/** What the dialog says of the owner of the major orbital that comes with a habitat. */
export const HABITAT_ORBITAL_OWNER_NOTE: MessageKey = "megastructures.habitat_orbital_owner_note";
/** Why a habitat comes with no major orbital. */
export const HABITAT_ORBITAL_HOST_TAKEN: MessageKey = "megastructures.habitat_orbital_host_taken";
/**
 * What the dialog says of the major orbital that comes with a habitat, in a system an empire
 * owns when `owned`, and `hostTaken` when the habitat's host has an orbital already.
 */
export function habitatOrbitalNote(owned: boolean, hostTaken: boolean): string {
  if (hostTaken) return t(HABITAT_ORBITAL_HOST_TAKEN);
  return t(owned ? "megastructures.orbital_added_owned" : "megastructures.orbital_added_unowned");
}

/** What the dialog calls a ring world, its tile that adds the whole ring, and the list's summary of it. */
export const RING_WORLD_LABEL: MessageKey = "megastructures.ring_world";
export const RING_STAGE: MessageKey = "megastructures.ring_stage";
export const RING_WORLD_SUMMARY: MessageKey = "megastructures.ring_world_summary";

export const BASE_GAME: MessageKey = "megastructures.base_game";
export const UNNAMED_TYPES: MessageKey = "megastructures.unnamed_types";

/**
 * The heading the list shows `entry` under: its mod's name, `Base game`, or
 * `Unnamed megastructures` for one the game names nothing of, which the list shows last.
 */
export function entryHeading(entry: MegastructureEntry): string {
  return entry.unnamed ? t(UNNAMED_TYPES) : (entry.section ?? t(BASE_GAME));
}

/** What a stage's short name falls back to for the last stage of a chain. */
export const FINISHED: MessageKey = "megastructures.finished";

/** Whether `stage` is told by its place in a build chain of more than one stage. */
const numbered = (stage: MegastructureStage, chain: MegastructureChain) =>
  chain.kind === "build" && stage.count > 1;

/**
 * `Stage 3 of 4: Maturity`, or `Stage 3 of 4` for one without a name of its own; null for a chain
 * of one, a ruins row or a variant's row.
 */
export function stageLine(stage: MegastructureStage, chain: MegastructureChain): string | null {
  if (!numbered(stage, chain)) return null;
  const { index, count, short } = stage;
  return stage.numberedShort === true
    ? t("megastructures.stage_place", { index, count })
    : t("megastructures.stage_line", { index, count, short });
}

/**
 * The Add button's text: `Add Maturity, stage 3 of 4`, with the stage's full name for a finished
 * one; `Add <name>` for a chain of one, a ruins row or a variant's row.
 */
export function addLabel(stage: MegastructureStage, chain: MegastructureChain): string {
  if (!numbered(stage, chain)) return t("megastructures.add_label", { name: stage.label });
  const name = stage.finishedShort === true ? stage.label : stage.short;
  return t("megastructures.add_stage_label", { name, index: stage.index, count: stage.count });
}

/** What the dialog says of the owner a new megastructure gets. */
export const OWNER_NOTE: MessageKey = "megastructures.owner_note";
export const NO_OWNER: MessageKey = "megastructures.no_owner";
export const NO_OWNER_NOTE: MessageKey = "megastructures.no_owner_note";

/**
 * The dialog's Owner line: who the megastructure goes to, `ownerName` naming the empire that owns
 * the system, and the note after it. `orbitHosted` when a habitat's major orbital comes with it.
 */
export function ownerLine(
  habitat: boolean,
  owner: number | null,
  ownerName: string | null,
  orbitHosted: boolean,
): { name: string; note: string } {
  if (habitat) {
    const note =
      orbitHosted && owner !== null
        ? t("megastructures.habitat_owner_orbital_note")
        : t(HABITAT_OWNER_NOTE);
    return { name: t(NO_OWNER), note };
  }
  if (owner === null) return { name: t(NO_OWNER), note: t(NO_OWNER_NOTE) };
  return {
    name: ownerName ?? t("megastructures.empire_fallback", { id: String(owner) }),
    note: t(OWNER_NOTE),
  };
}

/** What the type being added is, as the dialog's closing line tells it. */
export interface AddedKind {
  ring: boolean;
  habitat: boolean;
  /** A habitat whose type adds a major orbital at its host. */
  orbital: boolean;
  /** A megastructure of one stage, such as a ruin, which has no stage to say it is added at. */
  oneStage: boolean;
}

/**
 * The dialog's closing line: what Add writes, in a system an empire owns when `owned`, with
 * `orbitHosted` when a habitat's major orbital comes with it, and `planetNote`, what happens to the
 * planet the megastructure changes, after anything but a ring world. A megastructure of one stage
 * has only the planet's note, or nothing.
 */
export function footerLine(
  kind: AddedKind,
  owned: boolean,
  orbitHosted: boolean,
  planetNote: string,
): string {
  const written = kind.ring
    ? t(RING_WRITTEN)
    : kind.habitat
      ? writtenAsHabitat(owned)
      : kind.oneStage
        ? ""
        : t(WRITTEN_FINISHED);
  const orbital = kind.habitat && kind.orbital ? ` ${habitatOrbitalNote(owned, !orbitHosted)}` : "";
  return `${written}${orbital}${kind.ring ? "" : planetNote}`.trim();
}

/** What the dialog says of a type it has no model for. */
export const NO_MODEL: MessageKey = "megastructures.no_model";
export const NO_MODEL_NOTE: MessageKey = "megastructures.no_model_note";

/**
 * The notice after an add that left out effects of its construction: `unsure` the editor could not
 * tell apply, `unwritten` that apply but that it does not write. Null when it left out none.
 */
export function leftOutNotice(name: string, unsure: number, unwritten: number): string | null {
  if (unsure === 0 && unwritten === 0) return null;
  const parts = [t("megastructures.left_out_added", { name })];
  if (unsure > 0) parts.push(t("megastructures.left_out_unsure", { n: unsure }));
  if (unwritten > 0) parts.push(t("megastructures.left_out_unwritten", { n: unwritten }));
  return parts.join(" ");
}

/** The dialog's Where line: around the body, or where in the system the row stands. */
export function whereText(spot: MegastructureSpot, bodyName: string | undefined): string {
  if (spot.kind === "body") {
    return t("megastructures.where_around", { body: bodyName ?? `#${spot.body}` });
  }
  const at = placementAt(spot.x, spot.y);
  return t("megastructures.where_at", { orbit: orbitText(at) });
}

/** One type a megastructure may change to, as its Type field lists it. */
export interface TypeChoice {
  key: string;
  /** What it is on its own: `Dyson Sphere — Stage 3 of 6: Initial`. */
  label: string;
  /** What it is in the list: `Stage 3 of 6: Initial`. */
  line: string;
  /** The heading it stands under; none where all are of one megastructure. */
  group?: string;
}

/**
 * The types a megastructure of type `current` may change to, `kinds`, in the order the Add
 * megastructure dialog lists them: `current`'s megastructure first, then the others, each row by
 * row and stage by stage, named as the dialog names a stage (`Dyson Sphere — Stage 3 of 6:
 * Initial`). A type the dialog lists under no megastructure follows, by its name. Where there are
 * several megastructures, each has a heading, and those of none share the last.
 */
export function typeChoices(
  kinds: readonly string[],
  current: string,
  types: ReadonlyMap<string, MegastructureView>,
  names: ReadonlyMap<string, string>,
): TypeChoice[] {
  const offered = new Map(kinds.map((kind) => [kind, { variant: kind, refusal: null }]));
  const entries = megastructureEntries(types, names, offered);
  const own = entries.filter((entry) => entryStages(entry).some((stage) => stage.key === current));
  const ordered = [...own, ...entries.filter((entry) => !own.includes(entry))];
  const choices = ordered.flatMap((entry) =>
    entry.chains.flatMap((chain) =>
      chain.stages
        .filter((stage) => !stage.ring && kinds.includes(stage.key))
        .map((stage) => {
          const place = stageLine(stage, chain);
          const label =
            place === null
              ? stage.label
              : t("megastructures.type_choice", { entry: entry.label, stage: place });
          return { key: stage.key, label, line: place ?? stage.label, group: entry.label };
        }),
    ),
  );
  const listed = new Set(choices.map((choice) => choice.key));
  const rest = kinds
    .filter((kind) => !listed.has(kind))
    .map((kind) => ({ key: kind, name: megastructureName(kind, names) }))
    .sort((a, b) => a.name.localeCompare(b.name))
    .map(({ key, name }) => ({
      key,
      label: name,
      line: name,
      group: t("megastructures.type_group_other"),
    }));
  const headed = new Set(choices.map((choice) => choice.group)).size > 1;
  return [...choices, ...rest].map((choice) => (headed ? choice : { ...choice, group: undefined }));
}
