import { useMemo, useState } from "react";
import type { RelicsView } from "../../../../generated/RelicsView";
import { relicEffects, relicLabel } from "../../../../lib/empires/relics";
import { useT } from "../../../../store/app/languageStore";
import { moveRelic, removeRelic } from "../../../../store/empires/relicPickerStore";
import { useGameDataStore } from "../../../../store/gameDataStore";
import { EditNote } from "../../../EditField";
import { Icon } from "../../../parts";
import { EmpireField } from "../../EmpireField";
import { FoldBlock } from "../../FoldBlock";
import { Empty } from "../../parts";
import { useEveryEmpire } from "../../useEmpireChoices";
import { PageBlock } from "../PageBlock";
import { PickedCardRow } from "../picker/PickedCardRow";
import { EntityPicker } from "../picker/EntityPicker";
import { RELIC_PICKER } from "./RelicPicker";

/** The empires a relic can go to: all but its own and those that have one. */
function MoveTo({
  country,
  relic,
  view,
  bound,
  onDone,
}: {
  country: number;
  relic: string;
  view: RelicsView;
  bound: boolean;
  onDone: () => void;
}) {
  const t = useT();
  const every = useEveryEmpire();
  const has = new Set(
    view.elsewhere.filter(({ relics }) => relics.includes(relic)).map((empire) => empire.country),
  );
  return (
    <>
      <EmpireField
        label={t("entity.relics.move_to")}
        empires={every.filter(({ id }) => id !== country && !has.has(id))}
        current={null}
        none={t("entity.relics.pick_empire")}
        onPick={(to) => {
          onDone();
          void moveRelic(relic, country, to);
        }}
      />
      {bound && <EditNote>{t("entity.relics.event_bound")}</EditNote>}
    </>
  );
}

/** A relic the empire has: what it does on hover, with the way to another empire and off this one. */
function RelicRow({
  country,
  relic,
  view,
  moving,
  onMove,
}: {
  country: number;
  relic: string;
  view: RelicsView;
  moving: boolean;
  onMove: (moving: boolean) => void;
}) {
  const t = useT();
  const def = useGameDataStore((s) => s.relics.get(relic));
  const name = def?.name ?? relicLabel(relic);
  return (
    <>
      <div className="edit-wide">
        <PickedCardRow
          card={{
            label: name,
            category: def?.source ?? undefined,
            effects: relicEffects(view, relic),
            description: def?.description ?? undefined,
          }}
          art={<Icon keys={def?.icon == null ? [] : [def.icon]} />}
          lines={[
            {
              className: "l2",
              text: (
                <button
                  type="button"
                  className="link in-text"
                  aria-expanded={moving}
                  aria-label={t("entity.relics.move_named", { name })}
                  onClick={() => onMove(!moving)}
                >
                  {t("entity.relics.move")}
                </button>
              ),
            },
          ]}
          remove={{
            title: t("entity.relics.remove"),
            label: t("entity.common.remove_named", { name }),
            run: () => void removeRelic(country, relic),
          }}
        />
      </div>
      {moving && (
        <MoveTo
          country={country}
          relic={relic}
          view={view}
          bound={def?.event_bound === true}
          onDone={() => onMove(false)}
        />
      )}
    </>
  );
}

function Relics({ country, view }: { country: number; view: RelicsView }) {
  const t = useT();
  const [moving, setMoving] = useState<string | null>(null);
  const target = useMemo(() => ({ key: `relics:${country}`, country, view }), [country, view]);
  return (
    <FoldBlock
      id="country.relics"
      title={t("entity.relics.title")}
      tail={String(view.held.length)}
      folded
    >
      {view.held.length === 0 && (
        <div className="edit-wide">
          <Empty>{t("entity.relics.none")}</Empty>
        </div>
      )}
      {view.held.map((relic) => (
        <RelicRow
          key={relic}
          country={country}
          relic={relic}
          view={view}
          moving={moving === relic}
          onMove={(on) => setMoving(on ? relic : null)}
        />
      ))}
      <div className="edit-wide">
        <EntityPicker kind={RELIC_PICKER} target={target} />
      </div>
    </FoldBlock>
  );
}

/** An empire's relics; nothing for a country that can have none. */
export function RelicsBlock({ country }: { country: number }) {
  const t = useT();
  return (
    <PageBlock
      kind="relics"
      ask={country}
      title={t("entity.relics.title")}
      failed={(error) => t("entity.relics.unreadable", { error })}
    >
      {(view) => <Relics country={country} view={view} />}
    </PageBlock>
  );
}
