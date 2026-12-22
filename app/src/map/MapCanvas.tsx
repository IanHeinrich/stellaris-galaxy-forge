import { useEffect, useRef, useState } from "react";
import { mountMap } from "./mountMap";

/** The galaxy map. Everything Pixi lives in the controller, never in React state. */
export function MapCanvas() {
  const hostRef = useRef<HTMLDivElement>(null);
  const [failure, setFailure] = useState<{ error: unknown } | null>(null);

  useEffect(() => {
    const host = hostRef.current;
    if (!host) return;
    return mountMap(host, (error) => setFailure({ error }));
  }, []);

  // Thrown while React draws, so the boundary around the map puts its message here.
  if (failure !== null) throw failure.error;
  return <div ref={hostRef} className="map-host" />;
}
