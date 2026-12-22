import { errorMessage, isSgfError } from "./errors";
import { logAppError } from "./invoke";

/** What the log keeps of `error`: what it says, and where it came from when it knows. */
export function errorText(error: unknown): string {
  if (!(error instanceof Error)) return errorMessage(error);
  const { stack, message } = error;
  if (!stack) return String(error);
  // WebKit's stacks leave the message out.
  return stack.includes(message) ? stack : `${String(error)}\n${stack}`;
}

/** Logs every error and rejected promise nothing else took, from here on. Called once, at start. */
export function logUncaughtErrors(): void {
  window.addEventListener("error", ({ error, message, filename, lineno }) => {
    logAppError(error == null ? `${message} (${filename}:${lineno})` : errorText(error));
  });
  window.addEventListener("unhandledrejection", ({ reason }) => {
    // `invoke` has logged a command's failure already.
    if (!isSgfError(reason)) logAppError(errorText(reason));
  });
}
