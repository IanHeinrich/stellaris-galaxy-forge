import { beforeEach, expect, it, vi } from "vitest";

vi.mock("zustand", () => import("../test/zustandSnapshot"));

import { renderToStaticMarkup } from "react-dom/server";
import type { Op } from "../generated/Op";
import { deleteFleetsOp } from "../lib/details/fleetMoves";
import { msg } from "../lib/i18n";
import { useOpCheckStore } from "../store/app/opCheckStore";
import { mockedIpc } from "../test/ipc";
import { until } from "../test/wait";
import { useOpCheck } from "./useOpCheck";

const DELETE_TWO = deleteFleetsOp([21, 22]);

function Check({ op }: { op: Op }) {
  return String(useOpCheck(op, 0));
}
const check = () => renderToStaticMarkup(<Check op={DELETE_TWO} />);

beforeEach(() => {
  vi.resetAllMocks();
  useOpCheckStore.getState().reset();
});

it("asks about each op of a batch, and would apply once every one of them would", async () => {
  mockedIpc.checkOp.mockResolvedValue(null);
  expect(check()).toBe("undefined");
  await until(() => expect(check()).toBe("null"));
  expect(mockedIpc.checkOp.mock.calls.map(([op]) => op)).toEqual([
    { type: "DeleteFleet", fleet: 21 },
    { type: "DeleteFleet", fleet: 22 },
  ]);
});

it("refuses a batch for the first refusal of its ops", async () => {
  mockedIpc.checkOp.mockImplementation((op) =>
    Promise.resolve(
      op.type === "DeleteFleet" && op.fleet === 22 ? msg("details.removal.delete_fleet") : null,
    ),
  );
  check();
  await until(() => expect(check()).toBe("Delete fleet"));
});
