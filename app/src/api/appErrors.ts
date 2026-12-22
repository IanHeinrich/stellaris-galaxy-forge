import { errorText, isSgfError } from "./errors";
import { alreadyLogged, logAppError } from "./invoke";

/** Logs every error and rejected promise nothing else took, from here on. Called once, at start. */
export function logUncaughtErrors(): void {
  window.addEventListener("error", ({ error, message, filename, lineno }) => {
    logAppError(error == null ? `${message} (${filename}:${lineno})` : errorText(error));
  });
  window.addEventListener("unhandledrejection", ({ reason }) => {
    // `invoke` has logged a command's failure already.
    if (!isSgfError(reason) && !alreadyLogged(reason)) logAppError(errorText(reason));
  });
}
