import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it, vi } from "vitest";

vi.mock("../../api/ipc");
vi.mock("../../api/events");
// Only the Terran flag has been drawn, so the other empire shows its map colour.
vi.mock("../useTextureUrl", () => ({
  useTextureUrl: (keys: readonly string[]) =>
    keys.includes("flag:terran") ? "data:terran" : undefined,
}));

import { t } from "../../lib/i18n";
import { drawnBy, drawnField } from "../../test/drawn";
import { ComboField, ComboRowContent } from "../ComboField";
import { comboMatches, firstHighlight } from "../comboMatches";
import { EmpireField, type EmpireChoice, type UnownedChoice } from "./EmpireField";

const TERRAN: EmpireChoice = {
  id: 0,
  name: "Terran Federation",
  flagKey: "flag:terran",
  color: "#112233",
};
const TZYNN: EmpireChoice = { id: 7, name: "Tzynn Empire", flagKey: null, color: "#445566" };

describe("the empire field", () => {
  const onPick = vi.fn();
  const field = (
    over: {
      empires?: readonly EmpireChoice[];
      current?: EmpireChoice | null;
      unowned?: UnownedChoice;
      disabledReason?: string;
    } = {},
  ) =>
    drawnBy(() =>
      renderToStaticMarkup(
        <EmpireField
          sends={null}
          label="Owner"
          empires={[TERRAN, TZYNN]}
          current={TERRAN}
          onPick={onPick}
          {...over}
        />,
      ),
    );
  const combo = () => drawnField(ComboField, t("core.field.owner"));

  it("shows the current empire, or that there is none", () => {
    const html = field();
    expect(html).toContain('value="Terran Federation"');
    expect(html).toContain('title="Find an empire by name"');
    expect(html).not.toContain("disabled");
    expect(field({ current: null })).toContain(`value="${t("entity.empire_field.unowned")}"`);
  });

  it("puts each empire's flag before its name, or its map colour until the flag is drawn", () => {
    field();
    const [terran, tzynn] = combo().items.map((item) =>
      renderToStaticMarkup(<ComboRowContent item={item} />),
    );
    expect(terran).toMatch(/<img class="emblem" src="data:terran" alt=""\/><\/span>Terran/);
    expect(tzynn).toMatch(/class="swatch" style="background:#445566"><\/span><\/span>Tzynn/);
  });

  it("filters by name, ignoring case", () => {
    field();
    const names = (query: string) => comboMatches(combo().items, query).map((item) => item.label);
    expect(names("")).toEqual(["Terran Federation", "Tzynn Empire"]);
    expect(names(" tzy ")).toEqual(["Tzynn Empire"]);
    expect(names("blorg")).toEqual([]);
  });

  it("hands over the picked empire's id", () => {
    field();
    combo().onPick("7");
    expect(onPick).toHaveBeenCalledExactlyOnceWith(7);
  });

  it("lists Unowned first and finds it by name, only where it is offered", () => {
    const pickUnowned = vi.fn();
    field({ unowned: { onPick: pickUnowned } });
    const names = (query: string) => comboMatches(combo().items, query).map((item) => item.label);
    expect(names("")).toEqual(["Unowned", "Terran Federation", "Tzynn Empire"]);
    expect(names("unow")).toEqual(["Unowned"]);
    onPick.mockClear();
    combo().onPick(combo().items[0].key);
    expect(pickUnowned).toHaveBeenCalledOnce();
    expect(onPick).not.toHaveBeenCalled();
  });

  it("starts the highlight on an empire, so Enter doesn't pick Unowned by accident", () => {
    field({
      unowned: { onPick: vi.fn() },
      empires: [TERRAN, { ...TZYNN, name: "United Nations" }],
    });
    const start = (query: string) => {
      const shown = comboMatches(combo().items, query);
      return shown[firstHighlight(shown)].label;
    };
    expect(start("")).toBe("Terran Federation");
    expect(start("un")).toBe("United Nations");
    expect(start("unow")).toBe("Unowned");
  });

  it("is disabled with the reason on hover", () => {
    const html = field({ disabledReason: "No empire can hold this system" });
    expect(html).toContain("disabled");
    expect(html).toContain('title="No empire can hold this system"');
  });
});
