import { invoke as tauriInvoke, type InvokeArgs } from "@tauri-apps/api/core";
import { errorText, isSgfError } from "./errors";

/**
 * Calls the shell's `command`. Every command goes through here, so each refusal and failure reaches
 * the log, whatever the caller makes of it.
 */
export async function invoke<T>(command: string, args?: InvokeArgs): Promise<T> {
  try {
    return await tauriInvoke<T>(command, args);
  } catch (error) {
    if (isSgfError(error)) {
      void tell("log_failure", { command, error });
    } else {
      // Tauri's own refusal, of arguments it can't read or a command it doesn't have.
      refused.add(error);
      logAppError(`${command} failed: ${errorText(error)}`);
    }
    throw error;
  }
}

const refused = new Set<unknown>();

/** Whether `invoke` logged `error`, one of Tauri's own, with the command it came from. */
export function alreadyLogged(error: unknown): boolean {
  return refused.has(error);
}

let last: string | null = null;

/** Writes `text`, an error of the app's own, to the log; once, while the same one keeps coming. */
export function logAppError(text: string): void {
  if (text === last) return;
  last = text;
  void tell("log_app_error", { text });
}

/** Sends the log a line. A line it can't take is dropped, since logging that would fail as well. */
async function tell(command: string, args: InvokeArgs): Promise<void> {
  try {
    await tauriInvoke(command, args);
  } catch {
    return;
  }
}
