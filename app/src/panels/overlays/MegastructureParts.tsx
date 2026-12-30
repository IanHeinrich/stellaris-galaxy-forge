import { useEffect, useId, useRef, type KeyboardEvent, type ReactNode } from "react";
import type { MegastructureView } from "../../generated/MegastructureView";
import {
  formatAmount,
  resourceAbbrev,
  resourceLabel,
  type ResourceRow,
} from "../../lib/details/resources";
import { NO_MODEL, NO_MODEL_NOTE, stageLine } from "../../lib/megastructures/megastructureCopy";
import {
  type MegastructureChain,
  type MegastructureEntry,
  type MegastructureStage,
} from "../../lib/megastructures/megastructurePicks";
import { entryStages } from "../../lib/megastructures/megastructureStagePick";
import {
  hasModel,
  megastructureThumbKeys,
  type MegastructurePreview,
} from "../../lib/megastructures/megastructurePreview";
import { useT } from "../../store/app/languageStore";
import { columnsOf, groupedGridStep } from "../gridKeys";
import { ENTER } from "../keys";
import { GameText } from "../GameText";
import { Icon } from "../parts";
import { useNamed } from "../useNamed";
import "../panels.css";
import "./addWindows.css";

/**
 * A tile's caption: its stage's short name, as the row's label already names the megastructure.
 * A megastructure of one stage has no shorter name than its own.
 */
function tileCaption(stage: MegastructureStage, chain: MegastructureChain): string {
  return chain.kind === "build" && stage.count === 1 ? stage.label : stage.short;
}

function Tile({
  stage,
  chain,
  id,
  selected,
  type,
  culture,
  onSelect,
  onConfirm,
}: {
  stage: MegastructureStage;
  chain: MegastructureChain;
  id: string;
  selected: boolean;
  type: MegastructureView | undefined;
  culture: string | null;
  onSelect: (key: string) => void;
  onConfirm: () => void;
}) {
  const t = useT();
  const refused = stage.refused !== null;
  const numbered = stageLine(stage, chain) !== null;
  return (
    <li
      id={id}
      role="option"
      className={refused ? "stage-tile listbox-option refused" : "stage-tile listbox-option"}
      aria-selected={selected}
      aria-disabled={refused || undefined}
      title={stage.refused ?? stage.label}
      onClick={() => onSelect(stage.key)}
      onDoubleClick={refused ? undefined : onConfirm}
    >
      <Icon className="stage-thumb" keys={megastructureThumbKeys(type, culture)} lazy />
      {numbered && (
        <span className="stage-count muted">
          {t("overlays.megastructure.stage_of", {
            index: String(stage.index),
            count: String(stage.count),
          })}
        </span>
      )}
      <span className="stage-caption">{tileCaption(stage, chain)}</span>
      {!hasModel(type) && <span className="stage-mark muted">{t(NO_MODEL)}</span>}
    </li>
  );
}

/**
 * The stages of the selected megastructure as tiles, each with its place in its row, one row per
 * upgrade chain with a label that tells the rows apart. A tile selects its stage; arrows move the selection, Up and Down to the
 * same column of the row above or below, and Enter adds it.
 */
export function MegastructureStages({
  entry,
  types,
  culture,
  current,
  onSelect,
  onConfirm,
}: {
  entry: MegastructureEntry;
  types: ReadonlyMap<string, MegastructureView>;
  /** The culture the models are drawn in: the system owner's, null for none. */
  culture: string | null;
  current: string;
  onSelect: (key: string) => void;
  onConfirm: () => void;
}) {
  const t = useT();
  const id = useId();
  const grid = useRef<HTMLDivElement>(null);
  const stages = entryStages(entry);
  const active = stages.findIndex((stage) => stage.key === current);
  const tileId = (key: string) => `${id}-tile-${key}`;

  useEffect(() => {
    document.getElementById(`${id}-tile-${current}`)?.scrollIntoView({ block: "nearest" });
  }, [id, current]);

  const onKey = (e: KeyboardEvent) => {
    if (e.key === ENTER) {
      if (active >= 0 && stages[active].refused === null) onConfirm();
    } else {
      const rows = entry.chains.map((chain) => ({ items: chain.stages }));
      const row = grid.current?.querySelector<HTMLElement>(".stage-row");
      const to = groupedGridStep(rows, current, e.key, row ? columnsOf(row) : 1);
      if (to === null) return;
      onSelect(to);
    }
    e.preventDefault();
    e.stopPropagation();
  };

  const row = (chain: MegastructureChain) => (
    <div
      key={chain.first}
      role="group"
      aria-label={chain.label ?? t("overlays.megastructure.stages", { name: entry.label })}
    >
      {chain.label !== null && <div className="stage-row-label muted">{chain.label}</div>}
      <ul className="stage-row" role="presentation">
        {chain.stages.map((stage) => (
          <Tile
            key={stage.key}
            stage={stage}
            chain={chain}
            id={tileId(stage.key)}
            selected={stage.key === current}
            type={types.get(stage.variant)}
            culture={culture}
            onSelect={onSelect}
            onConfirm={onConfirm}
          />
        ))}
      </ul>
    </div>
  );

  return (
    <div
      className="stage-grid"
      role="listbox"
      aria-label={t("overlays.megastructure.stages", { name: entry.label })}
      aria-activedescendant={active >= 0 ? tileId(current) : undefined}
      tabIndex={0}
      ref={grid}
      onKeyDown={onKey}
    >
      {entry.chains.map(row)}
    </div>
  );
}

function Produced({ row }: { row: ResourceRow }) {
  const t = useT();
  const named = useNamed([row.resource], resourceLabel);
  const amount = formatAmount(row.amount);
  return (
    <li>
      <Icon keys={[row.sprite]} glyph={resourceAbbrev(row.resource)} />
      {t("overlays.megastructure.produced", {
        amount: row.amount > 0 ? `+${amount}` : amount,
        resource: named(row.resource),
      })}
    </li>
  );
}

/** A titled list of lines of game text; nothing for no lines. */
function Lines({ title, lines }: { title: string; lines: string[] }) {
  if (lines.length === 0) return null;
  return (
    <div className="add-lines">
      <span className="muted">{title}</span>
      <ul>
        {lines.map((line) => (
          <li key={line}>
            <GameText text={line} />
          </li>
        ))}
      </ul>
    </div>
  );
}

/**
 * What the selected stage is: the game's picture of it or its model, its full name and stage, and
 * why the save would refuse it here; then `children`, the choices about it; then the game's
 * description, what it produces each month, what it gives its owner and what adding it also
 * writes. A part with nothing to say is left out, and all but `children` with no stage selected.
 */
export function MegastructureDetail({
  preview,
  type,
  culture,
  children,
}: {
  preview: MegastructurePreview | null;
  type: MegastructureView | undefined;
  /** The culture the model is drawn in: the system owner's, null for none. */
  culture: string | null;
  children: ReactNode;
}) {
  const t = useT();
  return (
    <aside className="browse-detail add-detail" aria-label={t("overlays.megastructure.selected")}>
      {preview !== null && (
        <>
          <div className={type?.portrait ? "add-head over" : "add-head"}>
            {type?.portrait ? (
              <Icon className="add-banner" keys={[type.portrait]} />
            ) : (
              <Icon className="add-picture" keys={megastructureThumbKeys(type, culture)} />
            )}
            <div className="add-title">
              <h2>{preview.label}</h2>
              {preview.stage !== null && <div className="muted">{preview.stage}</div>}
              {!preview.model && <p className="muted">{t(NO_MODEL_NOTE)}</p>}
            </div>
          </div>
          {preview.refused !== null && <p className="add-refusal">{preview.refused}</p>}
        </>
      )}
      {children}
      {preview !== null && (
        <>
          {preview.description !== null && (
            <p className="add-description">
              <GameText text={preview.description} />
            </p>
          )}
          {preview.produces.length > 0 && (
            <div className="add-produces">
              <span className="muted">{t("overlays.megastructure.produces")}</span>
              <ul>
                {preview.produces.map((produced) => (
                  <Produced key={produced.resource} row={produced} />
                ))}
              </ul>
            </div>
          )}
          <Lines title={t("overlays.megastructure.effects")} lines={preview.effects} />
          <Lines title={t("overlays.megastructure.also_adds")} lines={preview.writes} />
        </>
      )}
    </aside>
  );
}
