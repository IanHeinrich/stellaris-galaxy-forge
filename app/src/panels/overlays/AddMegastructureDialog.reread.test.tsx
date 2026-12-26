import type { ComponentProps, ReactElement } from "react";
import { beforeEach, expect, it, vi } from "vitest";

vi.mock("../useTextureUrl", () => ({ useTextureUrl: () => undefined }));
vi.mock("../browseDialog/useBeside", () => ({ useBeside: () => undefined }));
vi.mock("zustand", () => import("../../test/zustandSnapshot"));
vi.mock("react", async () => ({
  ...(await (await import("../../test/hookHost")).hostedReact()),
  useMemo: (make: () => unknown) => make(),
  useId: () => "stages",
}));

import type { MegastructureFit } from "../../generated/MegastructureFit";
import { bindStores } from "../../store/bindStores";
import { useGameDataStore } from "../../store/gameDataStore";
import { useMegastructureAddStore } from "../../store/megastructures/megastructureAdd";
import { megastructureFits } from "../../test/builders";
import { drawnBy, lastDrawn } from "../../test/drawn";
import { hookHost } from "../../test/hookHost";
import { mockedIpc } from "../../test/ipc";
import { until } from "../../test/wait";
import { BrowseDialog, type BrowseDialogProps } from "../browseDialog/BrowseDialog";
import { WindowFoot } from "../browseDialog/WindowFoot";
import { AddMegastructureDialog } from "./AddMegastructureDialog";
import { LOOM, setUpDialog, SYSTEM } from "./addMegastructureFixture";
import { MegastructureStages } from "./MegastructureParts";

bindStores();

const DYSON = ["dyson_sphere_0", "dyson_sphere_5"];
const offered = (...keys: string[]) => [...megastructureFits(keys).values()];

/** The component `element` is of, run as React runs it. */
function run(element: ReactElement): ReactElement {
  return (element.type as (props: unknown) => ReactElement)(element.props);
}

/** The open window, its effects and its frame's run after each render. */
function opened() {
  const host = hookHost(() =>
    drawnBy(() => {
      run(run(run(<AddMegastructureDialog />)));
      return "";
    }),
  );
  return {
    draw() {
      host.render();
      host.render();
    },
  };
}

const list = () =>
  lastDrawn(
    ({ type }) => type === BrowseDialog,
    "the window",
  ) as unknown as BrowseDialogProps<string>;
const foot = () =>
  lastDrawn(({ type }) => type === WindowFoot, "its foot") as unknown as { disabled: boolean };
const stage = () =>
  lastDrawn(({ type }) => type === MegastructureStages, "the stages") as unknown as {
    current: string;
    onSelect(key: string): void;
  };
const listed = () => ({ count: list().keys.length, unread: Boolean(list().unread) });

/** Reads the game data again, the shell answering `fits` once the test lets it. */
function reload(version: number): (fits: MegastructureFit[]) => void {
  let answer: (fits: MegastructureFit[]) => void = () => undefined;
  mockedIpc.getMegastructureFits.mockReturnValueOnce(new Promise((done) => (answer = done)));
  useGameDataStore.setState({ version });
  return answer;
}

beforeEach(async () => {
  await setUpDialog();
  useMegastructureAddStore.setState({ fits: null, fitsAt: null, prompt: null });
  mockedIpc.getMegastructureFits.mockResolvedValueOnce(offered(...DYSON, ...LOOM));
  useMegastructureAddStore.getState().open(SYSTEM, { kind: "body", body: 1, star: true });
});

it("keeps its list and the stage picked while the game data is read again", async () => {
  const { draw } = opened();
  draw();
  expect(listed()).toEqual({ count: 0, unread: true });
  await until(() => expect(useMegastructureAddStore.getState().fits).not.toBeNull());
  draw();
  stage().onSelect("loom_1");
  draw();

  const answer = reload(1);
  draw();
  expect(listed()).toEqual({ count: 2, unread: false });
  expect(stage().current).toBe("loom_1");

  answer(offered(...LOOM));
  await until(() => {
    draw();
    expect(listed()).toEqual({ count: 1, unread: false });
  });
  expect(stage().current).toBe("loom_1");
  expect(foot().disabled).toBe(false);
});

it("picks no other megastructure once a reload loses the one it opened on", async () => {
  const { draw } = opened();
  draw();
  await until(() => expect(useMegastructureAddStore.getState().fits).not.toBeNull());
  draw();
  expect(stage().current).toBe("dyson_sphere_5");

  reload(1)(offered(...LOOM));
  draw();
  await until(() => {
    draw();
    expect(listed()).toEqual({ count: 1, unread: false });
  });
  expect(list().highlighted).toBeNull();
  expect(foot().disabled).toBe(true);

  list().onHighlight(list().keys[0]);
  draw();
  expect(stage().current).toBe("loom_5");
  expect(foot().disabled).toBe(false);
});

it("brings the stage picked into view as it changes, and leaves the details where they are otherwise", async () => {
  const { draw } = opened();
  draw();
  await until(() => expect(useMegastructureAddStore.getState().fits).not.toBeNull());
  draw();
  const scrollIntoView = vi.fn();
  vi.stubGlobal("document", { getElementById: () => ({ scrollIntoView }) });
  let current = "dyson_sphere_5";
  const props = stage() as unknown as ComponentProps<typeof MegastructureStages>;
  const host = hookHost(() => MegastructureStages({ ...props, current }));
  host.render();
  host.render();
  expect(scrollIntoView, "as it opens").toHaveBeenCalledTimes(1);
  current = "dyson_sphere_0";
  host.render();
  expect(scrollIntoView).toHaveBeenCalledTimes(2);
  vi.unstubAllGlobals();
});
