import type { CountryNode } from "../../../generated/CountryNode";
import { entityName } from "../../../lib/names";
import type { Read } from "../../../lib/read";
import { useT } from "../../../store/app/languageStore";
import { useGameDataStore } from "../../../store/gameDataStore";
import { useInspectorStore } from "../../../store/inspectorStore";
import { useLeadersStore } from "../../../store/leaders/leadersStore";
import { usePage } from "../../../store/pages/usePage";
import { useEmpireLookStore } from "../../../store/pickers/empireLookStore";
import { useRelicsStore } from "../../../store/empires/relicsStore";
import { useTechnologiesStore } from "../../../store/pickers/technologiesStore";
import { MenuItem } from "./MenuItem";

/** An empire has the part once read, unless the read found it can have none. */
const without = (read: Read<unknown>) => read.kind === "ready" && read.value === null;

/** The ways to an empire's page and straight to each part of it, under the empire's name. */
export function EmpireItems({ country }: { country: CountryNode }) {
  const t = useT();
  useGameDataStore((s) => s.names);
  const { id } = country;
  const research = usePage("research", id);
  const relics = usePage("relics", id);
  const label = entityName("country", country);
  return (
    <>
      <div className="context-menu-header">{label}</div>
      <MenuItem
        run={() => useInspectorStore.getState().openPage({ ref: { kind: "country", id }, label })}
      >
        {t("overlays.menu.open_empire")}
      </MenuItem>
      {!without(research) && (
        <MenuItem
          disabled={research.kind !== "ready"}
          run={() => useTechnologiesStore.getState().open(id)}
        >
          {t("overlays.menu.technologies")}
        </MenuItem>
      )}
      <MenuItem run={() => useLeadersStore.getState().open(id)}>
        {t("overlays.menu.leaders")}
      </MenuItem>
      {!without(relics) && (
        <MenuItem disabled={relics.kind !== "ready"} run={() => useRelicsStore.getState().open(id)}>
          {t("overlays.menu.relics")}
        </MenuItem>
      )}
      <MenuItem run={() => useEmpireLookStore.getState().open(id)}>
        {t("overlays.menu.empire_look")}
      </MenuItem>
    </>
  );
}
