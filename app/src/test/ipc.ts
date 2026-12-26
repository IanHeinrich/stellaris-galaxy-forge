import { vi } from "vitest";

import { confirm, message, open, save as saveDialog } from "@tauri-apps/plugin-dialog";
import { onDamageFound, onDocumentChanged, onGameDataChanged, onProgress } from "../api/events";
import * as ipc from "../api/ipc";

/** Every command, event and dialog a test arms, each as its typed spy. */
export const mockedIpc = {
  ...vi.mocked(ipc),
  onProgress: vi.mocked(onProgress),
  onGameDataChanged: vi.mocked(onGameDataChanged),
  onDamageFound: vi.mocked(onDamageFound),
  onDocumentChanged: vi.mocked(onDocumentChanged),
  confirm: vi.mocked(confirm),
  message: vi.mocked(message),
  open: vi.mocked(open),
  saveDialog: vi.mocked(saveDialog),
};
