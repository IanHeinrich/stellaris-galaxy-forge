import { vi } from "vitest";

/** Resolves to a spy unsubscribe; a test that drives progress captures the handler. */
export const onProgress = vi.fn(async () => () => undefined);

/** The same shape: a test that drives a rebuild captures the handler. */
export const onGameDataChanged = vi.fn(async () => () => undefined);

/** The same shape: a test that drives a change on disk captures the handler. */
export const onDocumentChanged = vi.fn(async () => () => undefined);

/** The same shape: a test that finds damage captures the handler. */
export const onDamageFound = vi.fn(async () => () => undefined);

/** The same shape: a test that changes the known problems captures the handler. */
export const onKnownProblemsChanged = vi.fn(async () => () => undefined);

/** The same shape: a test that drives a download captures the handler. */
export const onUpdateProgress = vi.fn(async () => () => undefined);

/** The same shape: a test that crashes the shell captures the handler. */
export const onCrashed = vi.fn(async () => () => undefined);

/** The same shape: a test that sends a bug report captures the handler. */
export const onBugReportPhase = vi.fn(async () => () => undefined);

/** The same shape: a test that opens a link captures the handler. */
export const onLink = vi.fn(async () => () => undefined);
