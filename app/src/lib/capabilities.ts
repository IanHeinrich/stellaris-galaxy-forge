import type { Capabilities } from "../generated/Capabilities";
import { SAVE_CAPABILITIES, SCENARIO_CAPABILITIES } from "../generated/constants";

export { SAVE_CAPABILITIES, SCENARIO_CAPABILITIES };

/** The file session, as a capability read sees it. */
export interface CapabilitySource {
  capabilities: Capabilities | null;
}

/** What the open document supports, as the session reports it; a save's set until it reports any. */
export function documentCapabilities(session: CapabilitySource): Capabilities {
  return session.capabilities ?? SAVE_CAPABILITIES;
}

/** The capabilities that are on or off, which a part of the app can require. */
export type CapabilityFlag = {
  [K in keyof Capabilities]: Capabilities[K] extends boolean ? K : never;
}[keyof Capabilities];

/** Whether a part of the app that needs `requires` is worth showing for `capabilities`. */
export function supports(
  capabilities: Capabilities,
  requires: CapabilityFlag | undefined,
): boolean {
  return requires === undefined || capabilities[requires];
}
