import { renderToStaticMarkup } from "react-dom/server";
import { beforeEach, expect, it, vi } from "vitest";

vi.mock("../overlays/usePlacedBeside", { spy: true });

import { placeBeside, type Rect } from "../../lib/menuAim";
import { resetStores } from "../../store/storeFixture";
import { usePlacedBeside } from "../overlays/usePlacedBeside";
import { InitializerLegend } from "./InitializerLegend";

beforeEach(resetStores);

const at = (rect: Rect) => ({ getBoundingClientRect: () => rect });

/** Where the legend goes in a window `width` wide, its menu's row at `row` and its menu at `menu`. */
function placed(row: Rect, menu: Rect, width: number) {
  const anchor = { ...at(row), closest: () => at(menu) } as unknown as HTMLDivElement;
  renderToStaticMarkup(
    <InitializerLegend
      counts={[{ key: "basic_init_01", count: 2 }]}
      anchor={{ current: anchor }}
      onClose={() => undefined}
    />,
  );
  const [, , anchored, options = {}] = vi.mocked(usePlacedBeside).mock.lastCall!;
  const { rect, top } = anchored()!;
  const size = { width: 300, height: 400 };
  return placeBeside(rect, top, size, { width, height: 900 }, options.overlap, options.prefer);
}

it("stands beside the Layers menu, on its left where the window has no room on its right", () => {
  const menu = { left: 1090, top: 40, right: 1390, bottom: 880 };
  const row = { left: 1096, top: 200, right: 1384, bottom: 226 };
  expect(placed(row, menu, 1400)).toEqual({ left: 784, top: 200, side: "left" });
  expect(placed(row, menu, 1920)).toEqual({ left: 1396, top: 200, side: "right" });
});
