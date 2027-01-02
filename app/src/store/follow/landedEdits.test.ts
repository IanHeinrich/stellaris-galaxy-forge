import { beforeEach, expect, it, vi } from "vitest";

import { bindStores } from "../bindStores";
import { useDetailsStore } from "../detailsStore";
import { runOp } from "../editor/editorEdits";
import { useEditorStore } from "../editorStore";
import { useFileSessionStore } from "../fileSessionStore";
import { detailOf, editResult, OPEN_RESULT, systemDetails } from "../fixture";
import { useInspectorStore } from "../inspectorStore";
import { useLandedEdits } from "../pages/landedEditsStore";
import { resetStores } from "../storeFixture";
import { mockedIpc } from "../../test/ipc";
import { openWith } from "../../test/session";
import { later, until } from "../../test/wait";

bindStores();

const SYSTEM = 1;
const OP = { type: "RenameSystem", system: SYSTEM, name: "Sol" } as const;

beforeEach(async () => {
  vi.clearAllMocks();
  resetStores();
  await openWith(OPEN_RESULT);
});

it("counts the edit, the system's own read and its contents as each is read again", async () => {
  mockedIpc.getSystem.mockImplementation(async (id) => detailOf(id));
  mockedIpc.applyOp.mockImplementation(async () =>
    editResult({ dirty: false, details_stale: [SYSTEM] }),
  );
  await useEditorStore.getState().select(SYSTEM);
  useInspectorStore.setState({ stack: [{ ref: { kind: "system", id: SYSTEM }, label: "" }] });
  const details = systemDetails({ id: SYSTEM });
  useDetailsStore.setState({ details: new Map([[SYSTEM, details]]), stale: new Set() });
  const brought = () => useLandedEdits.getState().brought;
  expect(brought()).toBe(0);

  const answer = later<(typeof details)[]>();
  mockedIpc.getSystemDetails.mockReturnValue(answer.promise);
  await runOp(OP);
  await until(() => expect(brought()).toBe(2));
  await until(() => expect(mockedIpc.getSystemDetails).toHaveBeenCalled());
  answer.land([details]);
  await until(() => expect(brought()).toBe(3));

  mockedIpc.getSystemDetails.mockResolvedValue([details]);
  await useEditorStore.getState().select(SYSTEM);
  useDetailsStore.getState().invalidate([SYSTEM]);
  await until(() => expect(useDetailsStore.getState().stale.size).toBe(0));
  expect(brought()).toBe(3);

  mockedIpc.closeDocument.mockResolvedValue();
  await useFileSessionStore.getState().close();
  expect(brought()).toBe(0);
});
