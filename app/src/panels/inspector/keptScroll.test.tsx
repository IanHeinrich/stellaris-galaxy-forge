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
