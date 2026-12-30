import type { BeltLook } from "../../generated/BeltLook";

/** The dot before a belt kind in a menu, coloured as what the belt is made of. */
export const BELT_DOTS: Readonly<Record<BeltLook, string>> = {
  rocky: "#8a7f74",
  icy: "#a9cbd8",
  crystal: "#8e5bb5",
  debris: "#5e646e",
  dust: "#333b48",
  fauna: "#4f9c8c",
};
