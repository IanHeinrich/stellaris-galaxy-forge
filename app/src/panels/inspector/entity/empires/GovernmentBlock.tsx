import { useMemo } from "react";
import type { CivicFitView } from "../../../../generated/CivicFitView";
import type { CivicSeat } from "../../../../generated/CivicSeat";
import type { GovernmentView } from "../../../../generated/GovernmentView";
import { ethicCost, governmentLabel, reasonLines } from "../../../../lib/empires/government";
import type { MessageKey } from "../../../../lib/i18n";
import { valueOf } from "../../../../lib/read";
import { useGameDataStore } from "../../../../store/gameDataStore";
import { removeCivic, removeEthic } from "../../../../store/empires/governmentEdits";
import type { GovernmentTarget } from "../../../../store/empires/governmentPicker";
import { useT } from "../../../../store/app/languageStore";
import { retryPage, usePage } from "../../../../store/pages/usePage";
import { EditBlock, EditNote, EditRow } from "../../../EditField";
import { ReadLine } from "../../../ReadLine";
import { Icon } from "../../../parts";
import { Empty } from "../../parts";
import { civicCard } from "./civicCard";
import { CIVIC_PICKER } from "./CivicPicker";
import { ETHIC_PICKER } from "./EthicPicker";
import { PickedCardRow } from "../picker/PickedCardRow";
import type { PickedLine } from "../picker/PickedRow";
import { EntityPicker } from "../picker/EntityPicker";

function EthicRow({
  country,
  ethic,
  view,
}: {
  country: number;
  ethic: string;
  view: GovernmentView;
}) {
  const t = useT();
  const def = useGameDataStore((s) => s.ethics.get(ethic));
  const name = def?.name ?? governmentLabel(ethic);
  const last = view.held.ethics.length === 1;
  return (
    <PickedCardRow
      card={{ label: name, effects: [], description: def?.description ?? undefined }}
      art={<Icon keys={def?.icon == null ? [] : [def.icon]} />}
      lines={[]}
      remove={
        view.held.gestalt
          ? null
          : {
              title: last ? t("entity.ethics.last") : t("entity.ethics.remove"),
              label: t("entity.common.remove_named", { name }),
              run: () => void removeEthic(country, ethic),
              disabled: last,
            }
      }
    />
  );
}

/** The empire's ethics with the points they take, and the picker that adds one. */
function Ethics({ target }: { target: GovernmentTarget }) {
  const t = useT();
  const { country, view } = target;
  const defs = useGameDataStore((s) => s.ethics);
  const starts = useGameDataStore((s) => s.countryTypes.get(view.held.country_type)?.playable);
  const cost = ethicCost(view.held.ethics, defs);
  const counted = cost !== null && !view.held.gestalt;
  const points = { used: String(cost), points: String(view.ethic_points) };
  return (
    <>
      <div className="edit-wide">
        <div className="edit-block-title ins-about">
          {counted ? t("entity.ethics.title_points", points) : t("entity.ethics.title")}
        </div>
        {view.held.ethics.map((ethic) => (
          <EthicRow key={ethic} country={country} ethic={ethic} view={view} />
        ))}
        {!view.held.gestalt && <EntityPicker kind={ETHIC_PICKER} target={target} />}
      </div>
      {counted && starts === true && cost !== view.ethic_points && (
        <EditNote>{t("entity.ethics.expects", points)}</EditNote>
      )}
    </>
  );
}

/** What a civic's ✕ says: what goes with it, or why it can't go. */
const REMOVE_CIVIC = {
  none: "entity.civics.remove",
  picked: "entity.civics.remove_seat",
  unsure: "entity.civics.seat_unsure",
} as const satisfies Record<CivicSeat["kind"], MessageKey>;

function CivicRow({ country, held }: { country: number; held: CivicFitView }) {
  const t = useT();
  const def = useGameDataStore((s) => s.civics.get(held.civic));
  const name = def?.name ?? governmentLabel(held.civic);
  const lines: PickedLine[] =
    held.fit === "fails"
      ? [
          {
            className: "l3",
            text: (
              <span className="warn">
                {[t("entity.civics.inactive"), ...reasonLines(held.reasons)].join("\n")}
              </span>
            ),
          },
        ]
      : [];
  return (
    <PickedCardRow
      card={def === undefined ? { label: name, effects: [] } : civicCard(def)}
      art={<Icon keys={def?.icon == null ? [] : [def.icon]} />}
      lines={lines}
      remove={{
        title: t(REMOVE_CIVIC[held.seat.kind]),
        label: t("entity.common.remove_named", { name }),
        run: () => void removeCivic(country, held.civic),
        disabled: held.seat.kind === "unsure",
      }}
    />
  );
}

/** The empire's civics, each inactive one with the reason, and the picker that adds one. */
function Civics({ target }: { target: GovernmentTarget }) {
  const t = useT();
  const { country, view } = target;
  const held = view.held.civics.flatMap(
    (civic) => view.civics.find((each) => each.civic === civic) ?? [],
  );
  return (
    <div className="edit-wide">
      <div className="edit-block-title ins-about">{t("entity.civics.title")}</div>
      {held.length === 0 && <Empty>{t("entity.civics.none")}</Empty>}
      {held.map((civic) => (
        <CivicRow key={civic.civic} country={country} held={civic} />
      ))}
      <EntityPicker kind={CIVIC_PICKER} target={target} />
    </div>
  );
}

function Authority({ authority }: { authority: string }) {
  const t = useT();
  const def = useGameDataStore((s) => s.authorities.get(authority));
  return (
    <EditRow label={t("entity.government.authority")}>
      <span className="edit-derived">
        <Icon className="gi" keys={def?.icon == null ? [] : [def.icon]} />
        {def?.name ?? governmentLabel(authority)}
      </span>
    </EditRow>
  );
}

/** An empire's authority, ethics and civics; nothing for a country without a government. */
export function GovernmentBlock({ country }: { country: number }) {
  const t = useT();
  const read = usePage("government", country);
  const view = valueOf(read);
  const target = useMemo(
    () => (view === null ? null : { key: `government:${country}`, country, view }),
    [country, view],
  );
  if (read.kind === "failed") {
    return (
      <ReadLine
        read={read}
        waiting=""
        failed={(error) => t("entity.government.unreadable", { error })}
        className="edit-note warn"
        onRetry={retryPage("government", country)}
      />
    );
  }
  if (target === null) return null;
  const { authority } = target.view.held;
  return (
    <EditBlock title={t("entity.government.title")}>
      {authority !== null && <Authority authority={authority} />}
      <Ethics target={target} />
      <Civics target={target} />
    </EditBlock>
  );
}
