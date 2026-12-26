import { create } from "zustand";

/**
 * How often an edit made on the page on top, with what is selected, has given the page something:
 * once as it lands, and once with each answer it had read again. A list whose items change as this
 * grows has them from the edit. A selection, a first read, a reload or an undo leaves it alone.
 */
export const useLandedEdits = create<{ brought: number }>(() => ({ brought: 0 }));
