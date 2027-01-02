import { beforeEach, describe, expect, it } from "vitest";

import type { ModifierChoice } from "../../generated/ModifierChoice";
import { modifierPickRows } from "../../lib/details/modifierPicker";
import { mockedIpc } from "../../test/ipc";
import { planetPage } from "../../test/builders";
import { bindStores } from "../bindStores";
import { editResult } from "../fixture";
import { modifierChoice } from "../fixtures/planet";
import { useModifierPickerStore } from "./modifierPickerStore";
import { resetStores } from "../storeFixture";
import { useGameDataStore } from "../gameDataStore";
import { pickerTarget } from "../../test/pickerTarget";

bindStores();

const CHOICES: ModifierChoice[] = [
  modifierChoice("mineral_poor", "Mineral Poor", { feature: "pm_mineral_poor" }),
];

const ROW = modifierPickRows(CHOICES, [], null, () => "")[0];
const TARGET = pickerTarget(planetPage({ id: 40 }));

beforeEach(() => {
  resetStores();
  useGameDataStore.setState({ status: "ready" });
  mockedIpc.getModifierChoices.mockResolvedValue(CHOICES);
});

describe("the modifier picker", () => {
  it("adds for the days set, stays open with its search, and says what it added", async () => {
    const store = useModifierPickerStore.getState();
    store.open(TARGET);
    store.setQuery("poor");
    store.setDays(360);
    mockedIpc.applyOp.mockResolvedValue(editResult());
    await useModifierPickerStore.getState().add(ROW);
    expect(mockedIpc.applyOp).toHaveBeenLastCalledWith({
      type: "AddBodyModifier",
      body: 40,
      modifier: "mineral_poor",
      days: [360],
      feature: "pm_mineral_poor",
    });
    const after = useModifierPickerStore.getState();
    expect([after.target?.key, after.query, after.added]).toEqual([
      "save:1:40",
      "poor",
      "Added Mineral Poor for 360 days",
    ]);
  });

  it("starts each opening with adds that last for good", () => {
    const { open, close, setDays } = useModifierPickerStore.getState();
    const days = () => useModifierPickerStore.getState().days;
    void open(TARGET);
    setDays(100);
    void open({ ...TARGET });
    expect(days(), "the page read again").toBe(100);
    close();
    expect(days()).toBeNull();

    void open(TARGET);
    setDays(100);
    void open(pickerTarget(planetPage({ id: 41 })));
    expect(days()).toBeNull();
  });
});
