import { Circle, Container } from "pixi.js";
import type { GalaxyDelta } from "../../generated/GalaxyDelta";
import type { Severity } from "../../generated/Severity";
import { t, type MessageKey } from "../../lib/i18n";
import { issueCopy } from "../../lib/issueCopy";
import type { AppIssue } from "../../lib/issues";
import type { Camera } from "../Camera";
import type { RenderContext } from "../RenderContext";
import type { DrawnChange, DrawnPositions } from "../drawnPositions";
import type { RingSpec } from "./highlights/RingBatch";
import type { Tip } from "./hoverMarks";
import type { MapLayer } from "./MapLayer";
import { SystemRings } from "./SystemRings";
import { RING_RADIUS } from "../../lib/visual/style";

const RADIUS = RING_RADIUS.issue;
const WIDTH = 2;
const ALPHA = 0.85;
export const SEVERITY_COLOR: Record<Severity, number> = {
  info: 0x60a5fa,
  warning: 0xf59e0b,
  error: 0xef4444,
};

/** The ring's own hit area: the disc it encloses, clear of the star's own hover and drag. */
const HIT = new Circle(0, 0, RADIUS);

function specOf(severity: Severity): RingSpec {
  return { color: SEVERITY_COLOR[severity], radius: RADIUS, width: WIDTH, alpha: ALPHA };
}

const SEVERITY_RANK: Record<Severity, number> = { info: 0, warning: 1, error: 2 };

const SEVERITY_TITLE: Record<Severity, MessageKey> = {
  info: "map.issues.severity.info",
  warning: "map.issues.severity.warning",
  error: "map.issues.severity.error",
};

/** The most severe issue naming each system; the first of equals stays. */
export function worstIssueBySystem(issues: readonly AppIssue[]): Map<number, AppIssue> {
  const worst = new Map<number, AppIssue>();
  for (const issue of issues) {
    for (const id of issue.systems) {
      const held = worst.get(id);
      if (!held || SEVERITY_RANK[issue.severity] > SEVERITY_RANK[held.severity]) {
        worst.set(id, issue);
      }
    }
  }
  return worst;
}

/** A tint ring, screen-sized like a marker, around every system the validator names. */
export class IssuesLayer implements MapLayer {
  readonly id = "issues" as const;
  readonly container = new Container();
  private readonly rings: SystemRings;
  private issues = new Map<number, AppIssue>();

  constructor(drawn: DrawnPositions) {
    this.rings = new SystemRings(this.container, "issue.", drawn, {
      area: HIT,
      tip: (id) => this.tip(id),
    });
  }

  rebuild(ctx: RenderContext): void {
    this.rings.rebuild(ctx);
  }

  applyDelta(d: GalaxyDelta): void {
    this.rings.applyDelta(d);
  }

  setIssues(issues: readonly AppIssue[]): void {
    this.issues = worstIssueBySystem(issues);
    const named = [...this.issues];
    const roundsOf = (severity: Severity) => ({
      spec: specOf(severity),
      systems: named.filter(([, issue]) => issue.severity === severity).map(([id]) => id),
    });
    const severities = new Set(named.map(([, issue]) => issue.severity));
    this.rings.sync(new Map([...severities].map((severity) => [severity, roundsOf(severity)])));
  }

  onViewport(cam: Camera): void {
    this.rings.onViewport(cam);
  }

  onDrawn(change: DrawnChange): void {
    this.rings.onDrawn(change);
  }

  setVisible(v: boolean): void {
    this.container.visible = v;
  }

  destroy(): void {
    this.rings.destroy();
    this.container.destroy({ children: true });
  }

  private tip(id: number): Tip | null {
    const issue = this.issues.get(id);
    if (!issue) return null;
    const { title, why } = issueCopy(issue.code);
    return { title: t(SEVERITY_TITLE[issue.severity]), lines: [title, why] };
  }
}
