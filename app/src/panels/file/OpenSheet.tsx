import { useFileSessionStore } from "../../store/fileSessionStore";
import { useLayoutStore } from "../../store/app/layoutStore";
import { OpenSave } from "./OpenSave";

/** The Open screen over the open document. */
export function OpenSheet() {
  const shown = useLayoutStore((s) => s.openDialog);
  const ready = useFileSessionStore((s) => s.status === "ready");
  return ready && shown ? <OpenSave modal /> : null;
}
