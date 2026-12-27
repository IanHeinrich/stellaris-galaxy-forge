import type { ComponentProps, ReactElement } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../useTextureUrl", () => ({ useTextureUrl: () => undefined }));
vi.mock("zustand", () => import("../../test/zustandSnapshot"));
vi.mock("react", async () => (await import("../../test/hookHost")).hostedReact());

import type { AnomalyChoice } from "../../generated/AnomalyChoice";
import type { DepositChoice } from "../../generated/DepositChoice";
import type { FlagRow } from "../../generated/FlagRow";
import type { ModifierChoice } from "../../generated/ModifierChoice";
import { modifierPickRows } from "../../lib/details/modifierPicker";
import type { PickerTarget, PickTarget } from "../../lib/details/picker";
import { addButton } from "../inspector/entity/picker/pickerItem";
import { t } from "../../lib/i18n";
import { bindStores } from "../../store/bindStores";
import { useAnomalyPickerStore } from "../../store/bodies/anomalyPickerStore";
import { useModifierPickerStore } from "../../store/bodies/modifierPickerStore";
import { usePlanetDataStore } from "../../store/bodies/planetDataStore";
import { depositTypeView, modifierChoice } from "../../store/fixtures/planet";
import { useFlagPickerStore, type FlagPickTarget } from "../../store/pickers/flagPickerStore";
import { resetStores } from "../../store/storeFixture";
import { planetPage } from "../../test/builders";
import { drawnBrowseKeys, drawnBy, drawnButton, lastDrawn } from "../../test/drawn";
import { hookHost } from "../../test/hookHost";
import { mockedIpc } from "../../test/ipc";
import { pickerTarget } from "../../test/pickerTarget";
import { until } from "../../test/wait";
import { DEPOSIT_PICKER } from "../inspector/entity/bodies/deposits/DepositPicker";
import { MODIFIER_PICKER } from "../inspector/entity/bodies/modifiers/ModifierPicker";
import { Dialog } from "../Dialog";
import { ANOMALY_PICKER } from "../inspector/entity/bodies/sites/AnomalyPicker";
import { FLAG_PICKER } from "../inspector/flags/FlagPicker";
import type { PickerKind } from "../inspector/entity/picker/EntityPicker";
import { BrowseDialog, type BrowseDialogProps } from "./BrowseDialog";
import { GroupTree } from "./GroupTree";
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

const clearedBy = (key: string, tech: string, name: string) =>
  depositTypeView(key, {
    blocker: true,
    clearing: { cost: [], days: 180, techs: [{ key: tech, name }] },
  });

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
async function opened<R, C extends string, T, G extends PickTarget>(
  kind: PickerKind<R, C, T, G>,
  target: G,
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
const details = () => html(<>{list().detail}</>);
const press = (key: string, repeat = false, target: object = {}) =>
  drawnBrowseKeys()({ key, repeat, preventDefault: () => undefined, target });
/** Presses Escape in the window drawn last. */
function escape() {
  const props = lastDrawn(({ type }) => type === Dialog, "the dialog");
  hookHost(() =>
    drawnBy(() => {
      run(<Dialog {...(props as unknown as ComponentProps<typeof Dialog>)} />);
      return "";
    }),
  ).render();
  const window = lastDrawn(({ props }) => props.role === "dialog", "the window");
  (window as unknown as { onKeyDown(e: unknown): void }).onKeyDown({
    key: "Escape",
    stopPropagation: () => undefined,
  });
}
const html = (of: ReactElement) => drawnBy(() => renderToStaticMarkup(of));

beforeEach(() => {
  resetStores();
  vi.stubGlobal("HTMLElement", class {});
  vi.stubGlobal("document", { activeElement: null, addEventListener: () => undefined });
  mockedIpc.getAnomalyChoices.mockResolvedValue(ANOMALIES);
  mockedIpc.getModifierChoices.mockResolvedValue(MODIFIERS);
});

describe("a picker's kind in the browser", () => {
  it("lists its rows under their headings, by the groups its chips are", async () => {
    const { target } = body();
    const { draw } = await opened(ANOMALY_PICKER, target, { kind: "one" });
    expect(list().title).toBe("Add an anomaly to Planet");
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

  it("words only the rows it draws of a list of thousands", async () => {
    const many = Array.from({ length: 3000 }, (_, i): FlagRow => ({
      level: "system",
      name: `flag_${i}`,
      label: `flag_${i}`,
      set: true,
      template: null,
      sources: ["vanilla"],
    }));
    mockedIpc.searchFlags.mockResolvedValue(many);
    mockedIpc.getFlagGroups.mockResolvedValue([]);
    const item = vi.fn(FLAG_PICKER.item);
    const target: FlagPickTarget = { key: "brush", level: "system", choose: () => undefined };
    const { draw } = await opened({ ...FLAG_PICKER, item }, target, { kind: "stay" });
    list().onQuery("flag");
    await until(() => {
      draw();
      expect(list().keys, "the typed name, then each flag").toHaveLength(3001);
    });
    item.mockClear();
    draw();
    expect(item.mock.calls.length).toBeLessThan(10);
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

  it("says Added on the row an add turned off, and why another is off in its details", async () => {
    const { target, addModifier } = body();
    const kind: typeof MODIFIER_PICKER = {
      ...MODIFIER_PICKER,
      useRowControls: undefined,
      item: (row) => {
        const added = addModifier.mock.calls.length > 0;
        const held = added || row.label !== "Lush" ? "This planet already has it" : null;
        return { ...MODIFIER_PICKER.item(row), buttons: [addButton(row.label, { held })] };
      },
    };
    const { draw } = await opened(kind, target, { kind: "stay" });
    const texts = () => {
      const { keys, rows } = list();
      const drawn = keys.map((key) => html(<>{rows.renderRow(key, false)}</>));
      return drawn.map((row) => /<button[^>]*>([^<]*)</.exec(row)?.[1]);
    };
    expect(texts()).toEqual(["Add", "Has it"]);
    draw();
    press("Enter");
    draw();
    expect(texts()).toEqual(["Added", "Has it"]);
    draw();
    press("ArrowDown");
    draw();
    expect(details()).toContain('<span class="dp-card-warn">This planet already has it</span>');
    draw();
    press("ArrowUp");
    draw();
    expect(details(), "no warning after the player's own add").toContain(
      '<span class="dp-card-note muted">This planet already has it</span>',
    );
  });

  it("adds by Enter in the days a modifier lasts, whose arrows stay the field's", async () => {
    const { target, addModifier } = body();
    const { draw } = await opened(MODIFIER_PICKER, target, { kind: "stay" });
    useModifierPickerStore.getState().setDays(90);
    draw();
    const field = Object.assign(new HTMLElement(), { tagName: "INPUT", type: "number" });
    press("ArrowDown", false, field);
    draw();
    expect(list().highlighted).toBe("lush");
    press("Enter", false, field);
    expect(addModifier.mock.calls).toEqual([[MODIFIERS[0], 90]]);
  });

  it("adds nothing while the days are no number of them, and says so by the field", async () => {
    const { target, addModifier } = body();
    const { draw } = await opened(MODIFIER_PICKER, target, { kind: "stay" });
    const type = (value: string) => {
      details();
      const days = lastDrawn(({ props }) => props.type === "number", "the days");
      (days as { onChange(e: unknown): void }).onChange({ target: { value } });
      draw();
    };
    const field = Object.assign(new HTMLElement(), { tagName: "INPUT", type: "number" });
    const wrong = "Enter a whole number of days, 1 or more";
    for (const text of ["", "0", "1.5"]) {
      type(text);
      press("Enter", false, field);
      const { detail, rows } = list();
      expect(html(<>{detail}</>).split(wrong), text).toHaveLength(2);
      expect(html(<>{rows.renderRow("lush", true)}</>)).toContain(`title="${wrong}"`);
      draw();
    }
    await useModifierPickerStore.getState().add(modifierPickRows(MODIFIERS, [], null, () => "")[0]);
    expect(addModifier).not.toHaveBeenCalled();
    type("90");
    press("Enter", false, field);
    expect(details()).not.toContain(wrong);
    expect(addModifier.mock.calls).toEqual([[MODIFIERS[0], 90]]);
  });

  it("takes back a warning by Escape, and closes by the next", async () => {
    const { target } = body();
    mockedIpc.getDepositChoices.mockResolvedValue([
      {
        key: "d_energy_1",
        family: "d_energy_1",
        amount: null,
        category: "Energy",
        usual: true,
        description: null,
        event_only: false,
      },
    ]);
    const addWarnings = () => ["The game will remove another"];
    const { draw, onClose } = await opened(
      DEPOSIT_PICKER,
      { ...target, addWarnings },
      { kind: "stay" },
    );
    press("Enter");
    draw();
    expect(html(<>{list().foot}</>)).toContain("The game will remove another");
    draw();
    escape();
    draw();
    expect(html(<>{list().foot}</>)).not.toContain("The game will remove another");
    expect(onClose).not.toHaveBeenCalled();
    draw();
    escape();
    expect(onClose).toHaveBeenCalledTimes(1);
  });

  it("picks one, and closes once it is there", async () => {
    const { target, addAnomaly } = body();
    const { draw, onClose } = await opened(ANOMALY_PICKER, target, { kind: "one" });
    html(<>{list().foot}</>);
    addAnomaly.mockResolvedValueOnce(false);
    drawnButton("Add anomaly").onClick();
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

  it("leaves a row without buttons alone", async () => {
    const { target, addAnomaly } = body();
    const kind = {
      ...ANOMALY_PICKER,
      item: (row: Parameters<typeof ANOMALY_PICKER.item>[0]) => ({
        ...ANOMALY_PICKER.item(row),
        buttons: [],
      }),
    };
    await opened(kind, target, { kind: "stay" });
    press("Enter");
    list().onChoose(false, false);
    expect(addAnomaly).not.toHaveBeenCalled();
  });

  it("stands on a row whatever the search brings, and counts the groups as the kind does", async () => {
    const row = (name: string): FlagRow => ({
      name,
      label: name,
      level: "system",
      set: true,
      sources: ["vanilla"],
      template: null,
    });
    mockedIpc.getFlagGroups.mockResolvedValue([
      { group: { kind: "spawn_markers" }, count: 7 },
      { group: { kind: "mod", name: "Big Mod" }, count: 900 },
    ]);
    mockedIpc.getFlagsIn.mockResolvedValue([]);
    mockedIpc.searchFlags.mockImplementation(async (_level, text) =>
      text === "" ? [row("aaa"), row("bbb")] : [row("one_flag"), row("other_flag")],
    );
    const target: FlagPickTarget = {
      key: "system:3",
      holders: [{ holder: { kind: "system", system: 3 }, names: [] }],
      level: "system",
      system: 3,
      sends: null,
    };
    const { draw } = await opened(FLAG_PICKER, target, { kind: "stay" });
    await until(() => {
      draw();
      expect(list().tree?.groups).toEqual([
        { id: "spawn_markers", label: "Spawn markers", count: 7, heading: undefined },
        { id: "mod:Big Mod", label: "Big Mod", count: 900, heading: "Mod" },
      ]);
    });
    expect(list().tree?.total).toBeNull();
    press("ArrowDown");
    draw();
    expect(list().highlighted).toBe("bbb");

    list().onQuery("flag");
    draw();
    await until(() => {
      draw();
      expect(list().keys).toEqual(["free:flag", "one_flag", "other_flag"]);
    });
    expect(list().highlighted).toBe("free:flag");
    useFlagPickerStore.getState().close();
  });

  it("moves to the row that takes the place of one that goes", async () => {
    const { target } = body();
    mockedIpc.getAnomalyChoices.mockResolvedValue([
      anomaly("a_category", "A", 2),
      anomaly("b_category", "B", 2),
      anomaly("c_category", "C", 2),
    ]);
    const gone = new Set<string>();
    const kind: typeof ANOMALY_PICKER = {
      ...ANOMALY_PICKER,
      useControls: () => false,
      sections: (rows, chip, query) =>
        ANOMALY_PICKER.sections(
          rows.filter(({ key }) => !gone.has(key)),
          chip,
          query,
        ),
    };
    const { draw } = await opened(kind, target, { kind: "stay" });
    expect(list().hint, "a kind without controls just now has no line for them").toBeUndefined();
    press("ArrowDown");
    draw();
    expect(list().highlighted).toBe("b_category");

    gone.add("b_category");
    draw();
    expect(list().highlighted).toBe("c_category");
    gone.add("c_category");
    draw();
    expect(list().highlighted).toBe("a_category");
  });

  it("keeps the heading of a run of groups", async () => {
    const { target } = body();
    const blocker = (key: string): DepositChoice => ({
      key,
      family: key,
      amount: null,
      category: "Blockers",
      usual: true,
      description: null,
      event_only: false,
    });
    mockedIpc.getDepositChoices.mockResolvedValue([blocker("d_swamp"), blocker("d_reef")]);
    usePlanetDataStore.setState({
      depositTypes: new Map([
        ["d_swamp", clearedBy("d_swamp", "tech_swamp", "Swamp Draining")],
        ["d_reef", clearedBy("d_reef", "tech_reef", "Reef Clearing")],
      ]),
    });
    await opened(DEPOSIT_PICKER, target, { kind: "stay" });
    expect(list().tree?.groups.map(({ label, heading, count }) => [label, heading, count])).toEqual(
      [
        ["Usual here", undefined, 2],
        ...["Energy", "Minerals", "Food", "Research", "Strategic", "Features", "Special"].map(
          (each) => [each, undefined, 0],
        ),
        ["All blockers", "Blockers", 2],
        ["Special", "Blockers", 2],
        ["Reef Clearing", "Cleared by", 1],
        ["Swamp Draining", "Cleared by", 1],
      ],
    );
    const tree = html(<GroupTree {...list().tree!} />);
    expect(tree.match(/<div class="browse-section"[^>]*>Cleared by<\/div>/g)).toHaveLength(1);
  });

  it("draws the kind's own controls in the details, under the name or the card", async () => {
    const { target } = body();
    await opened(MODIFIER_PICKER, target, { kind: "stay" });
    expect(list().hint).toBeUndefined();
    expect(details()).toContain(t("entity.modifier_duration.permanent"));

    const kind = {
      ...ANOMALY_PICKER,
      useRowControls: (row: { label: string } | undefined) => ({
        underName: <i>level of {row?.label}</i>,
        underCard: <b>map</b>,
      }),
    };
    await opened(kind, target, { kind: "stay" });
    const shown = details();
    const order = ["Abandoned Ice Mine", "Level 2", "<i>level of ", "<b>map</b>"].map((each) =>
      shown.indexOf(each),
    );
    expect(order.every((at) => at >= 0)).toBe(true);
    expect([...order].sort((a, b) => a - b)).toEqual(order);
  });

  it("prompts in the search as the kind does", async () => {
    const { target } = body();
    await opened(MODIFIER_PICKER, target, { kind: "stay" });
    const { searchLabel, searchPlaceholder } = list();
    expect([searchLabel, searchPlaceholder]).toEqual(["Search modifiers", "Search name or effect"]);
  });
});
