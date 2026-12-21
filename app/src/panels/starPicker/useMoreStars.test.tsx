import { renderToStaticMarkup } from "react-dom/server";
import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../../api/ipc");
vi.mock("../../api/events");
vi.mock("zustand", () => import("../../test/zustandSnapshot"));

import { useGameDataStore } from "../../store/gameDataStore";
import { useStarPickerStore, type StarOffer } from "../../store/starPickerStore";
import { resetStores } from "../../store/storeFixture";
import { regularStarView, starClassView } from "../../test/builders";
import { iconPickerRows } from "../iconPickerRows";
import { useShortStarItems } from "./useMoreStars";

const VIEWS = [
  regularStarView("sc_g", "pc_g_star"),
  regularStarView("sc_m", "pc_m_star"),
  starClassView("sc_o", "pc_o_star"),
  starClassView("sc_binary_1", "pc_g_star", "pc_m_star"),
];
const onPick = vi.fn();

/** The rows a field of `keys` ends up with, and what picking one does. */
function short(keys: string[], current: string | null, kind: "classes" | "types" = "classes") {
  const offer: StarOffer = { kind, keys };
  let out!: ReturnType<typeof useShortStarItems>;
  function Field() {
    out = useShortStarItems(
      keys.map((key) => ({ key, label: key })),
      current,
      offer,
      onPick,
    );
    return null;
  }
  renderToStaticMarkup(<Field />);
  return { labels: out.items.map((i) => i.label), items: out.items, pick: out.onPick, offer };
}

beforeEach(() => {
  onPick.mockClear();
  resetStores();
  useGameDataStore.setState({ starClasses: new Map(VIEWS.map((v) => [v.key, v])) });
});

describe("a star field's short list", () => {
  it("holds the regular stars and the current one, then More stars…", () => {
    const keys = VIEWS.map((v) => v.key);
    expect(short(keys, null).labels).toEqual(["sc_g", "sc_m", "More stars… (2)"]);
    expect(short(keys, "sc_o").labels).toEqual(["sc_g", "sc_m", "sc_o", "More stars… (1)"]);
    const types = ["pc_g_star", "pc_m_star", "pc_o_star"];
    expect(short(types, null, "types").labels).toEqual([
      "pc_g_star",
      "pc_m_star",
      "More stars… (1)",
    ]);
  });

  it("stays whole when it has nothing else, or no regular star, as among binaries", () => {
    expect(short(["sc_g", "sc_m"], null).labels).toEqual(["sc_g", "sc_m"]);
    expect(short(["sc_binary_1"], null).labels).toEqual(["sc_binary_1"]);
  });

  it("hands on a listed star, and opens the picker for the rest", () => {
    const { items, pick, offer } = short(["sc_g", "sc_o"], "sc_g");
    pick("sc_g");
    expect(onPick).toHaveBeenCalledExactlyOnceWith("sc_g");

    pick(items[items.length - 1].key);
    expect(onPick).toHaveBeenCalledOnce();
    const { picking, highlighted } = useStarPickerStore.getState();
    if (picking?.kind !== "one") throw new Error("the star picker is not open");
    expect(picking.offer).toBe(offer);
    picking.onPick("sc_o");
    expect(onPick).toHaveBeenLastCalledWith("sc_o");
    expect(highlighted).toBe("sc_g");
  });

  it("keeps More stars… in reach whatever the filter says", () => {
    const { items } = short(["sc_g", "sc_o"], null);
    expect(iconPickerRows(items, "hypergiant").map((r) => r.item.label)).toEqual([
      "More stars… (1)",
    ]);
  });
});
