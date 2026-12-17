import { documentCapabilities } from "../../../lib/capabilities";
import { megastructureName } from "../../../lib/details/labels";
import { systemOfMegastructure } from "../../../lib/details/megastructureRemoval";
import { useDetailsStore } from "../../../store/detailsStore";
import { useFileSessionStore } from "../../../store/fileSessionStore";
import { useGameDataStore } from "../../../store/gameDataStore";
import {
  changeMegastructureType,
  useMegastructureTypeChoices,
} from "../../../store/megastructureType";
import { EditBlock, EditRow, PickerField } from "../../EditField";
import type { IconPickerItem } from "../../IconPicker";

/**
 * The Type field of save megastructure `id`: every stage of its build chain and of the chains
 * linked to it, as the loaded game data lists them. Nothing where the document rewrites no
 * megastructure rows, as a save before Stellaris 4.0, or where it can become nothing else.
 */
export function MegastructureTypeField({ id }: { id: number }) {
  const kind = useDetailsStore((s) => {
    const system = systemOfMegastructure(s.details, id);
    return system === null
      ? undefined
      : s.details.get(system)?.megastructures.find((m) => m.id === id)?.kind;
  });
  const names = useGameDataStore((s) => s.names);
  const editable = useFileSessionStore((s) => documentCapabilities(s).remove_megastructures);
  const choices = useMegastructureTypeChoices(id, editable ? kind : undefined);
  if (!editable || kind === undefined || choices.length < 2) return null;
  const item = (key: string): IconPickerItem => ({ key, label: megastructureName(key, names) });
  return (
    <EditBlock title="Megastructure">
      <EditRow label="Type">
        <PickerField
          label="Type"
          title="Change it to another stage of its build chain"
          current={item(kind)}
          items={choices.map(item)}
          onPick={(key) => {
            if (key !== kind) void changeMegastructureType(id, key);
          }}
        />
      </EditRow>
    </EditBlock>
  );
}
