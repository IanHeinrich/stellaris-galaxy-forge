import { renderToStaticMarkup } from "react-dom/server";
import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("zustand", () => import("../../test/zustandSnapshot"));

import { UnfamiliarSaveNotice } from "./UnfamiliarSaveNotice";
import { buttonIn, shown } from "../../test/elements";
import { mockedIpc } from "../../test/ipc";
import { until } from "../../test/wait";
import { OPEN_RESULT } from "../../store/fixture";
import { resetSession, session } from "../../store/sessionFixture";

const notice = () => shown(renderToStaticMarkup(<UnfamiliarSaveNotice />));

beforeEach(resetSession);

describe("the notice for a save in a shape the editor doesn't know", () => {
  it("shows once such a save is open, until it is dismissed or another file opens", async () => {
    mockedIpc.saveIsUnfamiliar.mockResolvedValue(true);
    await session().openSave(OPEN_RESULT.path);
    await until(() =>
      expect(notice()).toBe(
        "Galaxy Forge doesn't recognise parts of this save. Check your edits in the game before you play on. Report a bug Dismiss",
      ),
    );
    buttonIn(<UnfamiliarSaveNotice />, "Dismiss")!.props.onClick();
    expect(notice()).toBe("");

    await session().openSave(OPEN_RESULT.path);
    await until(() => expect(notice()).not.toBe(""));
    mockedIpc.saveIsUnfamiliar.mockResolvedValue(false);
    await session().openSave(OPEN_RESULT.path);
    expect(notice()).toBe("");
  });

  it("says what a save from before 4.0 doesn't show", async () => {
    mockedIpc.saveIsUnfamiliar.mockResolvedValue(true);
    mockedIpc.openDocument.mockResolvedValue({
      ...OPEN_RESULT,
      capabilities: { ...OPEN_RESULT.capabilities, colonies: false },
    });
    await session().openSave(OPEN_RESULT.path);
    await until(() =>
      expect(notice()).toBe(
        "This save is from before version 4.0 of the game. You can edit the map, but colonies, rings and some details of planets and fleets aren't shown. Report a bug Dismiss",
      ),
    );
  });

  it("stays away when the core can't answer", async () => {
    mockedIpc.saveIsUnfamiliar.mockRejectedValue(new Error("closed"));
    await session().openSave(OPEN_RESULT.path);
    await until(() => expect(mockedIpc.saveIsUnfamiliar).toHaveBeenCalled());
    expect(notice()).toBe("");
    expect(session().status).toBe("ready");
  });
});
