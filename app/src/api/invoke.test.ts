import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn() }));

import { invoke as tauriInvoke } from "@tauri-apps/api/core";
import { detail } from "../test/builders";
import { flush } from "../test/flush";
import { logUncaughtErrors } from "./appErrors";
import { errorText } from "./errors";
import { invoke, logAppError } from "./invoke";

const shell = vi.mocked(tauriInvoke);
const REFUSED = { kind: "op", message: detail("no such system") };

/** Has the shell answer each command as `answers` says, and take any other. */
function answering(answers: Record<string, () => Promise<unknown>>): void {
  shell.mockImplementation((command) => answers[command]?.() ?? Promise.resolve(null));
}

const sent = (command: string) =>
  shell.mock.calls.filter(([name]) => name === command).map(([, args]) => args);

/** What the window calls with each error and rejected promise nothing took. */
function listeners(): Map<string, (e: unknown) => void> {
  const heard = new Map<string, (e: unknown) => void>();
  vi.stubGlobal("window", {
    addEventListener: (type: string, handler: (e: unknown) => void) => heard.set(type, handler),
  });
  logUncaughtErrors();
  vi.unstubAllGlobals();
  return heard;
}

beforeEach(() => {
  shell.mockReset();
});

describe("a command that fails", () => {
  it("is logged once and rejects with the same error", async () => {
    answering({ apply_op: () => Promise.reject(REFUSED) });
    await expect(invoke("apply_op", { op: 1 })).rejects.toBe(REFUSED);
    await flush();
    expect(sent("log_failure")).toEqual([{ command: "apply_op", error: REFUSED }]);
  });

  it("rejects the same when the log fails too, and that failure is not logged", async () => {
    const refuse = () => Promise.reject(REFUSED);
    answering({ apply_op: refuse, log_failure: refuse, log_app_error: refuse });
    await expect(invoke("apply_op")).rejects.toBe(REFUSED);
    logAppError("a panel broke");
    await flush();
    expect(sent("log_failure")).toHaveLength(1);
    expect(sent("log_app_error")).toHaveLength(1);
  });

  it("does not wait for the log", async () => {
    answering({
      apply_op: () => Promise.reject(REFUSED),
      log_failure: () => new Promise(() => undefined),
    });
    await expect(invoke("apply_op")).rejects.toBe(REFUSED);
  });
});

describe("a command Tauri refuses before it runs", () => {
  const REASON = "invalid args `op` for command `apply_op`: missing field `system`";

  it("is logged once with its name and rejects with the same reason", async () => {
    const heard = listeners();
    answering({ apply_op: () => Promise.reject(REASON) });
    await expect(invoke("apply_op")).rejects.toBe(REASON);
    heard.get("unhandledrejection")!({ reason: REASON });
    await flush();
    expect(sent("log_app_error")).toEqual([{ text: `apply_op failed: ${REASON}` }]);
    expect(sent("log_failure")).toEqual([]);
  });

  it("is logged with its stack when it is an error of its own", async () => {
    const broken = new TypeError("no bridge");
    answering({ apply_op: () => Promise.reject(broken) });
    await expect(invoke("apply_op")).rejects.toBe(broken);
    await flush();
    expect(sent("log_app_error")).toEqual([{ text: `apply_op failed: ${broken.stack}` }]);
  });
});

it("a command that succeeds answers as it is, and logs nothing", async () => {
  const answer = { systems: 3 };
  answering({ get_galaxy: () => Promise.resolve(answer) });
  expect(await invoke("get_galaxy")).toBe(answer);
  await flush();
  expect(shell).toHaveBeenCalledTimes(1);
});

describe("errors nothing took", () => {
  it("logs each with its stack, once in a row, and leaves a command's failure to invoke", () => {
    const heard = listeners();
    const broken = new TypeError("no layer");
    heard.get("error")!({ error: broken });
    heard.get("error")!({ error: broken });
    heard.get("unhandledrejection")!({ reason: REFUSED });
    heard.get("unhandledrejection")!({ reason: "gone" });
    heard.get("error")!({ error: null, message: "Script error.", filename: "a.js", lineno: 4 });
    expect(sent("log_app_error")).toEqual([
      { text: broken.stack },
      { text: "gone" },
      { text: "Script error. (a.js:4)" },
    ]);
  });

  it("names the error where the stack leaves it out", () => {
    const error = new TypeError("no layer");
    error.stack = "draw@app.js:1";
    expect(errorText(error)).toBe("TypeError: no layer\ndraw@app.js:1");
  });
});
