import { useState, type ReactNode } from "react";
import { createPortal } from "react-dom";
import { bodyClassName } from "../../../lib/details/labels";
import { landscapeRow } from "../../../lib/details/planetLandscape";
import { modelLabel, MODEL_TITLE } from "../../../lib/details/planetModel";
import { valueOf } from "../../../lib/read";
import { listed } from "../../../lib/text";
import { useBugReportStore } from "../../../store/app/bugReportStore";
import { useT } from "../../../store/app/languageStore";
import { applyOp } from "../../../store/editor/editorEdits";
import { useShownRegistry } from "../../../store/gameData/registryReads";
import { useGameDataStore } from "../../../store/gameDataStore";
import { Boundary } from "../../Boundary";
import { EditRow } from "../../EditField";
import type { LookParts, PlanetLook } from "./look";
import { lookEdit } from "./lookEdit";
import { LookWindow } from "./LookWindow";
import "./builders.css";

/** Draws `children` over the map; one that fails closes, and the app says so. */
function OverMap({ onFail, children }: { onFail: () => void; children: ReactNode }) {
  const map = document.querySelector(".map-area");
  if (map === null) return null;
  return createPortal(
    <Boundary
      fallback={() => null}
      onFail={() => {
        onFail();
        void useBugReportStore.getState().noteCrash();
      }}
    >
      {children}
    </Boundary>,
    map,
  );
}

/**
 * The Look row of planet `body`'s page: what it has in place of its class's own look, and the
 * button that opens the window to change it.
 */
export function LookField({
  body,
  name,
  planetClass,
  parts,
  current,
}: {
  body: number;
  name: string;
  planetClass: string;
  parts: LookParts;
  current: PlanetLook;
}) {
  const t = useT();
  const [open, setOpen] = useState(false);
  const models = valueOf(useShownRegistry("planetModels", current.model !== null));
  const landscapes = valueOf(useShownRegistry("planetLandscapes", current.landscape !== null));
  const names = useGameDataStore((s) => s.names);
  const close = () => setOpen(false);

  const set: string[] = [];
  if (current.model !== null) {
    set.push(t("entity.look.set_model", { name: modelLabel(models, current.model) }));
  }
  if (current.landscape !== null) {
    const className = bodyClassName(planetClass, names);
    const { label } = landscapeRow(landscapes, planetClass, className, current.landscape);
    set.push(t("entity.look.set_landscape", { name: label }));
  }
  if (current.ring) set.push(t("entity.common.ring"));

  const save = async (look: PlanetLook) => {
    const op = lookEdit(body, name, current, look);
    return op !== null && applyOp(op);
  };
  return (
    <EditRow label={t("entity.look.label")}>
      <span className="look-set">
        {set.length === 0 ? t("entity.look.class_own") : listed(set, "comma")}
      </span>
      <button
        type="button"
        className="edit-field look-edit"
        aria-haspopup="dialog"
        title={t(MODEL_TITLE)}
        onClick={() => setOpen(true)}
      >
        <span className="edit-field-icon" aria-hidden="true">
          ✎
        </span>
        {t("entity.look.edit")}
      </button>
      {open && (
        <OverMap onFail={close}>
          <LookWindow
            name={name}
            planetClass={planetClass}
            seed={body}
            parts={parts}
            current={current}
            onSave={save}
            onClose={close}
          />
        </OverMap>
      )}
    </EditRow>
  );
}
