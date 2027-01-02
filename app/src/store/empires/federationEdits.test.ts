import { beforeEach, expect, it } from "vitest";

import { OPEN_RESULT, editResult } from "../fixture";
import { armSession, resetStores } from "../storeFixture";
import { mockedIpc } from "../../test/ipc";
import { askedTexts, questions } from "../../test/questions";
import { openWith } from "../../test/session";
import { joinFederation } from "./federationEdits";

const ADDED = { type: "AddToFederation", federation: 2, country: 14 };

beforeEach(async () => {
  resetStores();
  armSession();
  questions.mockReset();
  mockedIpc.applyOp.mockReset();
  mockedIpc.applyOp.mockResolvedValue(editResult());
  await openWith(OPEN_RESULT);
});

it("adds an empire that gets on with the members without a question", async () => {
  expect(await joinFederation(2, { country: 14, name: "Mekon League", against: [] })).toBe(true);
  expect(questions).not.toHaveBeenCalled();
  expect(mockedIpc.applyOp).toHaveBeenLastCalledWith(ADDED);
});

it("names the members it gets on badly with, and adds it only once told to", async () => {
  const joiner = { country: 14, name: "Mekon League", against: ["Solarin Pact"] };
  questions.mockReturnValueOnce(null);
  expect(await joinFederation(2, joiner)).toBe(false);
  expect(mockedIpc.applyOp).not.toHaveBeenCalled();
  expect(askedTexts()[0]).toContain("Solarin Pact");

  questions.mockReturnValueOnce("join");
  expect(await joinFederation(2, joiner)).toBe(true);
  expect(mockedIpc.applyOp).toHaveBeenLastCalledWith(ADDED);
});
