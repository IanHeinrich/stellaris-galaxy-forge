import { msg, type MessageRef } from "../../lib/i18n";
import { ROTATION_ORDERS, sameSymmetry, type Symmetry } from "../../lib/geometry/symmetry";

export interface SymmetryChoice {
  value: string;
  label: MessageRef;
  /** The label as it runs on inside a sentence. */
  inline: MessageRef;
  /** What the rail button and the flyout show for it. */
  short: MessageRef;
  symmetry: Symmetry;
}

export const SYMMETRY_OFF: SymmetryChoice = {
  value: "off",
  label: msg("chrome.symmetry.off"),
  inline: msg("chrome.symmetry.off_inline"),
  short: msg("chrome.symmetry.off"),
  symmetry: { kind: "off" },
};

export const MIRRORS: readonly SymmetryChoice[] = [
  {
    value: "mirror-y",
    label: msg("chrome.symmetry.mirror_y"),
    inline: msg("chrome.symmetry.mirror_y_inline"),
    short: msg("chrome.symmetry.mirror_y_short"),
    symmetry: { kind: "mirror", axis: "y" },
  },
  {
    value: "mirror-x",
    label: msg("chrome.symmetry.mirror_x"),
    inline: msg("chrome.symmetry.mirror_x_inline"),
    short: msg("chrome.symmetry.mirror_x_short"),
    symmetry: { kind: "mirror", axis: "x" },
  },
];

export const ROTATIONS: readonly SymmetryChoice[] = ROTATION_ORDERS.map((n): SymmetryChoice => ({
  value: `rotate-${n}`,
  label: msg("chrome.symmetry.rotation", { n: String(n) }),
  inline: msg("chrome.symmetry.rotation", { n: String(n) }),
  short: msg("chrome.symmetry.rotation_short", { n: String(n) }),
  symmetry: { kind: "rotate", n },
}));

export function choiceOf(symmetry: Symmetry): SymmetryChoice {
  return [...MIRRORS, ...ROTATIONS].find((c) => sameSymmetry(c.symmetry, symmetry)) ?? SYMMETRY_OFF;
}
