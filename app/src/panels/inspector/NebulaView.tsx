import { nodeName } from "../../lib/names";
import { useEditorStore } from "../../store/editorStore";
import { useSystemNames } from "../../store/browserRows";
import { useGalaxyStore } from "../../store/galaxyStore";
import { useCanEdit } from "../../store/fileSessionStore";
import { useT } from "../../store/languageStore";
import { NEBULA_RADIUS_INPUT_ID } from "../nebula";
import { EditButton } from "../EditControls";
import { EditBlock, EditRow, TextField, ToggleField } from "../EditField";
import { Empty, Properties, PropertyRow, Swatch } from "./parts";
import { shortcutLabel } from "../../lib/keys";
import type { MessageKey } from "../../lib/i18n";

const NO_SYSTEMS: number[] = [];

export const TURBULENT: MessageKey = "inspector.nebula.turbulent";

/** One nebula: where it sits, how wide it is, which systems it holds, and the one way to unmake it. */
export function NebulaView({ index }: { index: number }) {
  const selectNebula = useEditorStore((s) => s.selectNebula);
  const setNebulaRadius = useEditorStore((s) => s.setNebulaRadius);
  const setNebulaName = useEditorStore((s) => s.setNebulaName);
  const setNebulaTurbulent = useEditorStore((s) => s.setNebulaTurbulent);
  const canSetTurbulence = useCanEdit("nebula_turbulence");
  const jumpTo = useEditorStore((s) => s.jumpTo);
  const removeNebula = useEditorStore((s) => s.removeNebula);
  const nebulae = useGalaxyStore((s) => s.nebulae);
  const systems = useGalaxyStore((s) => s.systems);
  const nebula = nebulae[index];
  const names = useSystemNames(nebula?.systems ?? NO_SYSTEMS);
  const t = useT();

  if (!nebula) return <Empty>{t("inspector.nebula.loading", { index: String(index) })}</Empty>;
  return (
    <>
      <div className="ins-head">
        <span className="name">{nodeName(nebula.name)}</span>
        <span className="muted mono">#{index}</span>
        <button
          className="link ins-close"
          onClick={() => selectNebula(null)}
          title={t("inspector.nebula.clear", { shortcut: shortcutLabel("clearSelection") })}
        >
          ×
        </button>
      </div>
      <EditBlock title={t("inspector.nebula.title")}>
        <EditRow label={t("inspector.nebula.name")}>
          <TextField
            kind="text"
            label={t("inspector.nebula.name_field")}
            sends="RenameNebula"
            value={nebula.name.key}
            onCommit={(name) => void setNebulaName(index, name)}
          />
        </EditRow>
        <EditRow label={t("inspector.nebula.radius")}>
          <TextField
            kind="number"
            id={NEBULA_RADIUS_INPUT_ID}
            className="coord"
            label={t("inspector.nebula.radius")}
            sends="SetNebulaRadius"
            value={nebula.radius}
            onCommit={(radius) => void setNebulaRadius(index, radius)}
          />
        </EditRow>
        {canSetTurbulence && nebula.turbulence !== undefined && (
          <ToggleField
            label={t(TURBULENT)}
            sends="SetNebulaTurbulent"
            title={t("inspector.nebula.turbulent_hint")}
            checked={nebula.turbulence === "all"}
            mixed={nebula.turbulence === "some"}
            disabledReason={
              nebula.systems.length === 0 ? t("inspector.nebula.no_systems") : undefined
            }
            onChange={(turbulent) => void setNebulaTurbulent(index, turbulent)}
          />
        )}
      </EditBlock>
      <div className="edit-block-title ins-about">{t("inspector.nebula.about")}</div>
      <Properties>
        <PropertyRow label="x" mono>
          {nebula.x.toFixed(2)}
        </PropertyRow>
        <PropertyRow label="y" mono>
          {nebula.y.toFixed(2)}
        </PropertyRow>
      </Properties>
      <div className="ins-line muted">
        <span>{t("counts.system", { n: nebula.systems.length })}</span>
      </div>
      {nebula.systems.length > 0 && (
        <div className="ins-chips">
          {nebula.systems.map((id, i) => (
            <button
              type="button"
              className="chip jump"
              key={id}
              title={t("inspector.nebula.jump_to", { id: String(id) })}
              onClick={() => void jumpTo(id)}
            >
              <Swatch owner={systems.get(id)?.owner ?? null} />
              {names[i]}
            </button>
          ))}
        </div>
      )}
      <div className="ins-actions">
        <EditButton sends="RemoveNebula" onClick={() => void removeNebula(index)}>
          {t("inspector.nebula.delete")}
        </EditButton>
      </div>
    </>
  );
}
