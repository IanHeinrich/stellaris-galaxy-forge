import { renderToStaticMarkup } from "react-dom/server";
import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("zustand", () => import("../../test/zustandSnapshot"));

import { Issues } from "./Issues";
import { OPEN_RESULT } from "../../store/fixture";
import { useIssuesStore } from "../../store/issuesStore";
import { resetSession, session } from "../../store/sessionFixture";
import { appIssue, damagedPart } from "../../test/builders";
import { buttonIn, elements, shown } from "../../test/elements";
import { mockedIpc } from "../../test/ipc";
import { msg } from "../../lib/i18n";

const EMPIRE = damagedPart("country 0", "Red Giant Empire #0");
const FLEET = damagedPart("fleet 42", "TJell Corsairs #42", { systems: [2] });
const PLACELESS = damagedPart("galactic_object 1", "Elgerot #1", {
  systems: [1],
  message: msg("validation.entry_skipped.position", {
    entry: "Elgerot #1",
    at: "galactic_object 1",
    detail: "coordinate.x is not a number",
  }),
});
const AT_CENTRE =
  "A system with a damaged position is shown at the galaxy's centre. Move it to give it a new position.";

const text = () => shown(renderToStaticMarkup(<Issues />));

beforeEach(resetSession);

async function openWith(issues: ReturnType<typeof appIssue>[]) {
  mockedIpc.openDocument.mockResolvedValue({ ...OPEN_RESULT, issues });
  await session().openSave(OPEN_RESULT.path);
  useIssuesStore.getState().setFilter("all");
}

describe("the damaged parts in the Issues tab", () => {
  it("come first, each named by its message, and lead only to what is on the map", async () => {
    const isolated = [1, 2, 3].map((system) => appIssue({ systems: [system] }));
    await openWith([...isolated, EMPIRE, FLEET]);
    const heads = elements(<Issues />)
      .filter((el) => (el.props as { className?: string }).className === "browser-title")
      .map((el) => shown(renderToStaticMarkup(el)));
    expect(heads).toEqual(["Part of the save is damaged", "System with no hyperlanes"]);

    expect(text()).toContain("Red Giant Empire #0 is damaged");
    expect(text()).not.toContain("byte 36");
    expect(buttonIn(<Issues />, "Red Giant Empire #0 is damaged")!.props.disabled).toBe(true);
    expect(buttonIn(<Issues />, "TJell Corsairs #42 is damaged")!.props.disabled).toBe(false);
  });

  it("say how to place a system only when one has no position", async () => {
    await openWith([EMPIRE]);
    expect(text()).not.toContain(AT_CENTRE);
    await openWith([EMPIRE, PLACELESS]);
    expect(text()).toContain("Elgerot #1 has a damaged position");
    expect(text()).toContain(AT_CENTRE);
  });
});
