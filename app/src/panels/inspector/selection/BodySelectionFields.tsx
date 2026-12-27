import { useMemo, useState, type ReactNode } from "react";
import type { DocumentKind } from "../../../generated/DocumentKind";
import type { SystemDetails } from "../../../generated/SystemDetails";
import { documentCapabilities } from "../../../lib/capabilities";
import {
  addDepositWarnings,
  depositSpread,
  modifierSpread,
  removeDepositWarnings,
  ringSpread,
  skipLine,
  spreadLine,
  takers,
  type BodyField,
  type DepositSpread,
  type SelectedBody,
} from "../../../lib/details/bodiesEdit";
import { bodyClassName } from "../../../lib/details/labels";
import { keptSpread } from "../../../lib/details/orbitLines";
import type { HeldFlags } from "../../../lib/gameFlags";
import type { PickerTarget } from "../../../lib/details/picker";
import { planetPageOffers } from "../../../lib/details/planetOffers";
import { BLOCKER_ICON } from "../../../lib/details/planetPage";
import { t as translate } from "../../../lib/i18n";
import { failed } from "../../../lib/read";
import { useDetailsStore } from "../../../store/detailsStore";
import { useFileSessionStore } from "../../../store/fileSessionStore";
import type { FlagSends } from "../../../store/flagStore";
import { systemLabelOf } from "../../../store/galaxyStore";
import { useGameDataStore } from "../../../store/gameDataStore";
import { useT, useTextMemo } from "../../../store/app/languageStore";
import { bodiesEdits, type BodiesEditAdapter } from "../../../store/bodies/planetEditAdapter";
import { usePlanetDataStore } from "../../../store/bodies/planetDataStore";
import type { BodySelection } from "../../../store/sceneStore";
import { EditBlock, EditNote, EditRow, ToggleField } from "../../EditField";
import { Icon } from "../../parts";
import { Empty, Section } from "../parts";
import { BODY_SOURCES, type BodyAnswer, type BodySource } from "../entity/bodies/bodySources";
import { DEPOSIT_PICKERS } from "../entity/bodies/deposits/DepositPicker";
import { FlagSpreadBlock } from "../flags/FlagSpreadBlock";
import { MODIFIER_PICKER } from "../entity/bodies/modifiers/ModifierPicker";
import { PlanetClassField } from "../entity/bodies/class/PlanetClassField";
import { DepositRow, RemovalConfirm } from "../entity/bodies/deposits/DepositRow";
import { ModifierRowView } from "../entity/bodies/modifiers/ModifierRowView";
import { EntityPicker } from "../entity/picker/EntityPicker";
import { SpreadActions } from "../entity/RowParts";
import { SystemContentsLine } from "../entity/SystemContentsLine";
import { InspectorList } from "../InspectorList";
import { byText } from "../listFilter";
import { SizeField } from "../entity/bodies/class/SizeField";
import {
  useSelectedBodies,
  useSelectionListing,
  useStale,
  type ListedBody,
  type SelectionListing,
} from "./useSelectedBodies";
import { listed } from "../../../lib/text";

/** Which part of the page the last edit was made from, so its line shows there. */
type Part = "fields" | "deposits" | "modifiers" | "flags";

/** The line the last edit left, for the selection and the part it was made from. */
interface Note {
  selection: string;
  part: Part;
  text: string;
}

/** What `field` leaves out, under the field. */
function SkipNote({ bodies, field }: { bodies: readonly SelectedBody[]; field: BodyField }) {
  const line = skipLine(bodies, field);
  return line === null ? null : <EditNote title={line.title}>{line.text}</EditNote>;
}

/** The size the bodies share, or their range. */
function sizeRange(bodies: readonly SelectedBody[]): { min: number; max: number } | null {
  const sizes = bodies.flatMap((b) => b.summary.size ?? []);
  return sizes.length === 0 ? null : { min: Math.min(...sizes), max: Math.max(...sizes) };
}

/** The Size field's hover text: a colony among the bodies is warned about its districts. */
function sizeTitle(bodies: readonly SelectedBody[]): string {
  const colonies = bodies.filter((b) => b.summary.colonised).map((b) => b.name);
  return colonies.length === 0
    ? translate("selection.fields.size_hint")
    : translate("selection.fields.size_hint_colonies", { names: listed(colonies, "comma") });
}

/** "Ring · 1 of 4 has one". */
function ringLabel(has: number, of: number): string {
  return translate("selection.fields.ring_spread", { n: has, of: String(of) });
}

/** "Orbit line · 1 of 4 keeps one". */
function keptLabel(has: number, of: number): string {
  return translate("selection.fields.kept_spread", { n: has, of: String(of) });
}

/**
 * Size, Class, Ring and the kept orbit line for every selected body that takes each; each leaves
 * itself out where none does.
 */
function FieldsBlock({
  bodies,
  edits,
  offers,
}: {
  bodies: readonly SelectedBody[];
  edits: BodiesEditAdapter;
  offers: { size: boolean; class: boolean; ring: boolean; orbitLine: boolean };
}) {
  const t = useT();
  const sized = offers.size ? takers(bodies, "size") : [];
  const classed = offers.class ? takers(bodies, "class") : [];
  const ring = offers.ring ? ringSpread(bodies) : { has: 0, of: 0 };
  const kept = offers.orbitLine ? keptSpread(bodies.map((b) => b.summary)) : { has: 0, of: 0 };
  const size = sizeRange(sized);
  if (size === null && classed.length === 0 && ring.of === 0 && kept.of === 0) return null;
  return (
    <EditBlock title={t("selection.fields.title")}>
      {size !== null && (
        <>
          <EditRow label={t("core.field.size")}>
            <SizeField
              edits={edits}
              size={size}
              mixed={size.min !== size.max}
              title={sizeTitle(sized)}
            />
          </EditRow>
          <SkipNote bodies={bodies} field="size" />
        </>
      )}
      {classed.length > 0 && (
        <>
          <PlanetClassField
            bodies={classed.map((b) => ({
              id: b.id,
              name: b.name,
              class: b.summary.class,
              colonised: b.summary.colonised,
              moon: b.summary.moon,
            }))}
            edits={edits}
          />
          <SkipNote bodies={bodies} field="class" />
        </>
      )}
      {ring.of > 0 && (
        <>
          <ToggleField
            label={ringLabel(ring.has, ring.of)}
            title={t("selection.fields.ring_hint")}
            checked={ring.has === ring.of}
            mixed={ring.has > 0 && ring.has < ring.of}
            onChange={(on) => void edits.setRing(on)}
          />
          <SkipNote bodies={bodies} field="ring" />
        </>
      )}
      {kept.of > 0 && (
        <ToggleField
          label={keptLabel(kept.has, kept.of)}
          title={t("selection.fields.kept_hint")}
          checked={kept.has === kept.of}
          mixed={kept.has > 0 && kept.has < kept.of}
          onChange={(keep) => void edits.setKeptLine(keep)}
        />
      )}
    </EditBlock>
  );
}

/** One deposit type's row: who has it, Add to the others and Remove, with the confirm a removal may need. */
function SpreadDepositRow({
  bodies,
  spread,
  edits,
  confirming,
  setConfirming,
}: {
  bodies: readonly SelectedBody[];
  spread: DepositSpread;
  edits: BodiesEditAdapter;
  confirming: boolean;
  setConfirming: (kind: string | null) => void;
}) {
  const { group, holders } = spread;
  const t = useT();
  const lacking = bodies.length - holders.length;
  const name = group.view?.name ?? group.kind;
  const warnings = removeDepositWarnings(bodies, group.kind);
  const remove = () => {
    setConfirming(null);
    void edits.removeDeposit(group.kind);
  };
  const actions = (
    <SpreadActions
      lacking={lacking}
      holders={holders.length}
      addTitle={t("selection.deposits.add_hint", { name })}
      removeTitle={t("selection.deposits.remove_hint", { name })}
      onAdd={() => void edits.fillDeposit(group.kind)}
      onRemove={warnings.length === 0 ? remove : () => setConfirming(group.kind)}
    />
  );
  return (
    <>
      <DepositRow
        group={group}
        station={null}
        removal={null}
        spread={{ line: spreadLine(holders, bodies.length), actions }}
      />
      <RemovalConfirm
        removal={{
          warnings,
          confirming: confirming && warnings.length > 0,
          confirm: remove,
          cancel: () => setConfirming(null),
        }}
      />
    </>
  );
}

/** Every deposit type on any selected body, the blockers apart, and the pickers that add one to each body. */
function DepositsSection({
  bodies,
  edits,
  target,
  note,
}: {
  bodies: readonly SelectedBody[];
  edits: BodiesEditAdapter;
  target: PickerTarget;
  note: string | null;
}) {
  const t = useT();
  const views = usePlanetDataStore((s) => s.depositTypes);
  const [confirming, setConfirming] = useState<string | null>(null);
  const { features, blockers } = depositSpread(bodies, views);
  const extra = (key: string) => addDepositWarnings(bodies, key);
  const row = (spread: DepositSpread) => (
    <SpreadDepositRow
      bodies={bodies}
      spread={spread}
      edits={edits}
      confirming={confirming === spread.group.kind}
      setConfirming={setConfirming}
    />
  );
  const among = bodies.flatMap(({ held }) => held.deposits);
  const list = (id: string, items: readonly DepositSpread[]) => (
    <InspectorList
      id={id}
      items={items}
      itemKey={({ group }) => group.kind}
      among={among}
      filter={{ pick: byText(({ group }) => [group.view?.name ?? group.kind]) }}
      row={row}
    />
  );
  const summary = [
    t("counts.type", { n: features.length }),
    ...(blockers.length > 0 ? [t("counts.blocker", { n: blockers.length })] : []),
  ].join(" · ");
  return (
    <Section id="bodies.deposits" title={t("entity.deposits.title")} summary={summary}>
      {list("bodies.deposits", features)}
      <EntityPicker kind={DEPOSIT_PICKERS.deposits} target={target} extra={extra} />
      <div className="pl-sub-head">
        <Icon className="gi" keys={[BLOCKER_ICON]} glyph="" />
        {t("entity.deposits.blockers_heading", { count: String(blockers.length) })}
      </div>
      {list("bodies.blockers", blockers)}
      <EntityPicker kind={DEPOSIT_PICKERS.blockers} target={target} extra={extra} />
      {note !== null && <div className="muted ins-hint">{note}</div>}
    </Section>
  );
}

/** Every modifier and planet feature on any selected planet, and the picker that adds one to each. */
function ModifiersSection({
  bodies,
  edits,
  target,
  note,
}: {
  bodies: readonly SelectedBody[];
  edits: BodiesEditAdapter;
  target: PickerTarget;
  note: string | null;
}) {
  const t = useT();
  const planets = takers(bodies, "modifiers");
  const rows = modifierSpread(bodies);
  const skipped = skipLine(bodies, "modifiers");
  return (
    <Section id="bodies.modifiers" title={t("entity.modifiers.title")} count={rows.length}>
      <InspectorList
        id="bodies.modifiers"
        items={rows}
        itemKey={({ row }) => row.key}
        among={rows.flatMap(({ row, holders }) => holders.map(() => row.key))}
        filter={{ pick: byText(({ row }) => [row.view?.name ?? row.key]) }}
        row={({ row, holders }) => {
          const lacking = planets.length - holders.length;
          const name = row.view?.name ?? row.key;
          const actions = (
            <SpreadActions
              lacking={lacking}
              holders={holders.length}
              addTitle={t("selection.modifiers.add_hint", { name })}
              removeTitle={t("selection.modifiers.remove_hint", { name })}
              onAdd={() => void edits.fillModifier(row)}
              onRemove={() => void edits.removeModifier(row)}
            />
          );
          return (
            <ModifierRowView
              row={row}
              onRemove={null}
              spread={{ line: spreadLine(holders, planets.length), actions }}
            />
          );
        }}
        add={<EntityPicker kind={MODIFIER_PICKER} target={target} />}
      />
      {skipped !== null && (
        <div className="muted ins-hint" title={skipped.title}>
          {skipped.text}
        </div>
      )}
      {note !== null && <div className="muted ins-hint">{note}</div>}
    </Section>
  );
}

/**
 * Reads `bodies` from `at` on through `source`, one body to a level so each level calls its
 * source's hooks once, and hands every answer to `children`.
 */
function BodyReads({
  source,
  system,
  bodies,
  at,
  answers,
  children,
}: {
  source: BodySource;
  system: number;
  bodies: readonly ListedBody[];
  at: number;
  answers: readonly BodyAnswer[];
  children: (answers: readonly BodyAnswer[]) => ReactNode;
}) {
  const { id, listed } = bodies[at];
  const read = [...answers, source.useRead(system, id, listed)];
  if (at + 1 === bodies.length) return children(read);
  return (
    <BodyReads source={source} system={system} bodies={bodies} at={at + 1} answers={read}>
      {children}
    </BodyReads>
  );
}

/**
 * The planet page's fields for every selected body at once: Size, Class and Ring, then Deposits,
 * Modifiers and, in a save, Flags, each body read through the source of the document's kind. Each change is one
 * edit over the bodies that take it, and a line under its part says what it did and skipped until
 * the next one or the selection changes.
 */
export function BodySelectionFields({
  kind,
  selection,
  read,
}: {
  kind: DocumentKind;
  selection: BodySelection;
  read: SystemDetails | undefined;
}) {
  const t = useT();
  const listing = useSelectionListing(selection, read);
  const refused = useDetailsStore((s) => s.failed.get(selection.system));
  // Held here: the fields below remount whenever the selection's size changes.
  const [lock] = useState(() => ({ sending: false }));
  const [note, setNote] = useState<Note | null>(null);
  if (refused !== undefined) {
    return <SystemContentsLine system={selection.system} read={failed(refused)} />;
  }
  if (listing === null || read === undefined) {
    return <Empty>{t("selection.fields.reading")}</Empty>;
  }
  const fields = (answers: readonly BodyAnswer[]) => (
    <SelectedFields
      kind={kind}
      selection={selection}
      read={read}
      listing={listing}
      answers={answers}
      lock={lock}
      note={note}
      setNote={setNote}
    />
  );
  if (listing.listed.length === 0) return fields([]);
  return (
    <BodyReads
      source={BODY_SOURCES[kind]}
      system={selection.system}
      bodies={listing.listed}
      at={0}
      answers={[]}
    >
      {fields}
    </BodyReads>
  );
}

/** The fields of `BodySelectionFields`, once its bodies' sources have answered `answers`. */
function SelectedFields({
  kind,
  selection,
  read,
  listing,
  answers,
  lock,
  note,
  setNote,
}: {
  kind: DocumentKind;
  selection: BodySelection;
  read: SystemDetails;
  listing: SelectionListing;
  answers: readonly BodyAnswer[];
  /** Held while one of the edits is out, so a second click sends nothing. */
  lock: { sending: boolean };
  note: Note | null;
  setNote(note: Note | null): void;
}) {
  const t = useT();
  const answer = useSelectedBodies(listing, answers, read);
  const bodies = answer?.bodies ?? null;
  const stale = useStale(selection);
  const capabilities = useFileSessionStore((s) => documentCapabilities(s));
  const names = useGameDataStore((s) => s.names);
  const depositViews = usePlanetDataStore((s) => s.depositTypes);
  const key = `${kind}:${selection.system}:${selection.ids.join("-")}`;

  const adapters = useTextMemo(() => {
    if (bodies === null) return null;
    const context = {
      kind,
      bodies,
      system: selection.system,
      lock,
      where: systemLabelOf(selection.system),
      depositName: (deposit: string) => depositViews.get(deposit)?.name ?? deposit,
      className: (cls: string) => bodyClassName(cls, names),
    };
    const reporting = (part: Part) =>
      bodiesEdits(context, (text) =>
        setNote(text === null ? null : { selection: key, part, text }),
      );
    const flags: FlagSends = {
      lock,
      where: context.where,
      report: (text) => setNote({ selection: key, part: "flags", text }),
    };
    return {
      fields: reporting("fields"),
      deposits: reporting("deposits"),
      modifiers: reporting("modifiers"),
      flags,
    };
  }, [kind, bodies, selection.system, lock, depositViews, names, key, setNote]);

  const targets = useMemo(() => {
    if (bodies === null || adapters === null) return null;
    const classes = new Set(bodies.map((b) => b.summary.class));
    const target = (edits: BodiesEditAdapter): PickerTarget => ({
      key,
      planetClass: classes.size === 1 ? [...classes][0] : null,
      size: null,
      moon: false,
      deposits: [],
      modifiers: [],
      anomaly: null,
      spread: takers(bodies, "modifiers").map((b) => b.held.modifiers),
      edits,
    });
    return { deposits: target(adapters.deposits), modifiers: target(adapters.modifiers) };
  }, [bodies, adapters, key]);

  const flagHolders = useMemo(
    () =>
      (bodies ?? []).flatMap((b): HeldFlags[] =>
        b.summary.flags === undefined
          ? []
          : [{ holder: { kind: "body", body: b.id }, names: b.summary.flags.map((f) => f.name) }],
      ),
    [bodies],
  );

  if (answer === null || bodies === null || adapters === null || targets === null) {
    return <Empty>{t("selection.fields.reading")}</Empty>;
  }
  const unread =
    answer.unread.length === 0 ? null : (
      <div className="muted ins-hint">
        {t("selection.fields.unread", {
          n: answer.unread.length,
          names: listed(answer.unread, "comma"),
        })}
      </div>
    );
  if (answer.bodies.length === 0) return unread;
  const offers = planetPageOffers(capabilities, { star: false, ringable: true, moonHost: false });
  const noteOn = (part: Part) =>
    note !== null && note.selection === key && note.part === part ? note.text : null;
  const fieldsNote = noteOn("fields");
  return (
    <fieldset className="ins-fields" disabled={stale}>
      {unread}
      <FieldsBlock
        bodies={bodies}
        edits={adapters.fields}
        offers={{
          size: capabilities.bodies,
          class: offers.planetClass,
          ring: offers.ring,
          orbitLine: offers.orbitLine,
        }}
      />
      {fieldsNote !== null && <div className="muted ins-hint">{fieldsNote}</div>}
      {offers.deposits && (
        <DepositsSection
          bodies={bodies}
          edits={adapters.deposits}
          target={targets.deposits}
          note={noteOn("deposits")}
        />
      )}
      {offers.modifiers && takers(bodies, "modifiers").length > 0 && (
        <ModifiersSection
          bodies={bodies}
          edits={adapters.modifiers}
          target={targets.modifiers}
          note={noteOn("modifiers")}
        />
      )}
      <FlagSpreadBlock
        kind="body"
        held={flagHolders}
        system={selection.system}
        sends={adapters.flags}
      />
      {noteOn("flags") !== null && <div className="muted ins-hint">{noteOn("flags")}</div>}
    </fieldset>
  );
}
