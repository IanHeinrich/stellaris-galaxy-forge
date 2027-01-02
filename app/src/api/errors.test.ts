import { expect, it } from "vitest";
import { errorMessage, isSgfError } from "./errors";

it("takes a failure with no message for something else", () => {
  expect(isSgfError({ kind: "io", message: null })).toBe(false);
  const refused = { kind: "op", message: { key: "errors.no_session" } };
  expect(isSgfError(refused)).toBe(true);
  expect(errorMessage(refused)).toBe("No save is open.");
});
