import { Fragment } from "react";
import type { Named } from "../../../../generated/Named";
import type { SystemDetails } from "../../../../generated/SystemDetails";
import { useGameDataStore } from "../../../../store/gameDataStore";
import type { GeometryIntent } from "../../../../lib/details/orbitIntent";
import { rounded } from "../../../../lib/details/orbits";
import { beltCarries } from "../../../../lib/details/saveGeometry";
import { useSystemGeometry } from "../../../../store/systemGeometry";
import { EditButton } from "../../../EditControls";
import { EditRow, PickerField, TextField } from "../../../EditField";
import { useGeometryEdit } from "../../useGeometryEdit";
import type { Bounds } from "../../../../generated/Bounds";
import { innerRadiusValue, radiusValue } from "../../../../lib/details/scenarioValues";
import { innerOffsetHint } from "../../../../lib/details/spawnFacts";
import { useT } from "../../../../store/languageStore";
import { LockedRow, Section } from "../../parts";
import { Hinted, StateValue } from "../../states";

const NO_KINDS: readonly Named[] = [];

function kindName(kind: string, kinds: readonly Named[]): string {
  return kinds.find((k) => k.key === kind)?.name ?? kind;
}

type Send = (intent: GeometryIntent) => void;

/**
 * A scenario's inner radius: as the game derives it from the bodies, and where the initializer
 * also writes an offset, which no game file says how it applies, the range unknown with why.
 */
function SpawnInnerRadius({ bounds, offset }: { bounds: Bounds; offset: number | null }) {
  const t = useT();
  const value = <StateValue value={innerRadiusValue(bounds, offset)} />;
  return (
    <EditRow label={t("system.belts.inner_radius")}>
      {offset === null ? (
        value
      ) : (
        <Hinted label={t("system.belts.inner_radius")} hint={innerOffsetHint(offset)}>
          {value}
        </Hinted>
      )}
    </EditRow>
  );
}

/** One belt's kind, radius and removal, each its own edit. */
function BeltRows({
  system,
  index,
  kind,
  radius,
  carries,
  kinds,
  send,
}: {
  system: number;
  index: number;
  kind: string;
  radius: number;
  /** Whether asteroids move with it. */
  carries: boolean;
  kinds: readonly Named[];
  send: Send;
}) {
  const t = useT();
  const n = index + 1;
  const kindField =
    kinds.length === 0 ? (
      <LockedRow
        label={t("system.belts.belt_n", { n })}
        reason={t("system.belts.kinds_need_game_data")}
      >
        <span className="mono">{kind}</span>
      </LockedRow>
    ) : (
      <EditRow label={t("system.belts.belt_n", { n })}>
        <PickerField
          label={t("system.belts.kind_label", { n })}
          sends="SetBeltKind"
          title={t("system.belts.kind_title")}
          current={{ key: kind, label: kindName(kind, kinds) }}
          items={kinds.map((k) => ({ key: k.key, label: k.name }))}
          onPick={(beltKind) => send({ kind: "setBeltKind", system, index, beltKind })}
        />
      </EditRow>
    );
  return (
    <>
      {kindField}
      <EditRow label={t("system.belts.radius")}>
        <span className="sys-belt-radius">
          <TextField
            kind="number"
            label={t("system.belts.radius_label", { n })}
            sends={carries ? ["SetBeltRadius", "MoveBody"] : "SetBeltRadius"}
            title={t("system.belts.radius_title")}
            value={rounded(radius)}
            onCommit={(to) => send({ kind: "setBeltRadius", system, index, radius: to })}
          />
          <EditButton
            sends="RemoveBelt"
            className="link"
            title={t("system.belts.remove_title")}
            aria-label={t("system.belts.remove_label", { n })}
            onClick={() => send({ kind: "removeBelt", system, index })}
          >
            ×
          </EditButton>
        </span>
      </EditRow>
    </>
  );
}

/**
 * A system's asteroid belts and inner radius: fields for what the system lets change, plain
 * text for the rest. A scenario system's radii are ranges where the game draws them.
 */
export function BeltSection({ details }: { details: SystemDetails }) {
  const t = useT();
  const system = details.id;
  const { layout, editing, frame } = useSystemGeometry(system);
  const kinds = useGameDataStore((s) => s.summary?.belt_kinds ?? NO_KINDS);
  // A refusal shows under the inner radius, or under the belt whose edit it refused.
  const { send, note } = useGeometryEdit<"inner" | number>(system);
  const belts = layout.belts;
  const inner = details.inner_radius;
  const spawnInner = details.spawn?.inner_radius;
  const radii = details.spawn?.belt_radii;
  if (inner === null && spawnInner === undefined && belts.length === 0) return null;
  const sender =
    (at: "inner" | number): Send =>
    (intent) =>
      send(intent, at);
  return (
    <Section id="system.belts" title={t("system.belts.title")} count={belts.length}>
      <div className="edit-grid">
        {inner !== null && (
          <EditRow label={t("system.belts.inner_radius")}>
            {editing.innerRadius ? (
              <TextField
                kind="number"
                label={t("system.belts.inner_radius")}
                sends="SetInnerRadius"
                title={t("system.belts.inner_radius_title", {
                  floor: String(Math.ceil(editing.innerFloor)),
                })}
                value={rounded(layout.innerRadius)}
                onCommit={(radius) => sender("inner")({ kind: "innerRadius", system, radius })}
              />
            ) : (
              rounded(inner)
            )}
          </EditRow>
        )}
        {inner === null && spawnInner !== undefined && (
          <SpawnInnerRadius
            bounds={spawnInner}
            offset={details.spawn?.inner_radius_offset ?? null}
          />
        )}
        {note("inner")}
        {belts.map((belt, index) =>
          editing.belts ? (
            <Fragment key={index}>
              <BeltRows
                system={system}
                index={index}
                kind={belt.kind}
                radius={belt.radius}
                carries={beltCarries(frame, belt.radius)}
                kinds={kinds}
                send={sender(index)}
              />
              {note(index)}
            </Fragment>
          ) : (
            <EditRow key={index} label={kindName(belt.kind, kinds)}>
              {t("system.belts.radius_word")}{" "}
              {radii?.[index] === undefined ? (
                rounded(belt.radius)
              ) : (
                <StateValue value={radiusValue(radii[index])} />
              )}
            </EditRow>
          ),
        )}
      </div>
    </Section>
  );
}
