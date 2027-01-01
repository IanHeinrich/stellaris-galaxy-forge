import { useState } from "react";
import type { RelicsView } from "../../generated/RelicsView";
import { relicEffects, type RelicTile } from "../../lib/empires/relics";
import { useT } from "../../store/app/languageStore";
import { addRelic, moveRelic, removeRelic } from "../../store/empires/relicsStore";
import { GameText } from "../GameText";
import { EmpireCombo } from "../inspector/EmpireField";
import { useEveryEmpire } from "../inspector/useEmpireChoices";
import { Icon } from "../parts";

/** The empires one of which is picked to take the relic, or to give it. */
function PickEmpire({
  label,
  only,
  onPick,
}: {
  label: string;
  only: (country: number) => boolean;
  onPick: (country: number) => void;
}) {
  const t = useT();
  const empires = useEveryEmpire().filter(({ id }) => only(id));
  return (
    <label className="relic-empire">
      {label}
      <EmpireCombo
        label={label}
        empires={empires}
        current={null}
        none={t("entity.relics.pick_empire")}
        onPick={onPick}
      />
    </label>
  );
}

/** What can be done with a relic the empire has: give it to another empire, or take it away. */
function HeldActions({ country, relic }: { country: number; relic: RelicTile }) {
  const t = useT();
  const [moving, setMoving] = useState(false);
  const has = new Set(relic.holders.map((holder) => holder.country));
  return (
    <>
      <div className="wall-actions">
        <button
          type="button"
          className="wall-gold"
          aria-expanded={moving}
          onClick={() => setMoving(!moving)}
        >
          {t("entity.relics.move")}
        </button>
        <button
          type="button"
          className="wall-danger"
          onClick={() => void removeRelic(country, relic.key)}
        >
          {t("entity.precursor.remove")}
        </button>
      </div>
      {moving && (
        <>
          <PickEmpire
            label={t("entity.relics.move_to")}
            only={(id) => id !== country && !has.has(id)}
            onPick={(to) => void moveRelic(relic.key, country, to)}
          />
          <EventNote relic={relic} />
        </>
      )}
    </>
  );
}

/** What can be done with one of every relic: add a new one, or move one here from an empire that has it. */
function AddActions({
  country,
  empire,
  relic,
}: {
  country: number;
  empire: string;
  relic: RelicTile;
}) {
  const t = useT();
  const { key, held, holders } = relic;
  if (held) return <p className="muted">{t("entity.relic_picker.has_it")}</p>;
  const move = (from: number) => void moveRelic(key, from, country);
  return (
    <>
      <div className="wall-actions">
        <button type="button" className="wall-gold" onClick={() => void addRelic(country, key)}>
          {t("entity.relic_picker.add_new")}
        </button>
        {holders.length === 1 && (
          <button type="button" className="wall-gold" onClick={() => move(holders[0].country)}>
            {t("entity.relic_picker.move_it", { empire })}
          </button>
        )}
      </div>
      {holders.length > 1 && (
        <PickEmpire
          label={t("entity.relic_picker.move_from", { empire })}
          only={(id) => holders.some((holder) => holder.country === id)}
          onPick={move}
        />
      )}
      <EventNote relic={relic} />
    </>
  );
}

function EventNote({ relic }: { relic: RelicTile }) {
  const t = useT();
  return relic.def?.event_bound ? <p className="muted">{t("entity.relics.event_bound")}</p> : null;
}

/** The chosen relic: its picture, who has it, what it does for the empire, and what can be done with it. */
export function RelicDetail({
  country,
  empire,
  relic,
  view,
  adding,
}: {
  country: number;
  empire: string;
  relic: RelicTile;
  view: RelicsView;
  adding: boolean;
}) {
  const t = useT();
  const { key, label, def, held, holders } = relic;
  const effects = relicEffects(view, key);
  const has =
    !adding || held
      ? empire
      : holders.length === 1
        ? t("entity.relic_picker.from", { empire: holders[0].name })
        : holders.length > 1
          ? t("entity.relic_picker.held_by", { n: holders.length })
          : null;
  return (
    <>
      <Icon className="relic-large" keys={def?.icon == null ? [] : [def.icon]} />
      <h2>{label}</h2>
      {has !== null && <div className="muted">{has}</div>}
      {def?.source != null && <div className="muted">{def.source}</div>}
      {def !== null && (
        <>
          <h3>{t("entity.relics.does")}</h3>
          {effects.length === 0 && <div className="muted">{t("entity.relics.no_effect")}</div>}
          {effects.map(({ name, amount }, i) => (
            <div key={i} className="relic-effect">
              <span>{name}</span>
              {amount !== null && <span>{amount}</span>}
            </div>
          ))}
        </>
      )}
      <h3>{t("technologies.edit.title")}</h3>
      {adding ? (
        <AddActions country={country} empire={empire} relic={relic} />
      ) : (
        <HeldActions country={country} relic={relic} />
      )}
      {def?.description != null && (
        <div className="relic-story muted">
          <GameText text={def.description} />
        </div>
      )}
    </>
  );
}
