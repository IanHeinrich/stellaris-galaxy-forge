import { renderToStaticMarkup } from "react-dom/server";
import { beforeEach, expect, it, vi } from "vitest";

vi.mock("../../api/ipc");
vi.mock("../../api/events");
vi.mock("zustand", () => import("../../test/zustandSnapshot"));

import { useKnownProblemsStore } from "../../store/knownProblemsStore";
import { resetStores } from "../../store/storeFixture";
import { knownProblem } from "../../test/builders";
import { buttonIn, shown } from "../../test/elements";
import { KnownProblemDialog } from "./KnownProblemDialog";

const dialog = () => shown(renderToStaticMarkup(<KnownProblemDialog />));

beforeEach(resetStores);

it("names the edit, says why it is off, links to the problem and closes on OK", () => {
  expect(dialog()).toBe("");
  useKnownProblemsStore.getState().tell(knownProblem());
  expect(dialog()).toBe(
    "Deleting a megastructure Turned off for Stellaris 4.7. This edit can make the save crash when it loads. See the problem OK",
  );
  buttonIn(<KnownProblemDialog />, "OK")!.props.onClick();
  expect(dialog()).toBe("");
});

it("has no link for an edit without an issue", () => {
  useKnownProblemsStore.getState().tell(knownProblem({ issue: null }));
  expect(dialog()).not.toContain("See the problem");
});
