import { documentCapabilities } from "../../../lib/capabilities";
import { planetPageOffers } from "../../../lib/details/planetOffers";
import { isStar } from "../../../lib/details/starBody";
import type { Sends } from "../../../lib/knownProblems";
import { megastructureAddForm, rolledBody } from "../../../lib/megastructureAddForm";
import {
  ADD_MEGASTRUCTURE_LABEL,
  MEGASTRUCTURES_NEED_GAME_DATA,
} from "../../../lib/megastructureCopy";
import type { MegastructureSpot } from "../../../lib/megastructurePicks";
import { useDetailsStore } from "../../../store/detailsStore";
import { useFileSessionStore } from "../../../store/fileSessionStore";
import { useGameDataStore } from "../../../store/gameDataStore";
import { useT } from "../../../store/languageStore";
import { useMegastructureAddStore } from "../../../store/megastructureAdd";
import { RefusableMenuItem } from "./MenuItem";

/** The adds the dialog offers. */
const ADDS: Sends = { opens: ["AddMegastructure", "AddRingWorld", "AddHabitat"] };

/**
 * Opens the Add megastructure dialog for `spot`, or says why it cannot: `refusal`, or game data
 * that is not loaded.
 */
export function AddMegastructureItem({
  system,
  spot,
  label,
  refusal = null,
}: {
  system: number;
  spot: MegastructureSpot;
  label: string;
  refusal?: string | null;
}) {
  const t = useT();
  const gameData = useGameDataStore((s) => s.status === "ready");
  const open = useMegastructureAddStore((s) => s.open);
  return (
    <RefusableMenuItem
      refusal={refusal ?? (gameData ? null : t(MEGASTRUCTURES_NEED_GAME_DATA))}
      sends={ADDS}
      run={() => open(system, spot)}
    >
      {label}
    </RefusableMenuItem>
  );
}

/**
 * Opens the Add megastructure dialog on body `body` of `system`, where the document adds one
 * there; nothing until the system's details list the body.
 */
export function BodyMegastructureItem({ system, body }: { system: number; body: number }) {
  const t = useT();
  const planet = useDetailsStore((s) => s.details.get(system)?.planets.find((p) => p.id === body));
  const planetClasses = useGameDataStore((s) => s.planetClasses);
  const starClasses = useGameDataStore((s) => s.starClasses);
  const capabilities = useFileSessionStore((s) => documentCapabilities(s));
  if (planet === undefined || !planetPageOffers(capabilities).addMegastructure) return null;
  const star = isStar(planet, { planetClasses, starClasses });
  return (
    <AddMegastructureItem
      system={system}
      spot={{ kind: "body", body, star, class: planet.class }}
      label={t(ADD_MEGASTRUCTURE_LABEL)}
      refusal={megastructureAddForm(capabilities).bodyRefusal({
        id: body,
        star,
        rolled: rolledBody(planet),
      })}
    />
  );
}
