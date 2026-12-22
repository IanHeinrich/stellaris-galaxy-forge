import { renderToStaticMarkup } from "react-dom/server";
import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../../api/ipc");
vi.mock("../../api/events");
vi.mock("zustand", () => import("../../test/zustandSnapshot"));

import { useKnownProblemsStore } from "../../store/knownProblemsStore";
import { OPEN_RESULT } from "../../store/fixture";
import { armSession, resetStores } from "../../store/storeFixture";
import { knownProblem } from "../../test/builders";
import { buttonIn, shown } from "../../test/elements";
import { mockedIpc } from "../../test/ipc";
import { readyAs } from "../../test/session";
import { KnownProblemsDialog } from "../overlays/KnownProblemsDialog";
import { KnownProblemsNotice } from "./KnownProblemsNotice";

const notice = () => shown(renderToStaticMarkup(<KnownProblemsNotice />));

const CRASH = knownProblem();
const LEVEL = knownProblem({
  ops: ["SetLeaderLevel"],
  harm: "unchecked",
  title: "Changing a leader's level",
  issue: null,
});

beforeEach(() => {
  resetStores();
  armSession();
  readyAs(OPEN_RESULT);
});

describe("the notice for edits turned off and a newer game", () => {
  it("is absent with no known problem", () => {
    expect(notice()).toBe("");
  });

  it("counts the edits turned off apart from the doubtful ones, and lists them on request", () => {
    mockedIpc.openUrl.mockResolvedValue();
    useKnownProblemsStore.setState({ problems: [CRASH, { ...LEVEL, level: "warn" }] });
    expect(notice()).toBe(
      "1 edit is turned off for Stellaris 4.7. 1 edit may not work properly in Stellaris 4.7. See which Dismiss",
    );
    const list = () => shown(renderToStaticMarkup(<KnownProblemsDialog />));
    expect(list()).toBe("");

    buttonIn(<KnownProblemsNotice />, "See which")!.props.onClick();
    expect(list()).toBe(
      "Edits with known problems 1 edit is turned off for Stellaris 4.7. Deleting a megastructure See the problem " +
        "1 edit may not work properly in Stellaris 4.7. Changing a leader's level OK",
    );
    const link = "See the problem on GitHub: Deleting a megastructure";
    buttonIn(<KnownProblemsDialog />, link)!.props.onClick();
    expect(mockedIpc.openUrl.mock.calls[0][0]).toMatch(/\/issues\/412$/);
    buttonIn(<KnownProblemsDialog />, "OK")!.props.onClick();
    expect(list()).toBe("");
  });

  it("has nothing to list when only the game is newer", () => {
    useKnownProblemsStore.setState({ uncheckedGame: "4.7" });
    expect(notice()).toBe(
      "Galaxy Forge hasn't been checked with Stellaris 4.7 yet. Your edits may still work. Dismiss",
    );
  });

  it("names no game for an edit off in this version of the app", () => {
    useKnownProblemsStore.setState({ problems: [{ ...CRASH, version: null }] });
    expect(notice()).toContain("1 edit is turned off in this version of Galaxy Forge.");
  });

  it("shows both as one, and Dismiss puts both away", () => {
    useKnownProblemsStore.setState({ problems: [CRASH], uncheckedGame: "4.7" });
    expect(notice()).toMatch(
      /^Galaxy Forge hasn't been checked with Stellaris 4\.7 yet\. Your edits may still work\. 1 edit is turned off/,
    );
    buttonIn(<KnownProblemsNotice />, "Dismiss")!.props.onClick();
    expect(notice()).toBe("");
  });
});
