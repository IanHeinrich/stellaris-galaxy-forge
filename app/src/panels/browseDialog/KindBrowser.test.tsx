import type { ReactElement } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../useTextureUrl", () => ({ useTextureUrl: () => undefined }));
vi.mock("./useBeside", () => ({ useBeside: () => undefined }));
vi.mock("zustand", () => import("../../test/zustandSnapshot"));
vi.mock("react", async () => ({
  ...(await (await import("../../test/hookHost")).hostedReact()),
  useMemo: (make: () => unknown) => make(),
}));

import type { AnomalyChoice } from "../../generated/AnomalyChoice";
import type { ModifierChoice } from "../../generated/ModifierChoice";
import type { PickerTarget } from "../../lib/details/picker";
import { bindStores } from "../../store/bindStores";
import { useAnomalyPickerStore } from "../../store/bodies/anomalyPickerStore";
import { useModifierPickerStore } from "../../store/bodies/modifierPickerStore";
import { modifierChoice } from "../../store/fixtures/planet";
import { resetStores } from "../../store/storeFixture";
import { planetPage } from "../../test/builders";
import { drawnBrowseKeys, drawnBy, drawnButton, lastDrawn } from "../../test/drawn";
import { hookHost } from "../../test/hookHost";
import { mockedIpc } from "../../test/ipc";
import { pickerTarget } from "../../test/pickerTarget";
import { until } from "../../test/wait";
import { MODIFIER_PICKER } from "../inspector/entity/bodies/modifiers/ModifierPicker";
import { ANOMALY_PICKER } from "../inspector/entity/bodies/sites/AnomalyPicker";
import type { PickerKind } from "../inspector/entity/picker/EntityPicker";
import { BrowseDialog, type BrowseDialogProps } from "./BrowseDialog";
import { KindBrowser, type KindMode } from "./KindBrowser";

bindStores();

const anomaly = (key: string, name: string, level: number): AnomalyChoice => ({
  key,
  name,
  level,
  description: null,
  usual: level < 5,
});
const ANOMALIES = [
  anomaly("ice_category", "Abandoned Ice Mine", 2),
  anomaly("signal_category", "Faint Signal", 8),
];
const MODIFIERS: ModifierChoice[] = [
  modifierChoice("lush", "Lush"),
  modifierChoice("mineral_poor", "Mineral Poor"),
];

/** The body the browser adds to, its adds answered with `true` and kept. */
function body() {
  const target = pickerTarget(planetPage({ id: 40, class: "pc_barren", size: 12 }));
  const addAnomaly = vi.fn<PickerTarget["edits"]["addAnomaly"]>(async () => true);
  const addModifier = vi.fn<PickerTarget["edits"]["addModifier"]>(async () => true);
  return {
    target: { ...target, edits: { ...target.edits, addAnomaly, addModifier } },
    addAnomaly,
    addModifier,
  };
}

/** The component `element` is of, run as React runs it. */
function run(element: ReactElement): ReactElement {
  return (element.type as (props: unknown) => ReactElement)(element.props);
}

/** The browser of `kind` open on `target`, its effects and its frame's run after each render. */
async function opened<R, C extends string, T>(
  kind: PickerKind<R, C, T>,
  target: PickerTarget,
  mode: KindMode<R>,
) {
  const onClose = vi.fn();
  const host = hookHost(() =>
    drawnBy(() => {
      run(run(run(<KindBrowser kind={kind} target={target} mode={mode} onClose={onClose} />)));
      return "";
    }),
  );
  const draw = () => {
    host.render();
    // A row highlighted by an effect is drawn by the render after it.
    host.render();
  };
  draw();
  await until(() => {
    draw();
    expect(list().unread).toBe(false);
  });
  return { draw, onClose };
}

const list = () =>
  lastDrawn(
    ({ type }) => type === BrowseDialog,
    "the window",
  ) as unknown as BrowseDialogProps<string>;
const press = (key: string, repeat = false) =>
  drawnBrowseKeys()({ key, repeat, preventDefault: () => undefined, target: {} });
const html = (of: ReactElement) => drawnBy(() => renderToStaticMarkup(of));

beforeEach(() => {
  resetStores();
  vi.stubGlobal("HTMLElement", class {});
  mockedIpc.getAnomalyChoices.mockResolvedValue(ANOMALIES);
  mockedIpc.getModifierChoices.mockResolvedValue(MODIFIERS);
});

describe("a picker's kind in the browser", () => {
  it("lists its rows under their headings, by the groups its chips are", async () => {
    const { target } = body();
    const { draw } = await opened(ANOMALY_PICKER, target, { kind: "one" });
    expect(list().title).toBe("Add an anomaly");
    expect(list().tree).toMatchObject({
      total: 2,
      selected: null,
      groups: [
        { id: "Usual", count: 1 },
        { id: "Low", count: 1 },
        { id: "Middle", count: 0 },
        { id: "High", count: 1 },
      ],
    });
    expect(list().keys).toEqual(["ice_category", "signal_category"]);
    expect(list().highlighted).toBe("ice_category");

    list().tree?.onSelect("High");
    draw();
    expect(list().tree?.selected).toBe("High");
    expect(list().keys).toEqual(["signal_category"]);
    expect(list().highlighted).toBe("signal_category");

    list().onQuery("nothing");
    draw();
    expect(list().keys).toEqual([]);
    expect(html(<>{list().foot}</>)).toContain('class="primary" disabled=""');
  });

  it("adds and stays open until Done", async () => {
    const { target, addModifier } = body();
    const { draw, onClose } = await opened(MODIFIER_PICKER, target, { kind: "stay" });
    expect(html(<>{list().foot}</>)).toContain("Enter adds the one you&#x27;re on.");
    draw();
    press("Enter");
    await until(() => expect(useModifierPickerStore.getState().added).not.toBeNull());
    draw();
    press("ArrowDown");
    draw();
    expect(list().highlighted).toBe("mineral_poor");
    press("Enter");
    await until(() => expect(addModifier).toHaveBeenCalledTimes(2));
    expect(addModifier.mock.calls.map(([choice]) => choice.modifier)).toEqual([
      "lush",
      "mineral_poor",
    ]);
    expect(onClose).not.toHaveBeenCalled();

    draw();
    drawnButton("Done").onClick();
    expect(onClose).toHaveBeenCalledTimes(1);
  });

  it("picks one, and closes once it is there", async () => {
    const { target, addAnomaly } = body();
    const { draw, onClose } = await opened(ANOMALY_PICKER, target, { kind: "one" });
    html(<>{list().foot}</>);
    addAnomaly.mockResolvedValueOnce(false);
    drawnButton("Add Abandoned Ice Mine").onClick();
    await until(() => expect(addAnomaly).toHaveBeenCalledTimes(1));
    draw();
    expect(onClose, "a refused add leaves it open").not.toHaveBeenCalled();

    press("Enter", true);
    expect(addAnomaly, "a held Enter picks nothing").toHaveBeenCalledTimes(1);
    press("Enter");
    await until(() => expect(useAnomalyPickerStore.getState().target).toBeNull());
    draw();
    expect(addAnomaly.mock.calls).toEqual([["ice_category"], ["ice_category"]]);
    expect(onClose).toHaveBeenCalledTimes(1);
  });

  it("closes and hands over the pick whose place is clicked on the map", async () => {
    const { target, addAnomaly } = body();
    const calls: string[] = [];
    const { onClose } = await opened(ANOMALY_PICKER, target, {
      kind: "place",
      onPlace: (row, button) => calls.push(`${row.key} ${button}`),
    });
    onClose.mockImplementation(() => calls.push("closed"));
    html(<>{list().foot}</>);
    drawnButton("Place on the map").onClick();
    expect(calls).toEqual(["closed", "ice_category 0"]);
    expect(addAnomaly).not.toHaveBeenCalled();
  });
});
