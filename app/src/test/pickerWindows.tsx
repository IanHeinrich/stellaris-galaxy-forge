import { PICKER_WINDOWS } from "../panels/inspector/entity/picker/pickerWindows";

/** The large window of whichever picker is open, as the overlays draw it. */
export function PickerWindows() {
  return PICKER_WINDOWS.map(({ Shown }, i) => <Shown key={i} />);
}
