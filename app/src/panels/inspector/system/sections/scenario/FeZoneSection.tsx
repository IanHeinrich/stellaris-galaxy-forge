import type { FeZone } from "../../../../../generated/FeZone";
import type { SystemNode } from "../../../../../generated/SystemNode";
import type { MessageKey } from "../../../../../lib/i18n";
import {
  linkedTo,
  takesCustomLinks,
  USE_NEAREST_SHORT_LABEL,
} from "../../../../../lib/scenario/feLinks";
import { issueMessage } from "../../../../../lib/issues";
import {
  addFeZoneRefusal,
  FE_DIRECTIONS,
  FE_KINDS,
  FE_ZONE_DISTANCES,
} from "../../../../../lib/scenario/feZone";
import { useSystemName, useSystemNames } from "../../../../../store/browserRows";
import { useEditorStore } from "../../../../../store/editorStore";
import {
  addFeZone,
  resetFeLinks,
  setFeZone,
  unlinkFromFeZone,
} from "../../../../../store/editor/feZoneEdits";
import { usePaintLayer } from "../../../../../store/fileSessionStore";
import { useGalaxyStore } from "../../../../../store/galaxyStore";
import { useIssuesStore } from "../../../../../store/issuesStore";
import { useT } from "../../../../../store/app/languageStore";
import { useAddRefusal } from "../../../../../store/pickers/systemAdds";
import { EditNote } from "../../../../EditField";
import { SelectField } from "../../../../chrome/tools/SelectField";
import { Section } from "../../../parts";
import { Hinted } from "../../../states";
import { RemoveButton } from "../../../entity/RowParts";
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
  const off = useAddRefusal("zone");
  const refusal = off ?? addFeZoneRefusal(system, systems);
  return (
    <>
      <div className="ins-line">{t("system.fe_zone.none")}</div>
      <div className="ins-actions">
        <button type="button" disabled={refusal !== null} onClick={() => void addFeZone(system.id)}>
          {t("system.fe_zone.add")}
        </button>
      </div>
      {refusal !== null && <EditNote>{refusal}</EditNote>}
    </>
  );
}

function Zone({ system, zone }: { system: SystemNode; zone: FeZone }) {
  const t = useT();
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
          <SelectField
            label={t("system.fe_zone.type_label")}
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
          <SelectField
            label={t("system.fe_zone.direction_label")}
            value={zone.direction}
            choices={directionChoices}
            onChange={(direction) => write({ direction })}
          />
        </label>
        <label>
          <Hinted label={t("system.fe_zone.distance")} hint={placement} focusable={false}>
            {t("system.fe_zone.distance")}
          </Hinted>
          <SelectField
            label={t("system.fe_zone.distance_label")}
            value={String(zone.distance)}
            choices={FE_ZONE_DISTANCES.map((d) => ({ value: String(d), text: String(d) }))}
            onChange={(distance) => write({ distance: Number(distance) })}
          />
        </label>
      </div>
      <div className="ins-fe-zone">
        <label className="edit-field edit-toggle">
          <input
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
        <button type="button" onClick={() => void setFeZone(system.id, null)}>
          {t("system.fe_zone.remove")}
        </button>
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
          <RemoveButton
            remove={{
              title: t("system.fe_zone.unlink", { name: names[i] }),
              label: t("system.fe_zone.unlink", { name: names[i] }),
              run: () => void unlinkFromFeZone(system.id, l.id),
            }}
          />
        </div>
      ))}
      <div className="ins-actions">
        <button type="button" onClick={() => void resetFeLinks(system.id)}>
          {t(USE_NEAREST_SHORT_LABEL)}
        </button>
      </div>
    </>
  );
}
