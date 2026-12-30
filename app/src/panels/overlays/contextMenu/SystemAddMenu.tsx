import type { MessageKey } from "../../../lib/i18n";
import type { SystemAdd } from "../../../lib/details/systemAdds";
import { addFeZoneRefusal } from "../../../lib/scenario/feZone";
import type { ContextTarget } from "../../../store/mapChromeStore";
import { useT } from "../../../store/app/languageStore";
import { useGalaxyStore } from "../../../store/galaxyStore";
import {
  startAdd,
  useAddRefusal,
  useSystemAdds,
  waitForBelt,
} from "../../../store/pickers/systemAdds";
import { BeltItem, BeltKindItems } from "./BeltKindItems";
import { MenuFrame, type Frame } from "./MenuFrame";
import { MenuItem } from "./MenuItem";

const LABELS: Readonly<Record<SystemAdd, MessageKey>> = {
  planet: "system.add.menu_planet",
  belt: "system.add.menu_belt",
  megastructure: "system.add.menu_megastructure",
  ambientObject: "system.add.menu_ambient",
  modifier: "system.add.menu_modifier",
  zone: "overlays.menu.fe_zone",
};

function AddItem({ add, system }: { add: SystemAdd; system: number }) {
  const t = useT();
  const refusal = useAddRefusal(add);
  const label = t(LABELS[add]);
  if (add === "belt") {
    const pick = (kind: string) => waitForBelt(system, kind);
    return <BeltItem system={system} label={label} refusal={refusal} pick={pick} />;
  }
  if (add === "zone") return <ZoneItem system={system} label={label} refusal={refusal} />;
  return (
    <MenuItem refusal={refusal} run={() => startAdd(add, system)}>
      {label}
    </MenuItem>
  );
}

/** A fallen empire zone, for a system without one: a system anchors no more than one. */
function ZoneItem({
  system,
  label,
  refusal,
}: {
  system: number;
  label: string;
  refusal: string | null;
}) {
  const systems = useGalaxyStore((s) => s.systems);
  const node = systems.get(system);
  if (node === undefined || node.fe_zone !== null) return null;
  return (
    <MenuItem
      className="context-menu-separated"
      refusal={refusal ?? addFeZoneRefusal(node, systems)}
      run={() => startAdd("zone", system)}
    >
      {label}
    </MenuItem>
  );
}

/** The menu of "+ Add…" on a system's page: all that can be added to the system. */
export function SystemAddMenu({
  target,
  frame,
}: {
  target: Extract<ContextTarget, { kind: "systemAdd" }>;
  frame: Frame;
}) {
  const t = useT();
  const adds = useSystemAdds();
  return (
    <MenuFrame {...frame} label={t("system.add.menu")}>
      {adds.map((add) => (
        <AddItem key={add} add={add} system={target.system} />
      ))}
    </MenuFrame>
  );
}

/** The menu of "+ Add belt…" on a system's page: the kind, before the click that says where. */
export function BeltKindMenu({
  target,
  frame,
}: {
  target: Extract<ContextTarget, { kind: "beltKinds" }>;
  frame: Frame;
}) {
  const t = useT();
  return (
    <MenuFrame {...frame} label={t("system.add.belt_kinds")}>
      <BeltKindItems pick={(kind) => waitForBelt(target.system, kind)} />
    </MenuFrame>
  );
}
