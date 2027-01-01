import type { ReactNode } from "react";
import type { TechnologyStatus } from "../../generated/TechnologyStatus";
import {
  statusText,
  type StandingGroup,
  type TechnologyRow,
} from "../../lib/technologies/technologies";
import { Glyph } from "../Glyph";

const RING = <circle cx="8" cy="8" r="5.6" />;
const DOT = <circle cx="8" cy="8" r="2.8" fill="currentColor" stroke="none" />;
const TICK = <path d="M3 8.6 6.4 12 13 4.6" strokeWidth="2" />;
const LOCK = (
  <>
    <path d="M5.2 7V5.2a2.8 2.8 0 0 1 5.6 0V7" />
    <rect x="3.4" y="7" width="9.2" height="6.4" rx="1.2" fill="currentColor" />
  </>
);
const BARRED = (
  <>
    {RING}
    <path d="M4.1 11.9 11.9 4.1" />
  </>
);
const BOLT = <path d="M9.2 1.8 3.8 9h3.6L6.6 14.2 12.2 7H8.6Z" fill="currentColor" />;
const AGAIN = (
  <>
    <path d="M13 8a5 5 0 1 1-1.6-3.7" />
    <path d="M13.2 1.9v3h-3" />
  </>
);

/** The sign of each way a technology can stand, each told by its shape as well as its colour. */
const MARKS: Record<TechnologyStatus, ReactNode> = {
  researched: TICK,
  researching: (
    <>
      {RING}
      <path d="M8 8V2.4A5.6 5.6 0 0 1 8 13.6Z" fill="currentColor" stroke="none" />
    </>
  ),
  on_offer: (
    <>
      {RING}
      {DOT}
    </>
  ),
  kept_on_offer: (
    <path
      d="m8 1.9 1.8 3.9 4.2.5-3.1 2.9.8 4.2L8 11.3l-3.7 2.1.8-4.2L2 6.3l4.2-.5Z"
      fill="currentColor"
    />
  ),
  can_be_offered: RING,
  // What it is built on, leading to it.
  needs_others: (
    <>
      <circle cx="3.6" cy="4" r="1.9" />
      <circle cx="3.6" cy="12" r="1.9" />
      <circle cx="12.4" cy="8" r="1.9" fill="currentColor" />
      <path d="M5.5 4.6 10.6 7.3M5.5 11.4l5.1-2.7" />
    </>
  ),
  tier_locked: LOCK,
  cant_be_offered: BARRED,
  may_be_offered: (
    <>
      <path d="M5.4 5.6a2.6 2.6 0 1 1 3.9 2.3C8.3 8.5 8 8.9 8 10" />
      <circle cx="8" cy="12.9" r="1" fill="currentColor" stroke="none" />
    </>
  ),
  no_chance: BARRED,
  from_events: BOLT,
  from_events_or_debris: BOLT,
  needs_mod: BARRED,
};

/** The sign each group down the side goes by, so the list's signs can be read from it. */
const GROUPS: Record<StandingGroup, ReactNode> = {
  researched: TICK,
  on_offer: MARKS.on_offer,
  can: MARKS.can_be_offered,
  needs_others: MARKS.needs_others,
  tier: LOCK,
  not_offered: BARRED,
  events: BOLT,
  repeatable: AGAIN,
};

export function GroupMark({ group }: { group: StandingGroup }) {
  const tone = group === "not_offered" ? "cant_be_offered" : group;
  return (
    <span className={`tech-status ${tone}`}>
      <Glyph className="tech-mark">{GROUPS[group]}</Glyph>
    </span>
  );
}

/** How a technology stands, as a sign: with `said` it stands alone and says so when hovered. */
export function StandingMark({ row, said = false }: { row: TechnologyRow; said?: boolean }) {
  const { def, standing, level } = row;
  if (standing === null) return null;
  const again = def.repeatable && level > 0;
  const text = statusText(row);
  const spoken = said ? { role: "img", "aria-label": text, title: text } : {};
  return (
    <span className={`tech-status ${again ? "researched" : standing.status}`} {...spoken}>
      <Glyph className="tech-mark">{again ? AGAIN : MARKS[standing.status]}</Glyph>
      {again && said && level}
    </span>
  );
}
