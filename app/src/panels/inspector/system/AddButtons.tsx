import type { MouseEvent, ReactNode } from "react";
import { defaultBeltKind } from "../../../lib/details/orbitIntent";
import type { MessageKey } from "../../../lib/i18n";
import type { SystemAdd } from "../../../lib/details/systemAdds";
import { useT } from "../../../store/app/languageStore";
import { useSystemGeometry } from "../../../store/galaxy/systemGeometry";
import { useGameDataStore } from "../../../store/gameDataStore";
import { useAddBodyStore } from "../../../store/pickers/addBodyStore";
import {
  startAdd,
  useAddRefusal,
  useSystemAdds,
  useTooOldToAdd,
  waitForBelt,
} from "../../../store/pickers/systemAdds";
import { PasteOffer } from "../../overlays/contextMenu/PlanetMoveItems";
import { EditNote } from "../../EditField";
import { openMenuBelow } from "./rowMenu";
import "../entity/picker/picker.css";

/** The button at the foot of a list that adds to it, with why it can't be used under it. */
function AddButton({
  label,
  refusal,
  opens,
  onClick,
  children,
}: {
  label: string;
  refusal: string | null;
  opens: "dialog" | "menu" | undefined;
  onClick: (e: MouseEvent<HTMLButtonElement>) => void;
  children?: ReactNode;
}) {
  return (
    <div className="pl-dep-add">
      <div className="pl-dep-buttons">
        <button
          type="button"
          className="edit-field dp-open"
          aria-haspopup={opens}
          disabled={refusal !== null}
          onClick={onClick}
        >
          {label}
        </button>
        {children}
      </div>
      {refusal !== null && <EditNote>{refusal}</EditNote>}
    </div>
  );
}

const LABELS = {
  planet: "system.add.planet",
  megastructure: "system.add.megastructure",
  ambientObject: "system.add.ambient",
} as const satisfies Partial<Record<SystemAdd, MessageKey>>;

/** What a list of `system`'s adds, where the document takes it. */
export function AddToSystem({
  add,
  system,
}: {
  add: "megastructure" | "ambientObject";
  system: number;
}) {
  const t = useT();
  const offered = useSystemAdds().includes(add);
  const refusal = useAddRefusal(add);
  if (!offered) return null;
  return (
    <AddButton
      label={t(LABELS[add])}
      refusal={refusal}
      opens="dialog"
      onClick={() => startAdd(add, system)}
    />
  );
}

/**
 * "+ Add planet…", with the paste of what was copied, or cut from another system, beside it. In a save too old to add
 * anything to, why not, once for the whole page.
 */
export function AddPlanet({ system }: { system: number }) {
  const t = useT();
  const offered = useSystemAdds().includes("planet");
  const refusal = useAddRefusal("planet");
  const tooOld = useTooOldToAdd();
  if (tooOld !== null) {
    return (
      <div className="pl-dep-add">
        <EditNote>{tooOld}</EditNote>
      </div>
    );
  }
  if (!offered) return null;
  return (
    <AddButton
      label={t(LABELS.planet)}
      refusal={refusal}
      opens="dialog"
      onClick={() => startAdd("planet", system)}
    >
      <PasteOffer system={system}>
        {({ label, disabled, title, here, warning, run }) =>
          !here && (
            <>
              <button
                type="button"
                className="edit-field dp-open"
                disabled={disabled}
                title={title}
                onClick={() => void run()}
              >
                {label}
              </button>
              {disabled && title !== undefined && <EditNote>{title}</EditNote>}
              {warning !== null && (
                <EditNote warn>{t("overlays.menu.warning_line", { line: warning })}</EditNote>
              )}
            </>
          )
        }
      </PasteOffer>
    </AddButton>
  );
}

/** "+ Add moon…", which opens the same window with `body` as what the moon goes around. */
export function AddMoon({ system, body }: { system: number; body: number }) {
  const t = useT();
  const refusal = useAddRefusal("planet");
  return (
    <AddButton
      label={t("system.add.moon")}
      refusal={refusal}
      opens="dialog"
      onClick={() => useAddBodyStore.getState().openAt(system, { around: body })}
    />
  );
}

/** "+ Add belt…": a menu of the kinds, or, without game data to list them, the first belt's kind. */
export function AddBelt({ system }: { system: number }) {
  const t = useT();
  const offered = useSystemAdds().includes("belt");
  const refusal = useAddRefusal("belt");
  const asks = useGameDataStore((s) => (s.summary?.belt_kinds.length ?? 0) > 0);
  const { frame } = useSystemGeometry(system);
  if (!offered) return null;
  return (
    <AddButton
      label={t("system.add.belt")}
      refusal={refusal}
      opens={asks ? "menu" : undefined}
      onClick={(e) => {
        if (asks) openMenuBelow(e.currentTarget, { kind: "beltKinds", system });
        else waitForBelt(system, defaultBeltKind(frame.details));
      }}
    />
  );
}

/** "+ Add…" under the system's name: a menu of all that can be added to it. */
export function AddMenuButton({ system }: { system: number }) {
  const t = useT();
  const adds = useSystemAdds();
  if (adds.length === 0) return null;
  return (
    <AddButton
      label={t("system.add.open")}
      refusal={null}
      opens="menu"
      onClick={(e) => openMenuBelow(e.currentTarget, { kind: "systemAdd", system })}
    />
  );
}
