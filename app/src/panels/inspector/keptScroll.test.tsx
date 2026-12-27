import { renderToStaticMarkup } from "react-dom/server";
import { beforeEach, expect, it, vi } from "vitest";

vi.mock("react", async () => (await import("../../test/hookHost")).hostedReact("place"));
vi.mock("zustand", () => import("../../test/zustandSnapshot"));
vi.mock("../useTextureUrl", () => ({ useTextureUrl: () => undefined }));

import { bodyEntry, useInspectorStore } from "../../store/inspectorStore";
import { useLayoutStore } from "../../store/app/layoutStore";
import { hookHost, scroller } from "../../test/hookHost";
import { Inspector } from "./Inspector";
import { open, resetStores, SYSTEM } from "./inspectorFixture";
import { openOnOverview } from "./system/openOnOverview";

beforeEach(() => {
  vi.clearAllMocks();
  vi.useFakeTimers();
  resetStores();
});

it("a page opens at its top, and going back returns to where each page was", async () => {
  await open("scenario");
  useLayoutStore.getState().showInspector();
  scroller.scrollTop = 90;
  const host = hookHost(() => renderToStaticMarkup(<Inspector />));
  const inspector = useInspectorStore.getState();
  const topAfter = (move: () => void) => {
    move();
    host.render();
    return scroller.scrollTop;
  };
  expect(topAfter(() => undefined)).toBe(0);

  scroller.scrollTop = 400;
  expect(topAfter(() => inspector.open(bodyEntry(SYSTEM, 1, "One")))).toBe(0);
  scroller.scrollTop = 250;
  expect(topAfter(() => inspector.open(bodyEntry(SYSTEM, 2, "Two")))).toBe(0);
  expect(topAfter(() => inspector.back())).toBe(250);
  expect(topAfter(() => inspector.back())).toBe(400);
});

it.each<[string, () => unknown]>([
  ["Back", () => useInspectorStore.getState().back()],
  ["Escape", () => useInspectorStore.getState().escape()],
  ["the crumb", () => useInspectorStore.getState().popTo(0)],
])("%s from a page opened in Contents returns to Contents, where it was", async (_, leave) => {
  await open("scenario");
  useLayoutStore.getState().showInspector();
  const host = hookHost(() => renderToStaticMarkup(<Inspector />));
  host.render();
  useInspectorStore.getState().setTab("contents");
  host.render();
  scroller.scrollTop = 400;

  openOnOverview(() => useInspectorStore.getState().open(bodyEntry(SYSTEM, 1, "One")));
  host.render();
  expect(useInspectorStore.getState().tab).toBe("overview");
  scroller.scrollTop = 250;

  leave();
  host.render();
  expect(useInspectorStore.getState().tab).toBe("contents");
  expect(scroller.scrollTop).toBe(400);
});
