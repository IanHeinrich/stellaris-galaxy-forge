import { vi } from "vitest";

vi.mock("../api/ipc");
vi.mock("../api/events");
vi.mock("@tauri-apps/plugin-dialog", () => import("../api/__mocks__/dialog"));
vi.mock("react/jsx-dev-runtime", () => import("./drawn"));

// Tests read English whatever the machine's language: the language store falls back to it.
for (const [name, value] of [
  ["language", "en-US"],
  ["languages", ["en-US"]],
] as const) {
  Object.defineProperty(navigator, name, { value, configurable: true });
}
