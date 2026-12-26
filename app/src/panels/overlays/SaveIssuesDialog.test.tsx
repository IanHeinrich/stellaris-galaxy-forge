import { renderToStaticMarkup } from "react-dom/server";
import { beforeEach, expect, it, vi } from "vitest";

vi.mock("zustand", () => import("../../test/zustandSnapshot"));

import type { AppIssue } from "../../lib/issues";
import { OPEN_RESULT } from "../../store/fixture";
import { useFileSessionStore } from "../../store/fileSessionStore";
import { useGalaxyStore } from "../../store/galaxyStore";
import { answers, resetSession, session } from "../../store/sessionFixture";
import { detail } from "../../test/builders";
import { shown } from "../../test/elements";
import { SaveIssuesDialog } from "./SaveIssuesDialog";

const far = (system: number): AppIssue => ({
  ...OPEN_RESULT.issues[0],
  code: "out_of_bounds",
  systems: [system],
  message: detail(`system ${system} is 872.98 from the centre`),
});

beforeEach(async () => {
  resetSession();
  answers.saveIssues = null;
  await session().openSave(OPEN_RESULT.path);
});

it("lists the first findings as the Issues tab does, by name under what is wrong, and counts the rest", () => {
  const issues = [far(1), far(2), far(3), far(1)];
  useFileSessionStore.setState({ saveIssuesPrompt: { count: 4, issues, resolve: vi.fn() } });
  const { systemName } = useGalaxyStore.getState();
  const text = shown(renderToStaticMarkup(<SaveIssuesDialog />));
  expect(text.match(/System far outside the galaxy edge/g)).toHaveLength(1);
  for (const id of [1, 2, 3]) {
    expect(text).toMatch(new RegExp(`${systemName(id)}\\s*system ${id} is 872.98 from the centre`));
  }
  expect(text).toContain("And 1 more, in the Issues tab.");
});
