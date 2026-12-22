import { renderToStaticMarkup } from "react-dom/server";
import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../../../api/ipc");
vi.mock("../../../api/events");
vi.mock("zustand", () => import("../../../test/zustandSnapshot"));

import { bindStores } from "../../../store/bindStores";
import { useFileSessionStore } from "../../../store/fileSessionStore";
import { editResult, OPEN_RESULT, SCENARIO_RESULT } from "../../../store/fixture";
import { armSession, resetStores } from "../../../store/storeFixture";
import { saveMeta } from "../../../test/builders";
import { drawnBy, drawnField } from "../../../test/drawn";
import { flush } from "../../../test/flush";
import { mockedIpc } from "../../../test/ipc";
import { openWith } from "../../../test/session";
import { StatusBar } from "../../chrome/StatusBar";
import { TextField } from "../../EditField";
import { GalaxyView } from "./GalaxyView";

bindStores();

const META = saveMeta({ date: "2200.01.01", version: "Corona Borealis v4.6.2" });

beforeEach(async () => {
  resetStores();
  armSession();
  await openWith({ ...OPEN_RESULT, meta: META });
});

const page = () => drawnBy(() => renderToStaticMarkup(<GalaxyView />));
const field = () => drawnField(TextField, "Date") as { value: string; onCommit(v: string): void };

/** Types `text` over the date and waits for what it sends. */
async function type(text: string): Promise<void> {
  page();
  field().onCommit(text);
  await flush();
}

describe("the Date field", () => {
  it("stands above the settings, with the version left as text", () => {
    const html = page();
    expect(field().value).toBe("2200.01.01");
    expect(html).toContain('<div class="ins-sub muted">Corona Borealis v4.6.2</div>');
    expect(html).toContain("Ages and timers keep their time left");
  });

  it.each([
    ["2250.3.7", "2250.03.07"],
    ["  1999.12.30 ", "1999.12.30"],
    ["0050.01.01", "50.01.01"],
    ["-3.02.01", "-3.02.01"],
  ])("sends %s as %s", async (typed, date) => {
    mockedIpc.applyOp.mockResolvedValue(editResult());
    await type(typed);
    expect(mockedIpc.applyOp).toHaveBeenCalledWith({ type: "SetDate", date });
  });

  it("shows the date an edit left, on the page and in the status bar", async () => {
    const meta = { ...META, date: "2250.03.07" };
    mockedIpc.applyOp.mockResolvedValue(editResult({ meta }));
    await type("2250.03.07");
    page();
    expect(field().value).toBe("2250.03.07");
    expect(renderToStaticMarkup(<StatusBar />)).toContain("2250.03.07");
  });

  it.each(["", "soon", "2250", "2250.13.01", "2250.01.31", "2250.0.1"])(
    "sends nothing for %j",
    async (typed) => {
      await type(typed);
      expect(mockedIpc.applyOp).not.toHaveBeenCalled();
    },
  );

  it("has none in a scenario", async () => {
    mockedIpc.openAsScenario.mockResolvedValue(SCENARIO_RESULT);
    await openWith(SCENARIO_RESULT);
    expect(useFileSessionStore.getState().meta).toBeNull();
    expect(page()).not.toContain('aria-label="Date"');
  });
});
