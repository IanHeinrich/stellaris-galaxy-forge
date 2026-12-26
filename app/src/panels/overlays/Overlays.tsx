import { useEffect } from "react";
import { useFileSessionStore } from "../../store/fileSessionStore";
import { documentLoading } from "../../store/file/fileSessionStore.saveGate";
import { Boundary } from "../Boundary";
import { followFocus } from "../dialogs/focusBack";
import { LoadingOverlay } from "./LoadingOverlay";
import { closeFailed, OVERLAYS, type Overlay } from "./overlayList";

function Slot({ overlay }: { overlay: Overlay }) {
  const { Shown, useOpen } = overlay;
  return (
    <Boundary resetKey={useOpen()} fallback={() => null} onFail={() => closeFailed(overlay)}>
      <Shown />
    </Boundary>
  );
}

/** Everything that opens over the map, a failure of one leaving the rest. */
export function Overlays() {
  useEffect(followFocus, []);
  return OVERLAYS.map((overlay, i) => <Slot key={i} overlay={overlay} />);
}

/** The loading overlay, which a failure hides until the next load. */
export function Loading() {
  const loading = useFileSessionStore(documentLoading);
  return (
    <Boundary resetKey={loading} fallback={() => null}>
      <LoadingOverlay />
    </Boundary>
  );
}
