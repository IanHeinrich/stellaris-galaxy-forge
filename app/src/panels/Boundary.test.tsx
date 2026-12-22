import type { ReactNode } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../api/ipc");
vi.mock("../api/events");
vi.mock("../api/invoke");
vi.mock("zustand", () => import("../test/zustandSnapshot"));

import { logAppError } from "../api/invoke";
import { useFileSessionStore } from "../store/fileSessionStore";
import { askSaveAnyway } from "../store/fileSessionStore.saveGate";
import { useProblemReportStore } from "../store/problemReportStore";
import { armSession, resetStores } from "../store/storeFixture";
import { buttonIn, buttons, shown } from "../test/elements";
import { mockedIpc } from "../test/ipc";
import { AreaFailed, Boundary } from "./Boundary";
import { closeFailed, OVERLAYS } from "./overlays/overlayList";
import { SaveAnywayDialog } from "./overlays/SaveAnywayDialog";
import { MapTooltip } from "./overlays/MapTooltip";

const ERROR = new Error("no such page");

/** A boundary as React runs it, since the static renderer runs none: `fail` is a child throwing. */
function hosted(props: Partial<Boundary["props"]> = {}) {
  const boundary = new Boundary({
    children: "the page",
    fallback: () => "the message",
    ...props,
  });
  boundary.setState = (patch: unknown) => {
    boundary.state = { ...boundary.state, ...(patch as { failed: boolean }) };
  };
  return {
    drawn: (): ReactNode => boundary.render(),
    retry: () => boundary.retry(),
    fail() {
      boundary.state = Boundary.getDerivedStateFromError();
      boundary.componentDidCatch(ERROR, { componentStack: "\n    at Page" });
    },
    /** Draws it again with `resetKey`, having failed already or not. */
    update(resetKey: unknown, failed: boolean) {
      const before = boundary.props;
      Object.assign(boundary, { props: { ...before, resetKey } });
      boundary.componentDidUpdate(before, { failed });
    },
  };
}

beforeEach(() => {
  resetStores();
  armSession();
});

describe("a part of the window that fails", () => {
  it("is replaced, logged with where it was, and mounted again on asking", () => {
    const area = hosted();
    expect(area.drawn()).toBe("the page");
    area.fail();
    expect(area.drawn()).toBe("the message");
    const [[logged]] = vi.mocked(logAppError).mock.calls;
    expect(logged).toContain("no such page");
    expect(logged).toMatch(/\n {4}at Page$/);
    area.retry();
    expect(area.drawn()).toBe("the page");
  });

  it("is tried again when its key changes, but not by the change it failed on", () => {
    const area = hosted({ resetKey: "issues" });
    area.fail();
    area.update("inspector", false);
    expect(area.drawn()).toBe("the message");
    area.update("changes", true);
    expect(area.drawn()).toBe("the page");
  });

  it("leaves a message with Try again and the report", async () => {
    mockedIpc.problemReport.mockResolvedValue("report");
    const retry = vi.fn();
    const message = <AreaFailed place="dock" onRetry={retry} />;
    const html = renderToStaticMarkup(message);
    expect(shown(html)).toContain("This part of Galaxy Forge stopped working.");
    expect(buttons(html)).toEqual(["Try again", "Report a problem"]);
    buttonIn(message, "Try again")!.props.onClick();
    expect(retry).toHaveBeenCalledTimes(1);
    buttonIn(message, "Report a problem")!.props.onClick();
    expect(useProblemReportStore.getState().open).toBe(true);
  });
});

describe("a dialog that fails", () => {
  const overlay = (Shown: unknown) => OVERLAYS.find((each) => each.Shown === Shown)!;

  it("closes as Cancel does, so the save waiting on it ends, and the player is told", async () => {
    const answer = askSaveAnyway(useFileSessionStore, {
      title: "status.cloud_save.title",
      question: "status.game_running.question",
    });
    closeFailed(overlay(SaveAnywayDialog));
    expect(await answer).toBe(false);
    expect(useFileSessionStore.getState().saveAnywayPrompt).toBeNull();
    expect(useProblemReportStore.getState().crash).not.toBeNull();
  });

  it("is only logged when it is a tooltip", () => {
    closeFailed(overlay(MapTooltip));
    expect(useProblemReportStore.getState().crash).toBeNull();
  });
});
