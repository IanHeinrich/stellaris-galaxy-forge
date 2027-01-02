import { useEffect } from "react";
import type { SystemDetails } from "../../../generated/SystemDetails";
import { failed, ready, WAITING, type Read } from "../../../lib/read";
import { useDetailsStore } from "../../../store/detailsStore";

/**
 * What `system` holds, asked for while the page shows it. The last answer stays while an edit has
 * it read again; `null` asks for nothing.
 */
export function useSystemContents(system: number | null): Read<SystemDetails> {
  const request = useDetailsStore((s) => s.request);
  const version = useDetailsStore((s) => s.version);
  const details = useDetailsStore((s) => (system === null ? undefined : s.details.get(system)));
  const refused = useDetailsStore((s) => (system === null ? undefined : s.failed.get(system)));
  // The store bumps its version when it drops what it held, and asking again is how it refills.
  useEffect(() => {
    if (system !== null) request([system]);
  }, [system, request, version]);
  if (refused !== undefined) return failed(refused);
  return details === undefined ? WAITING : ready(details);
}

/** Reads `system` again, for the button of a page that says it couldn't be read. */
export function retrySystemContents(system: number): () => void {
  return () => useDetailsStore.getState().invalidate([system]);
}
