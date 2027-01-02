import type { SpecialKind } from "../../generated/SpecialKind";
import { pointGroups } from "../../lib/browserRows";
import { kindLabel, kindTitle } from "../../lib/special";
import { kindVisible } from "../../lib/visual/layerGroups";
import { toCss } from "../../lib/visual/color";
import { KIND_STYLE } from "../../lib/visual/specialStyle";
import { type PointGroup, type PointRow } from "../../store/browserRows";
import { useEditorStore } from "../../store/editorStore";
import { useT, useTextMemo } from "../../store/app/languageStore";
import { useMapChromeStore } from "../../store/mapChromeStore";
import { systemNameOf, useGalaxyStore } from "../../store/galaxyStore";
import { useCanEdit } from "../../store/fileSessionStore";
import { useGameDataStore } from "../../store/gameDataStore";
import { useCollapse, type Collapse } from "./collapse";
import { Action, Eye, Group, Row } from "./rows";

function PointLine({ row, kind }: { row: PointRow; kind: SpecialKind }) {
  const t = useT();
  const setSelection = useEditorStore((s) => s.setSelection);
  const jumpTo = useEditorStore((s) => s.jumpTo);
  return (
    <Row
      name={row.label}
      title={t("browser.points.go_to", { label: row.label, kind: kindTitle(kind) })}
      subline={row.subline}
      onName={() => void jumpTo(row.id)}
      actions={
        <Action
          glyph="⊙"
          label={t("browser.points.select", { label: row.label })}
          onClick={() => void setSelection([row.id], "replace")}
        />
      }
    />
  );
}

function KindEye({ group }: { group: PointGroup }) {
  const t = useT();
  const shown = useMapChromeStore((s) => kindVisible(s, group.kind));
  const toggleKind = useMapChromeStore((s) => s.toggleKind);
  const label = kindLabel(group.kind);
  return (
    <>
      <Eye
        on={shown}
        label={t(shown ? "browser.points.hide" : "browser.points.show", { label })}
        onToggle={() => toggleKind(group.kind)}
      />
      <span
        className="browser-swatch"
        style={{ background: toCss(KIND_STYLE[group.kind].color) }}
      />
    </>
  );
}

function PointSection({
  group,
  collapse,
  sub = false,
}: {
  group: PointGroup;
  collapse: Collapse;
  sub?: boolean;
}) {
  const key = sub ? `${group.kind}/${group.key}` : group.key;
  return (
    <Group
      label={group.label}
      title={kindTitle(group.kind)}
      count={group.count}
      open={!collapse.collapsed(key, sub || group.kind === "unique")}
      sub={sub}
      lead={sub ? undefined : <KindEye group={group} />}
      onToggle={() => collapse.toggle(key)}
    >
      {group.groups.map((inner) => (
        <PointSection key={inner.key} group={inner} collapse={collapse} sub />
      ))}
      {group.rows.map((row) => (
        <PointLine key={row.id} row={row} kind={group.kind} />
      ))}
    </Group>
  );
}

/** Systems worth finding, grouped by kind, each group's eye driving its map layer. */
export function Points() {
  const t = useT();
  const scripted = useCanEdit("scripts");
  const systems = useGalaxyStore((s) => s.systems);
  const special = useGameDataStore((s) => s.special);
  const withGameData = useGameDataStore((s) => s.specialWithGameData);
  const names = useGameDataStore((s) => s.names);
  const collapse = useCollapse("points");
  const pending = useGameDataStore((s) => s.specialPending);
  const groups = useTextMemo(
    () => pointGroups(special, withGameData, names, (id) => systemNameOf(systems, names, id)),
    [special, withGameData, names, systems],
  );

  if (groups.length === 0) {
    return (
      <div className="muted">{t(pending ? "browser.points.finding" : "browser.points.none")}</div>
    );
  }
  return (
    <div className="browser">
      {scripted && <div className="browser-note src">{t("browser.points.note")}</div>}
      {groups.map((group) => (
        <PointSection key={group.key} group={group} collapse={collapse} />
      ))}
    </div>
  );
}
