import type { ComponentProps } from "react";
import { Select } from "../../Select";
import "../../panels.css";
import "../chrome.css";
import "./tools.css";

/** A drop-down in the style of every field the player can edit. */
export function SelectField<T extends string>(
  props: Omit<ComponentProps<typeof Select<T>>, "className">,
) {
  return <Select<T> {...props} className="edit-field edit-select" />;
}
