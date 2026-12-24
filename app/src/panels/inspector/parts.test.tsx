import { describe, expect, it, vi } from "vitest";
import { elements } from "../../test/elements";

vi.mock("../../api/ipc");
vi.mock("../../api/events");
vi.mock("zustand", () => import("../../test/zustandSnapshot"));

import { DrillRow } from "./parts";

function keyOnRow(key: string, onButtonInside: boolean) {
  const onOpen = vi.fn();
  const row = elements(
    <DrillRow onOpen={onOpen}>
      <button type="button">x</button>
    </DrillRow>,
  )[0] as unknown as { props: { onKeyDown(e: unknown): void } };
  const preventDefault = vi.fn();
  const currentTarget = {};
  const target = onButtonInside ? {} : currentTarget;
  row.props.onKeyDown({ key, preventDefault, target, currentTarget });
  return { opened: onOpen.mock.calls.length, prevented: preventDefault.mock.calls.length };
}

describe("a row that opens a page", () => {
  it.each(["Enter", " "])("opens on %j pressed on the row", (key) => {
    expect(keyOnRow(key, false)).toEqual({ opened: 1, prevented: 1 });
  });

  it.each(["Enter", " "])("leaves %j to a button inside it", (key) => {
    expect(keyOnRow(key, true)).toEqual({ opened: 0, prevented: 0 });
  });
});
