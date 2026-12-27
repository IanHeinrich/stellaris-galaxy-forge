/** What each side of the game data owes the other: the reads it makes stale, and the names a read brings. */
import { onDamageFound } from "../../api/events";
import * as ipc from "../../api/ipc";
import { detailNameKeys } from "../../lib/details/labels";
import { documentCapabilities } from "../../lib/capabilities";
import { initializerNameKey } from "../../lib/visual/specialStyle";
import { setRollWithin, useDetailsStore } from "../detailsStore";
import { redrawStars, useFileSessionStore } from "../fileSessionStore";
import { documentLoading } from "../file/fileSessionStore.saveGate";
import { systemRadiiOf, useGameDataStore } from "../gameDataStore";
import { loadedAnew } from "../gameData/gameDataStore.registries";
import { noteInitializerLimits } from "../issueNotes";
import { issuesDocument, useIssuesStore } from "../issuesStore";
import { GAME_DATA_SCOPED } from "../resetScopes";
import { pickers } from "../resetScopes.file";

/**
 * Runs `then` once each time the core has come to answer from other game data, or from none. While
 * game data loads it still answers from what was there before, so the start of a load is no change.
 */
export function onGameData(then: () => void): void {
  useGameDataStore.subscribe((state, previous) => {
    if (state.status === "loading") return;
    if (state.status !== previous.status || state.version !== previous.version) then();
  });
}

// Game data loading, reloading or going away drops everything read from what it replaces, and
// redraws the stars a scenario takes from its initializers and reads the issues again, which
// name systems as the install localises them.
export function followGameData(): void {
  useGameDataStore.subscribe((state, previous) => {
    if (state.summary !== previous.summary) setRollWithin(systemRadiiOf(state).min_inner);
  });
  onGameData(() => {
    for (const reset of GAME_DATA_SCOPED) reset();
    void redrawStars();
    renameIssues();
  });
}

// The registries land after the change that made them stale, and the pickers list them.
export function followRegistries(): void {
  useGameDataStore.subscribe((state, previous) => {
    if (!loadedAnew(state, previous)) return;
    for (const picker of pickers()) picker.getState().noteGameData();
  });
}

/** Game data changed while a document was opening, so the issues it lands with miss its names. */
let issuesMissed = false;

// A document that lands after game data changed under its open reads its issues again, once
// they have loaded.
export function followMissedIssues(): void {
  useIssuesStore.subscribe(() => {
    if (!issuesMissed || useFileSessionStore.getState().status !== "ready") return;
    issuesMissed = false;
    void rereadIssues();
  });
}

/** Reads the issues again for the names the install gives now, after a document still opening lands. */
function renameIssues(): void {
  if (documentLoading(useFileSessionStore.getState())) issuesMissed = true;
  else void rereadIssues();
}

// A refusal names what is damaged, which the issues then list. It is no edit's result.
export function followDamage(): void {
  void onDamageFound(() => void rereadIssues()).catch(() => undefined);
}

async function rereadIssues(): Promise<void> {
  if (useFileSessionStore.getState().status !== "ready") return;
  const opened = issuesDocument();
  const findings = await ipc.getIssues().catch(() => null);
  if (findings !== null && opened === issuesDocument()) {
    useIssuesStore.getState().setFindings(findings);
  }
}

// Details that land bring localisation keys of their own, which the game data resolves once.
export function followDetails(): void {
  useDetailsStore.subscribe((state, previous) => {
    if (state.details === previous.details) return;
    const fresh = [...state.details.values()].filter((d) => previous.details.get(d.id) !== d);
    if (fresh.length === 0) return;
    void useGameDataStore.getState().fetchNames(fresh.flatMap(detailNameKeys));
  });
}

// Special systems that land bring the names of their initializers, which the badges and the
// browser show.
export function followSpecial(): void {
  useGameDataStore.subscribe((state, previous) => {
    if (state.special === previous.special || state.special.size === 0) return;
    const named = [...state.special.values()].filter((s) => s.initializer !== "");
    void state.fetchNames(named.map((s) => initializerNameKey(s.initializer)));
  });
}

// The map draws each scenario system by its initializer's star class, so a document whose systems
// name their initializers reads the list.
export function followScenarioInitializers(): void {
  const read = (): void => {
    if (!documentCapabilities(useFileSessionStore.getState()).scripts) return;
    const { initializers, request } = useGameDataStore.getState();
    if (initializers.kind === "waiting") void request("initializers");
  };
  useFileSessionStore.subscribe((state, previous) => {
    if (state.capabilities !== previous.capabilities) read();
  });
  useGameDataStore.subscribe((state, previous) => {
    const reloaded = state.status !== previous.status || state.version !== previous.version;
    if (reloaded || state.initializers !== previous.initializers) read();
    if (state.initializers !== previous.initializers) noteInitializerLimits();
  });
}
