import { beforeEach, expect, it } from "vitest";

import { OPEN_RESULT, editResult } from "../fixture";
import { armSession, resetStores } from "../storeFixture";
import { mockedIpc } from "../../test/ipc";
import { questions } from "../../test/questions";
import { openWith } from "../../test/session";
import { until } from "../../test/wait";
import { endWar, leaveWar } from "./warEdits";

beforeEach(async () => {
  resetStores();
  armSession();
  questions.mockReset();
  mockedIpc.applyOp.mockReset();
  mockedIpc.applyOp.mockResolvedValue(editResult());
  await openWith(OPEN_RESULT);
});

it("ends a war with no truce, or with one, as the player answers", async () => {
  questions.mockReturnValueOnce("plain");
  expect(await endWar(3, "The Long War")).toBe(true);
  expect(mockedIpc.applyOp).toHaveBeenLastCalledWith({ type: "DeleteWar", war: 3, truce: false });

  questions.mockReturnValueOnce("truce");
  expect(await endWar(3, "The Long War")).toBe(true);
  expect(mockedIpc.applyOp).toHaveBeenLastCalledWith({ type: "DeleteWar", war: 3, truce: true });

  questions.mockReturnValueOnce(null);
  expect(await endWar(3, "The Long War")).toBe(false);
  expect(mockedIpc.applyOp).toHaveBeenCalledTimes(2);
});

it("takes an empire out of a war the same way", async () => {
  questions.mockReturnValueOnce("truce");
  expect(await leaveWar(3, 51, "Canaran Hegemony")).toBe(true);
  await until(() =>
    expect(mockedIpc.applyOp).toHaveBeenLastCalledWith({
      type: "RemoveFromWar",
      war: 3,
      country: 51,
      truce: true,
    }),
  );
});
