import type { ReactElement, ReactNode } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { beforeAll, beforeEach, describe, expect, it, vi } from "vitest";
import { elements } from "../../test/elements";
import { stubPrefs } from "../../test/prefs";

vi.mock("zustand", () => import("../../test/zustandSnapshot"));

import { useFileSessionStore } from "../../store/fileSessionStore";
import { useLayoutStore } from "../../store/app/layoutStore";
import { usePaintModStore } from "../../store/file/paintModStore";
import { PAINT_CHECK } from "../../lib/scenario/paintCopy";
import type { SaveReply } from "../../generated/SaveReply";
import { OPEN_RESULT, saveResult, SCENARIO_RESULT } from "../../store/fixture";
import { followSession } from "../../store/follow/document";
import { useQuestionStore } from "../../store/questionStore";
import { edit, resetSession, session } from "../../store/sessionFixture";
import { lastDrawn } from "../../test/drawn";
import { flush } from "../../test/flush";
import { mockedIpc } from "../../test/ipc";
import { questions } from "../../test/questions";
import { until } from "../../test/wait";
import { Dialog } from "../Dialog";
import { NewScenarioDialog, RouteCards, RouteHelp, ScenarioFrame } from "./NewScenarioDialog";
import { t } from "../../lib/i18n";

const BLANK = { name: "new_galaxy", radius: 400, coreRadius: 100, profile: "plain" as const };

const noop = () => undefined;

function radiogroup(tree: ReactNode): ReactElement<{ onKeyDown: (e: unknown) => void }> {
  const found = elements(tree).find(
    (el): el is ReactElement<{ onKeyDown: (e: unknown) => void }> =>
      (el.props as { role?: string }).role === "radiogroup",
  );
  expect(found).toBeDefined();
  return found!;
}

/** What the group hands its key handler; the focus move needs a DOM the static renderer has none of. */
const arrow = (key: string) => ({
  key,
  preventDefault: vi.fn(),
  stopPropagation: vi.fn(),
  currentTarget: { querySelectorAll: () => [] },
});

const checked = (tree: ReactNode) =>
  elements(tree)
    .filter((el) => el.type === "button")
    .map((el) => (el.props as { "aria-checked": boolean })["aria-checked"]);

type Submit = ReactElement<{ onSubmit: (e: unknown) => void }>;

const frameOf = (route: "blank" | "game", blank: Parameters<typeof ScenarioFrame>[0]["blank"]) => (
  <ScenarioFrame route={route} blank={blank}>
    {null}
  </ScenarioFrame>
);

function submit(tree: ReactNode): void {
  const form = elements(tree).find((el): el is Submit => el.type === "form");
  form!.props.onSubmit({ preventDefault: vi.fn() });
}

beforeEach(() => {
  vi.clearAllMocks();
  stubPrefs();
  useFileSessionStore.setState({ ...useFileSessionStore.getInitialState() });
  useLayoutStore.setState({ ...useLayoutStore.getInitialState(), scenarioDialog: true });
  usePaintModStore.setState({ ...usePaintModStore.getInitialState(), paintChoice: true });
});

describe("the two ways to start a scenario", () => {
  it("offers each as a card", () => {
    const html = renderToStaticMarkup(<NewScenarioDialog />);
    expect(html).toContain("Blank canvas");
    expect(html).toContain("A galaxy from the game");
    expect(html).toContain('role="radiogroup"');
  });

  it("marks only the chosen one", () => {
    expect(checked(<RouteCards route="blank" onRoute={noop} />)).toEqual([true, false]);
    expect(checked(<RouteCards route="game" onRoute={noop} />)).toEqual([false, true]);
  });

  it("moves the choice with the arrow keys, wrapping at both ends", () => {
    const onRoute = vi.fn();
    radiogroup(<RouteCards route="blank" onRoute={onRoute} />).props.onKeyDown(arrow("ArrowRight"));
    expect(onRoute).toHaveBeenCalledWith("game");

    radiogroup(<RouteCards route="game" onRoute={onRoute} />).props.onKeyDown(arrow("ArrowRight"));
    expect(onRoute).toHaveBeenLastCalledWith("blank");

    radiogroup(<RouteCards route="blank" onRoute={onRoute} />).props.onKeyDown(arrow("ArrowUp"));
    expect(onRoute).toHaveBeenLastCalledWith("game");
  });
});

describe("the blank canvas", () => {
  it("starts on the name and size the form shows", () => {
    const html = renderToStaticMarkup(<NewScenarioDialog />);
    expect(html).toContain(`value="${BLANK.name}"`);
    expect(html).toContain(`value="${BLANK.coreRadius}"`);
  });

  it("creates the scenario the form describes", () => {
    const newScenario = vi.fn();
    useFileSessionStore.setState({ newScenario });

    submit(frameOf("blank", BLANK));

    expect(newScenario).toHaveBeenCalledWith(BLANK.name, BLANK.radius, BLANK.coreRadius, "plain");
  });

  it("has a submit button, so Enter in a field creates it", () => {
    const html = renderToStaticMarkup(<NewScenarioDialog />);
    expect(html).toMatch(/<form.*<button type="submit" class="primary">Create<\/button>.*<\/form>/);
  });

  it("offers the Paint a Galaxy choice", () => {
    expect(renderToStaticMarkup(<NewScenarioDialog />)).toContain(t(PAINT_CHECK));
  });

  it("creates the scenario under the Paint a Galaxy profile once the box is checked", () => {
    const newScenario = vi.fn();
    useFileSessionStore.setState({ newScenario });

    const blank = { ...BLANK, profile: "paint_a_galaxy" as const };
    submit(frameOf("blank", blank));

    expect(newScenario).toHaveBeenCalledWith(
      BLANK.name,
      BLANK.radius,
      BLANK.coreRadius,
      "paint_a_galaxy",
    );
  });
});

describe("starting over a file with unsaved changes", () => {
  beforeAll(followSession);
  beforeEach(async () => {
    resetSession();
    await session().openSave(OPEN_RESULT.path);
    await edit();
    useLayoutStore.getState().showScenarioDialog();
    mockedIpc.newScenario.mockResolvedValue({ ...SCENARIO_RESULT, path: null });
    mockedIpc.saveDirs.mockResolvedValue([]);
  });

  it.each([
    ["Cancel", null, true, 0],
    ["Don't save", "discard", false, 1],
  ] as const)("%s", async (_button, reply, open, made) => {
    questions.mockReset();
    submit(frameOf("blank", BLANK));
    await until(() => expect(useQuestionStore.getState().asked).not.toBeNull());
    expect(useLayoutStore.getState().scenarioDialog).toBe(true);
    useQuestionStore.getState().answer(reply);
    await flush();
    expect(useLayoutStore.getState().scenarioDialog).toBe(open);
    expect(mockedIpc.newScenario).toHaveBeenCalledTimes(made);
  });

  it("waits, with nothing to cancel, while the file is saved on the way", async () => {
    questions.mockReturnValue("save");
    let land: (reply: SaveReply) => void = noop;
    mockedIpc.save.mockReturnValueOnce(new Promise((resolve) => (land = resolve)));
    const button = (label: string) =>
      new RegExp(`<button[^>]*?( disabled="")?>${label}</button>`).exec(
        renderToStaticMarkup(<NewScenarioDialog />),
      )?.[1];
    expect([button("Cancel"), button("Create")]).toEqual([undefined, undefined]);

    submit(frameOf("blank", BLANK));
    await until(() => expect(mockedIpc.save).toHaveBeenCalledTimes(1));
    expect([button("Cancel"), button("Create")]).toEqual([' disabled=""', ' disabled=""']);
    const { onClose, onDismiss } = lastDrawn(({ type }) => type === Dialog, "the form") as {
      onClose: () => void;
      onDismiss: () => void;
    };
    onClose();
    onDismiss();
    expect(useLayoutStore.getState().scenarioDialog).toBe(true);

    land(saveResult({ dirty: false }));
    await until(() => expect(useLayoutStore.getState().scenarioDialog).toBe(false));
    expect(mockedIpc.newScenario).toHaveBeenCalledTimes(1);
  });

  it("keeps the form when the player cancels on the way to a save to pick", async () => {
    questions.mockReturnValue(null);
    submit(frameOf("game", BLANK));
    await flush();
    expect(useLayoutStore.getState().scenarioDialog).toBe(true);
    expect(session().path).toBe(OPEN_RESULT.path);
  });
});

describe("a galaxy from the game", () => {
  it("picks a save and opens it as a plain scenario while the box is unticked", () => {
    const pickAndOpen = vi.fn();
    useFileSessionStore.setState({ pickAndOpen });

    const frame = frameOf("game", BLANK);
    expect(renderToStaticMarkup(frame)).toContain("Open a save…");
    submit(frame);

    expect(pickAndOpen).toHaveBeenCalledWith("scenario", "plain");
  });

  it("opens the save under the Paint a Galaxy profile once the box is checked", () => {
    const pickAndOpen = vi.fn();
    useFileSessionStore.setState({ pickAndOpen });

    const blank = { ...BLANK, profile: "paint_a_galaxy" as const };
    submit(frameOf("game", blank));

    expect(pickAndOpen).toHaveBeenCalledWith("scenario", "paint_a_galaxy");
  });

  it("says in two steps where that save comes from, with the Paint a Galaxy box under them", () => {
    const html = renderToStaticMarkup(<RouteHelp />);
    expect(html).toContain("save on day one");
    expect(html).toContain("Open that save here as a scenario.");
    expect(html).toContain(t(PAINT_CHECK));
  });
});
