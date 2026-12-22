import type { FeZone } from "../../../../../generated/FeZone";
import type { SystemNode } from "../../../../../generated/SystemNode";
import type { MessageKey } from "../../../../../lib/i18n";
import { linkedTo, takesCustomLinks, USE_NEAREST_SHORT_LABEL } from "../../../../../lib/feLinks";
import { issueMessage } from "../../../../../lib/issues";
import {
  addFeZoneRefusal,
  FE_DIRECTIONS,
  FE_KINDS,
  FE_ZONE_DISTANCES,
} from "../../../../../lib/feZone";
import { useSystemName, useSystemNames } from "../../../../../store/browserRows";
import { useEditorStore } from "../../../../../store/editorStore";
import { usePaintLayer } from "../../../../../store/fileSessionStore";
import { useGalaxyStore } from "../../../../../store/galaxyStore";
import { useIssuesStore } from "../../../../../store/issuesStore";
import { useT } from "../../../../../store/languageStore";
import { EditButton, EditInput, EditSelect } from "../../../../EditControls";
import { Select } from "../../../../Select";
import { Section } from "../../../parts";
import { Hinted } from "../../../states";
import { FE_ZONE_CARD, FE_ZONE_LINE } from "./sectionCopy";

export const KIND_HINT: MessageKey = "system.fe_zone.kind_hint";

export const FALLBACK_LABEL: MessageKey = "system.fe_zone.fallback_label";

export const FALLBACK_HINT: MessageKey = "system.fe_zone.fallback_hint";

export const AUTOMATIC_NOTE: MessageKey = "system.fe_zone.automatic_note";

/** What the Connections block says of a zone the mod links by its own rule. */
export const NEAREST_NOTE: MessageKey = "system.fe_zone.nearest_note";

export const LINK_HINT: MessageKey = "system.fe_zone.link_hint";

/** What the Connections block says of a zone that takes custom connections from no system. */
export const NONE_LINKED: MessageKey = "system.fe_zone.none_linked";

/**
 * The Paint a Galaxy fallen empire zone a scenario system anchors: the empty ring the mod fills
 * at game start. Every change writes the whole zone back as the user's own.
 */
export function FeZoneSection({ system }: { system: SystemNode }) {
  const t = useT();
  const paint = usePaintLayer();
  if (!paint) return null;
  return (
    <Section id="system.feZone" title={t("system.fe_zone.title")} hint={t(FE_ZONE_CARD)}>
      <div className="muted ins-hint">{t(FE_ZONE_LINE)}</div>
      {system.fe_zone === null ? (
        <NoZone system={system} />
      ) : (
        <Zone system={system} zone={system.fe_zone} />
      )}
    </Section>
  );
}

function NoZone({ system }: { system: SystemNode }) {
  const t = useT();
  const systems = useGalaxyStore((s) => s.systems);
  const addFeZone = useEditorStore((s) => s.addFeZone);
  const refusal = addFeZoneRefusal(system, systems);
  return (
    <>
      <div className="ins-line">{t("system.fe_zone.none")}</div>
      <div className="ins-actions">
        <EditButton
          sends="SetFeZone"
          disabledReason={refusal ?? undefined}
          onClick={() => void addFeZone(system.id)}
        >
          {t("system.fe_zone.add")}
        </EditButton>
      </div>
    </>
  );
}

function Zone({ system, zone }: { system: SystemNode; zone: FeZone }) {
  const t = useT();
  const setFeZone = useEditorStore((s) => s.setFeZone);
  const anchor = useSystemName(system.id);
  const problems = useIssuesStore((s) => s.issues).filter((issue) =>
    issue.code === "fe_zone_overlap"
      ? issue.systems.includes(system.id)
      : (issue.code.startsWith("fe_zone_") ||
          issue.code === "fe_link_isolated" ||
          issue.code === "fe_link_shared") &&
        issue.systems[0] === system.id,
  );
  const kindChoices = FE_KINDS.map(({ key, label }) => ({ value: key, label }));
  const directionChoices = FE_DIRECTIONS.map(({ key, label }) => ({ value: key, label }));
  const placement = t("system.fe_zone.placement_hint", { anchor });
  const write = (patch: Partial<FeZone>) =>
    void setFeZone(system.id, { ...zone, ...patch, preferred: true });
  return (
    <>
      {problems.map((issue) => (
        <div className="ins-warn" key={issue.code + issue.systems.join()}>
          {issueMessage(issue)}
        </div>
      ))}
      <div className="ins-fe-zone">
        <label>
          <Hinted label={t("system.fe_zone.type")} hint={t(KIND_HINT)} focusable={false}>
            {t("system.fe_zone.type")}
          </Hinted>
          <Select
            label={t("system.fe_zone.type_label")}
            sends="SetFeZone"
            value={zone.kind}
            choices={kindChoices}
            onChange={(kind) => write({ kind })}
          />
        </label>
      </div>
      <div className="ins-fe-zone">
        <label>
          <Hinted label={t("system.fe_zone.direction")} hint={placement} focusable={false}>
            {t("system.fe_zone.direction")}
          </Hinted>
          <Select
            label={t("system.fe_zone.direction_label")}
            sends="SetFeZone"
            value={zone.direction}
            choices={directionChoices}
            onChange={(direction) => write({ direction })}
          />
        </label>
        <label>
          <Hinted label={t("system.fe_zone.distance")} hint={placement} focusable={false}>
            {t("system.fe_zone.distance")}
          </Hinted>
          <EditSelect
            sends="SetFeZone"
            aria-label={t("system.fe_zone.distance_label")}
            value={zone.distance}
            onChange={(e) => write({ distance: Number(e.currentTarget.value) })}
          >
            {FE_ZONE_DISTANCES.map((d) => (
              <option key={d} value={d}>
                {d}
              </option>
            ))}
          </EditSelect>
        </label>
      </div>
      <div className="ins-fe-zone">
        <label>
          <EditInput
            sends="SetFeZone"
            type="checkbox"
            checked={zone.fallback}
            onChange={() => write({ fallback: !zone.fallback })}
          />
          <Hinted label={t("system.fe_zone.fallback")} hint={t(FALLBACK_HINT)} focusable={false}>
            {t(FALLBACK_LABEL)}
          </Hinted>
        </label>
      </div>
      {!zone.preferred && <div className="muted ins-hint">{t(AUTOMATIC_NOTE)}</div>}
      <Connections system={system} />
      <div className="ins-actions">
        <EditButton sends="SetFeZone" onClick={() => void setFeZone(system.id, null)}>
          {t("system.fe_zone.remove")}
        </EditButton>
      </div>
    </>
  );
}

/**
 * Which systems the mod lays the fallen empire's hyperlanes from: its own nearest ones, or the
 * systems linked to the zone, each with a way to it and a way out of the list.
 */
function Connections({ system }: { system: SystemNode }) {
  const t = useT();
  const systems = useGalaxyStore((s) => s.systems);
  const select = useEditorStore((s) => s.select);
  const unlinkFromFeZone = useEditorStore((s) => s.unlinkFromFeZone);
  const resetFeLinks = useEditorStore((s) => s.resetFeLinks);
  const custom = takesCustomLinks(system);
  const linked = custom ? linkedTo(system, systems) : [];
  const names = useSystemNames(linked.map((l) => l.id));
  if (!custom) {
    return (
      <>
        <div className="ins-sub">{t("system.fe_zone.connections")}</div>
        <div className="ins-line">
          <Hinted label={t("system.fe_zone.connections")} hint={t(LINK_HINT)}>
            {t(NEAREST_NOTE)}
          </Hinted>
        </div>
      </>
    );
  }
  return (
    <>
      <div className="ins-sub">{t("system.fe_zone.connections")}</div>
      {linked.length === 0 && <div className="ins-line">{t(NONE_LINKED)}</div>}
      {linked.map((l, i) => (
        <div className="ins-line" key={l.id}>
          <button
            type="button"
            className="link"
            title={t("system.fe_zone.select_linked")}
            onClick={() => void select(l.id)}
          >
            {names[i]}
          </button>
          <EditButton
            sends="SetFeLinks"
            className="link"
            aria-label={t("system.fe_zone.unlink", { name: names[i] })}
            title={t("system.fe_zone.unlink", { name: names[i] })}
            onClick={() => void unlinkFromFeZone(system.id, l.id)}
          >
            ×
          </EditButton>
        </div>
      ))}
      <div className="ins-actions">
        <EditButton sends="SetFeLinks" onClick={() => void resetFeLinks(system.id)}>
          {t(USE_NEAREST_SHORT_LABEL)}
        </EditButton>
      </div>
    </>
  );
}
