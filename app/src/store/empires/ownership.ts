import { useSyncExternalStore } from "react";
import { documentCapabilities } from "../../lib/capabilities";
import { onTextChange, shownLocale } from "../../lib/i18n/index";
import { lastOf } from "../../lib/memo";
import { templateName } from "../../lib/names";
import {
  composeOwnership,
  NO_OWNERSHIP,
  settledOwnership,
  type Ownership,
  type OwnershipInput,
} from "../../lib/empires/ownership";
import { useFileSessionStore } from "../fileSessionStore";
import { useGalaxyStore } from "../galaxyStore";
import { useGameDataStore } from "../gameDataStore";

const composed = lastOf<Ownership>();

function inputNow(): OwnershipInput {
  const galaxy = useGalaxyStore.getState();
  const data = useGameDataStore.getState();
  return {
    capabilities: documentCapabilities(useFileSessionStore.getState()),
    systems: galaxy.systems,
    countries: galaxy.countries,
    countryTypes: data.countryTypes,
    mapColors: data.mapColors,
    countryName: templateName,
  };
}

/**
 * Who owns what, as the stores stand: composed once per change to what it reads, and kept
 * by identity while an edit leaves it as it was. The labels follow the localisation and the
 * language shown.
 */
export function currentOwnership(): Ownership {
  const input = inputNow();
  const { capabilities, systems, countries, countryTypes, mapColors } = input;
  const from = [
    capabilities,
    systems,
    countries,
    countryTypes,
    mapColors,
    useGameDataStore.getState().names,
    shownLocale(),
  ];
  return composed(from, (previous) =>
    settledOwnership(previous ?? NO_OWNERSHIP, composeOwnership(input)),
  );
}

/** Calls `listener` whenever anything `currentOwnership` is composed from changes. */
export function subscribeOwnership(listener: () => void): () => void {
  const offs = [
    useFileSessionStore.subscribe((s, prev) => {
      if (s.capabilities !== prev.capabilities) listener();
    }),
    useGalaxyStore.subscribe((s, prev) => {
      if (s.systems !== prev.systems || s.countries !== prev.countries) listener();
    }),
    useGameDataStore.subscribe((s, prev) => {
      const { countryTypes, mapColors, names } = prev;
      if (s.countryTypes !== countryTypes || s.mapColors !== mapColors || s.names !== names) {
        listener();
      }
    }),
    onTextChange(listener),
  ];
  return () => {
    for (const off of offs) off();
  };
}

/** The same, re-rendered when anything it is composed from changes. */
export function useOwnership(): Ownership {
  return useSyncExternalStore(subscribeOwnership, currentOwnership, currentOwnership);
}
