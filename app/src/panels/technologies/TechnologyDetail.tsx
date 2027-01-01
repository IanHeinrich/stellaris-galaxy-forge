import type { ReactNode } from "react";
import type { ResearchView } from "../../generated/ResearchView";
import type { TechnologyStatus } from "../../generated/TechnologyStatus";
import type { TierView } from "../../generated/TierView";
import {
  AREA_NAMES,
  barText,
  leadsTo,
  requirements,
  statusNote,
  statusText,
  UNLOCK_NAMES,
  type TechnologyRow,
} from "../../lib/technologies/technologies";
import { thousands } from "../../lib/text";
import { useT } from "../../store/app/languageStore";
import { GameText } from "../GameText";
import { TechnologyEdits } from "./TechnologyEdits";
import { TechnologyIcon } from "./Row";
import { StandingMark } from "./StandingMark";

/** How many of a long list the pane names before it counts the rest. */
const NAMED = 8;

/** The statuses whose needs are all met, or are beside the point. */
const NOTHING_MISSING: readonly TechnologyStatus[] = [
  "researching",
  "on_offer",
  "kept_on_offer",
  "can_be_offered",
  "from_events",
  "from_events_or_debris",
];
const NEVER_DEALT: readonly TechnologyStatus[] = ["from_events", "from_events_or_debris"];

const MARKS = {
  met: { look: "met", sign: "✓", label: "technologies.detail.met" },
  unmet: { look: "unmet", sign: "✗", label: "technologies.detail.unmet" },
  unknown: { look: "unknown", sign: "?", label: "technologies.detail.unknown" },
} as const;

/** One thing a technology needs, and whether the empire has it: null where the save doesn't say. */
function Check({ met, children }: { met: boolean | null; children: ReactNode }) {
  const t = useT();
  const mark = met === null ? MARKS.unknown : met ? MARKS.met : MARKS.unmet;
  return (
    <div className={`tech-check ${mark.look}`}>
      <span role="img" aria-label={t(mark.label)}>
        {mark.sign}
      </span>
      <span>{children}</span>
    </div>
  );
}

function Link({ row, onShow }: { row: TechnologyRow["def"]; onShow: (key: string) => void }) {
  return (
    <button type="button" className="link in-text" onClick={() => onShow(row.key)}>
      {row.name}
    </button>
  );
}

function Fact({ label, children }: { label: string; children: ReactNode }) {
  return (
    <div className="tech-fact">
      <span className="muted">{label}</span>
      <span>{children}</span>
    </div>
  );
}

/** What a technology unlocks and improves. */
function Gives({ def }: Pick<TechnologyRow, "def">) {
  const t = useT();
  const gives = [
    ...def.unlocks.map(({ name, kind }) => ({ name, kind: kind && t(UNLOCK_NAMES[kind]) })),
    ...def.effects.map((name) => ({ name, kind: t("technologies.detail.bonus") })),
  ];
  if (gives.length === 0) return null;
  const more = gives.length - NAMED;
  return (
    <>
      <div className="tech-heading">{t("technologies.detail.gives")}</div>
      {gives.slice(0, NAMED).map(({ name, kind }) => (
        <div key={`${kind ?? ""}:${name}`} className="tech-fact">
          <span>{name}</span>
          <span className="muted">{kind}</span>
        </div>
      ))}
      {more > 0 && (
        <div
          className="muted"
          title={gives
            .slice(NAMED)
            .map(({ name }) => name)
            .join("\n")}
        >
          {t("technologies.detail.more", { count: String(more) })}
        </div>
      )}
    </>
  );
}

/** How many technologies of the tier below open a tier: a slot for each, filled as it has them. */
function TierGate({ gate: { area, tier, needs, has } }: { gate: TierView }) {
  const t = useT();
  const filled = Math.min(has, needs);
  return (
    <span className="tech-gate">
      <span className="tech-fact">
        <span>
          {t("technologies.detail.tier_gate", { tier: tier - 1, area: t(AREA_NAMES[area]) })}
        </span>
        <span>{t("technologies.detail.tier_count", { has: filled, needs })}</span>
      </span>
      <span className={`tech-slots ${area}`} aria-hidden="true">
        {Array.from({ length: needs }, (_, i) => (
          <span key={i} className={i < filled ? "filled" : undefined} />
        ))}
      </span>
    </span>
  );
}

/** What a technology needs, each ticked or crossed, with why the game leaves the empire out. */
function Needs({
  row: { def, standing, level },
  byKey,
  research,
  onShow,
}: {
  row: TechnologyRow;
  byKey: ReadonlyMap<string, TechnologyRow>;
  research: ResearchView;
  onShow: (key: string) => void;
}) {
  const t = useT();
  if (standing === null) return null;
  const held = level > 0 && !def.repeatable;
  const needs = requirements(def, byKey);
  const gate = NEVER_DEALT.includes(standing.status)
    ? undefined
    : research.tiers.find((each) => each.area === def.area && each.tier === def.tier);
  const gated = gate !== undefined && gate.needs > 0 && !held;
  const checks = [
    ...needs.map(({ any, missing, met }, i) => (
      <Check key={`needs:${i}`} met={met}>
        {any.map((each, place) => (
          <span key={each.key}>
            {place > 0 && ` ${t("technologies.detail.or")} `}
            <Link row={each} onShow={onShow} />
          </span>
        ))}
        {any.length === 0 && t("technologies.detail.missing", { key: missing.join(", ") })}
      </Check>
    )),
    ...(gated
      ? [
          <Check key="tier" met={gate.has >= gate.needs}>
            <TierGate gate={gate} />
          </Check>,
        ]
      : []),
    ...(held
      ? []
      : [
          ...standing.barred.map((bar, i) => (
            <Check key={`bar:${i}`} met={false}>
              {barText(bar)}
            </Check>
          )),
          ...standing.unread.map((condition) => (
            <Check key={`unread:${condition}`} met={null}>
              {t("technologies.detail.unread", { condition })}
            </Check>
          )),
          ...(standing.status === "no_chance"
            ? [
                <Check key="chance" met={false}>
                  {t("technologies.detail.chance")}
                </Check>,
              ]
            : []),
        ]),
  ];
  if (checks.length === 0) return null;
  const missing = !held && level === 0 && !NOTHING_MISSING.includes(standing.status);
  return (
    <>
      <div className="tech-heading">
        {t(
          held
            ? "technologies.detail.built_on"
            : missing
              ? "technologies.detail.why_not"
              : "technologies.detail.needs",
        )}
      </div>
      {checks}
    </>
  );
}

/** The technology chosen in the list: what it is, what it gives and needs, and its edits. */
export function TechnologyDetail({
  country,
  row,
  rows,
  byKey,
  research,
  onShow,
}: {
  country: number;
  row: TechnologyRow;
  rows: readonly TechnologyRow[];
  byKey: ReadonlyMap<string, TechnologyRow>;
  research: ResearchView;
  onShow: (key: string) => void;
}) {
  const t = useT();
  const { def } = row;
  const note = row.level > 0 ? null : statusNote(row);
  const leads = leadsTo(def.key, rows);
  return (
    <div className="tech-side">
      <div className="browse-detail">
        <div className="tech-head">
          <TechnologyIcon def={def} className="tech-icon large" />
          <div>
            <div className="browse-detail-name">{def.name}</div>
            <div>
              <span className={`tech-area ${def.area}`}>{t(AREA_NAMES[def.area])}</span>
              <span className="muted"> · {def.category}</span>
            </div>
          </div>
        </div>
        {def.description !== null && (
          <p className="tech-text">
            <GameText text={def.description} />
          </p>
        )}
        <Fact label={t("technologies.detail.status")}>
          <b className="tech-stands">
            <StandingMark row={row} />
            {statusText(row)}
          </b>
        </Fact>
        <Fact label={t("technologies.detail.tier")}>
          {[
            String(def.tier),
            ...(def.rare ? [t("technologies.detail.rare")] : []),
            ...(def.dangerous ? [t("technologies.detail.dangerous")] : []),
            ...(def.repeatable ? [t("technologies.group.repeatable")] : []),
          ].join(" · ")}
        </Fact>
        {def.cost !== null && def.cost > 0 && (
          <Fact label={t("technologies.detail.cost")}>{thousands(def.cost)}</Fact>
        )}
        {def.other_names.length > 0 && (
          <Fact label={t("technologies.detail.also_called")}>{def.other_names.join(", ")}</Fact>
        )}
        {def.source !== null && <Fact label={t("technologies.detail.source")}>{def.source}</Fact>}
        {note !== null && <p className="edit-note warn">{note}</p>}
        <Needs row={row} byKey={byKey} research={research} onShow={onShow} />
        <Gives def={def} />
        {leads.length > 0 && (
          <>
            <div className="tech-heading">
              {t("technologies.detail.leads", { n: leads.length })}
            </div>
            {leads.map((each) => (
              <div key={each.def.key} className="tech-fact">
                <Link row={each.def} onShow={onShow} />
                <StandingMark row={each} said />
              </div>
            ))}
          </>
        )}
      </div>
      <TechnologyEdits country={country} row={row} />
    </div>
  );
}
