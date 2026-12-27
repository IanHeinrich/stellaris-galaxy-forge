import { renderToStaticMarkup } from "react-dom/server";
import { expect, it, vi } from "vitest";
import type { PickerItem } from "./PickerMenu";
import { PickerRowCells } from "./PickerRow";
import { addButton } from "./pickerItem";

const ITEM: PickerItem = {
  key: "steel",
  label: "A Feel For Steel",
  effects: [],
  buttons: [addButton("A Feel For Steel")],
};

const row = (item: PickerItem) =>
  renderToStaticMarkup(
    <PickerRowCells item={item} cursor={null} onPart={() => undefined} onAdd={() => undefined} />,
  );

it("draws a row without React complaining", () => {
  const complaint = vi.spyOn(console, "error").mockImplementation(() => undefined);
  row(ITEM);
  expect(complaint.mock.calls).toEqual([]);
});

it("leaves the picture out of a row that has none", () => {
  expect(row(ITEM)).not.toContain("dp-art");
  expect(row({ ...ITEM, art: <i>art</i> })).toContain('<span class="dp-art"><i>art</i></span>');
});
